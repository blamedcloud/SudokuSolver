use std::collections::BinaryHeap;
use sudoku::bit_set::BitSet;
use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::digit::Digit;
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::given_digit::GivenDigit;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::StrategyManager;


pub struct Solver {
    given_digits: Vec<GivenDigit>,
    strategy_manager: StrategyManager,
}

impl Solver {
    pub fn new() -> Self {
        Self {
            given_digits: Vec::new(),
            strategy_manager: StrategyManager::new(),
        }
    }

    pub fn from_givens(given_digits: Vec<GivenDigit>) -> Self
    {
        Self {
            given_digits,
            strategy_manager: StrategyManager::new(),
        }
    }

    pub fn add_given(&mut self, digit: GivenDigit) {
        self.given_digits.push(digit);
    }

    pub fn set_strategy_manager(&mut self, strategy_manager: StrategyManager) {
        self.strategy_manager = strategy_manager;
    }

    pub fn get_strategy_manager(&self) -> &StrategyManager {
        &self.strategy_manager
    }

    // returns a CellSet containing all cells that the given cell sees.
    pub fn get_vision(&self, coords: CellCoords) -> CellSet {
        let mut vision = CellSet::get_default_vision(coords);
        vision.remove(coords);
        vision
    }

    // this won't matter until solving variant sudoku puzzles
    pub fn get_extra_regions(&self) -> Vec<CellSet> {
        Vec::new()
    }

    pub fn solve(&self) -> Result<Grid, SolveError> {
        let mut grid = Grid::new();
        // first, add all given digits to the grid
        self.handle_givens(&mut grid)?;
        // next, repeatedly try to solve until the grid is full, or we run out of solution ideas
        let mut produced_events = true;
        while produced_events && !grid.is_fully_marked() {
            let heap = self.get_strategy_manager().try_solve(self, &mut grid)?;
            if heap.len() > 0 {
                self.drain_heap(&mut grid, heap)?;
            } else {
                produced_events = false;
            }
        }
        Ok(grid)
    }

    fn handle_givens(&self, grid: &mut Grid) -> Result<(), SolveError> {
        let mut event_heap = BinaryHeap::new();
        for given in self.given_digits.iter() {
            let event = SolveEvent::WriteDigit(CellCoords(given.row, given.col), given.digit);
            event_heap.push(event);
        }
        self.drain_heap(grid, event_heap)?;
        Ok(())
    }

    // repeatedly pop the biggest element of the event heap (which can grow and shrink during this process)
    fn drain_heap(&self, grid: &mut Grid, mut heap: BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        while let Some(event) = heap.pop() {
            self.handle_event(event, grid, &mut heap)?;
        }
        Ok(())
    }

    // edits grid based on event, adds any resulting events to the heap
    fn handle_event(&self, event: SolveEvent, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        match event {
            SolveEvent::WriteDigit(coords, digit) => self.handle_write_digit(coords, digit, grid, heap)?,
            SolveEvent::RemovePossibilities(coords, digits) => self.handle_remove_possibilities(coords, digits, grid, heap)?,
        }
        Ok(())
    }

    fn handle_write_digit(&self, coords: CellCoords, digit: Digit, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        if grid.get_cell(coords).has_digit() {
            let old_digit = grid.get_cell(coords).get_digit().unwrap();
            if old_digit == digit {
                // It would be weird if this happened, but not impossible I think?
                // Like if you put in the same given digit twice.
                Ok(())
            } else {
                Err(SolveError::OverWriteError(coords, old_digit, digit))
            }
        } else {
            grid.get_cell_mut(coords).set_digit(digit);
            // create events to remove this digit from the possibilities for every cell this cell sees.
            let vision = self.get_vision(coords);
            for seen_coord in vision.into_iter() {
                if grid.get_cell(seen_coord).get_possibilities().contains(digit) {
                    heap.push(SolveEvent::RemovePossibilities(seen_coord, DigitSet::single(digit)));
                }
            }
            Ok(())
        }
    }

    fn handle_remove_possibilities(&self, coords: CellCoords, mut digits: DigitSet, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        // if the top of the heap is a RemovePossibilities event for the same coordinates, then consolidate them.
        while let Some(SolveEvent::RemovePossibilities(peek_coords, peek_digits)) = heap.peek() && coords == *peek_coords {
            digits.insert_all(peek_digits);
            heap.pop();
        }
        grid.get_cell_mut(coords).remove_possibilities(digits);
        let possibilities = grid.get_cell(coords).get_possibilities();
        if possibilities.size() == 0 {
            return Err(SolveError::NoPossibleDigits(coords));
        } else if possibilities.size() == 1 {
            let digit = possibilities.clone().into_iter().next().unwrap();
            heap.push(SolveEvent::WriteDigit(coords, digit));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use sudoku::cell_set::CellCoords;
    use sudoku::grid::Grid;
    use crate::given_digit::parse_givens;
    use crate::solve_strategy::StrategyManager;
    use crate::solve_strategy::group_intersection::GroupIntersectionStrategy;
    use crate::solve_strategy::only_available_cell::OnlyAvailableCellStrategy;
    use crate::solver::Solver;


    fn test_classic(input: &str, sm: Option<StrategyManager>, show: bool) -> Grid {
        let givens = parse_givens(input);
        if givens.is_err() {
            println!("{:?}", givens);
        }
        assert!(givens.is_ok());
        let expect_givens = givens.unwrap();
        let mut solver = Solver::from_givens(expect_givens.clone());
        if sm.is_some() {
            solver.set_strategy_manager(sm.unwrap());
        }
        let result = solver.solve();
        if result.is_err() {
            println!("{:?}", result);
        }
        assert!(result.is_ok());
        let grid = result.unwrap();
        if show {
            println!("{}", grid);
        }

        for given in expect_givens {
            let coords = CellCoords(given.row, given.col);
            let grid_digit = grid.get_cell(coords).get_digit();
            assert!(grid_digit.is_some());
            assert_eq!(grid_digit.unwrap(), given.digit);
        }
        grid
    }

    #[test]
    fn test_easy1() {
        // this puzzle is easy enough that it can be solved from only the givens
        let sm = Some(StrategyManager::empty());
        let grid = test_classic("031000780;074080120;600000003;009601300;000908000;006503400;500000001;062090870;017000560", sm, false);

        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }

    #[test]
    fn test_easy2() {
        // this puzzle is easy enough that it can be solved from only the givens
        let sm = Some(StrategyManager::empty());
        let grid = test_classic("000050800;405008906;832046500;000090602;281000793;603010000;008620349;109500207;004080000", sm, false);

        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }

    #[test]
    fn test_medium1() {
        // this puzzle cannot be solved from only the givens
        let sm = Some(StrategyManager::empty());
        let input = "080700500;000001409;004052000;090800300;340000087;008007050;000240700;507100000;001008020";
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(!grid.is_fully_marked());
        assert_eq!(grid.to_str(), input);

        // it can be solved with only CheckOnlyPlacement
        let sm = Some(StrategyManager::singleton(OnlyAvailableCellStrategy));
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }

    #[test]
    fn test_medium2() {
        // this puzzle cannot be solved from only the givens
        let sm = Some(StrategyManager::empty());
        let input = "008050000;000002360;470900050;000000005;005314900;900000000;050003026;041200000;000080100";
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(!grid.is_fully_marked());
        assert_eq!(grid.to_str(), "008050000;519002360;470900050;000000005;005314900;900000000;857193426;041200000;000080100");

        // it can be solved with only CheckOnlyPlacement
        let sm = Some(StrategyManager::singleton(OnlyAvailableCellStrategy));
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }

    #[test]
    fn test_medium3() {
        // this puzzle cannot be solved from only the givens
        let sm = Some(StrategyManager::empty());
        let input = "020000000;890026000;004007082;070009000;108000306;000100020;950600400;000510068;000000030";
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(!grid.is_fully_marked());
        assert_eq!(grid.to_str(), "020000000;890026000;014007082;070009000;148000306;060100020;950600400;030510068;080000030");

        // it can be solved with only CheckOnlyPlacement
        let sm = Some(StrategyManager::singleton(OnlyAvailableCellStrategy));
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }

    #[test]
    fn test_medium4() {
        // this puzzle cannot be solved from only the givens
        let sm = Some(StrategyManager::empty());
        let input = "000406070;107000800;090008010;304907006;000000000;200801304;050600030;002000407;040502000";
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(!grid.is_fully_marked());
        assert_eq!(grid.to_str(), input);

        // it can be solved with only CheckOnlyPlacement
        let sm = Some(StrategyManager::singleton(OnlyAvailableCellStrategy));
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }

    #[test]
    fn test_hard1() {
        // this puzzle cannot be solved from only the givens
        let sm = Some(StrategyManager::empty());
        let input = "030800400;908070000;200403000;000200700;400010005;002004000;000701008;000050209;001006030";
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(!grid.is_fully_marked());
        assert_eq!(grid.to_str(), "030800400;908170300;200403000;000209700;400617005;002504000;000721648;000358219;821946537");

        // it also cannot be solved with only CheckOnlyPlacement
        let sm = Some(StrategyManager::singleton(OnlyAvailableCellStrategy));
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(!grid.is_fully_marked());
        assert_eq!(grid.to_str(), "030800400;948170300;200403000;000239704;403617025;002584103;359721648;004358219;821946537");

        // it can be solved with CheckOnlyPlacement and CheckGroupIntersection
        let mut sm = Some(StrategyManager::singleton(OnlyAvailableCellStrategy));
        sm.as_mut().unwrap().add_strategy(GroupIntersectionStrategy);
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }

    #[test]
    fn test_hard2() {
        let sm = Some(StrategyManager::empty());
        let input = "000003026;800400700;000120000;000000510;030805090;028000000;000051000;009008003;340200000";
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(!grid.is_fully_marked());
        assert_eq!(grid.to_str(), input);

        let sm = Some(StrategyManager::singleton(OnlyAvailableCellStrategy));
        let grid = test_classic(input, sm, false);
        assert_eq!(grid.to_str(), "000583026;802400730;003127000;000032518;030805090;528914367;080351000;009048053;345200000");

        let mut sm = Some(StrategyManager::singleton(OnlyAvailableCellStrategy));
        sm.as_mut().unwrap().add_strategy(GroupIntersectionStrategy);
        let grid = test_classic(input, sm, false);
        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }
}
