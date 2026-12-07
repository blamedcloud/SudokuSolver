use std::cmp::{max, min};
use std::collections::BinaryHeap;
use sudoku::bit_set::BitSet;
use sudoku::cell::DigitData;
use sudoku::cell_set::{CellCoords, CellSet, GRID_SIZE};
use sudoku::color::{Color, ColorSet, ColorType};
use sudoku::digit::Digit;
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::given_digit::GivensManager;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::StrategyManager;
use crate::variant_rules::{CellConstraints, VariantManager, VariantName};

pub struct Solver {
    given_digits: GivensManager,
    strategy_manager: StrategyManager,
    variant_manager: VariantManager
}

impl Solver {
    pub fn new() -> Self {
        Self {
            given_digits: GivensManager::new(),
            strategy_manager: StrategyManager::new(),
            variant_manager: VariantManager::new(),
        }
    }

    pub fn from_givens(given_digits: GivensManager) -> Self
    {
        Self {
            given_digits,
            strategy_manager: StrategyManager::new(),
            variant_manager: VariantManager::new(),
        }
    }

    pub fn set_givens_manager(&mut self, givens: GivensManager) {
        self.given_digits = givens;
    }

    pub fn set_strategy_manager(&mut self, strategy_manager: StrategyManager) {
        self.strategy_manager = strategy_manager;
    }

    pub fn set_variant_manager(&mut self, variant_manager: VariantManager) {
        self.variant_manager = variant_manager;
    }

    pub fn get_strategy_manager(&self) -> &StrategyManager {
        &self.strategy_manager
    }

    pub fn get_variant_manager(&self) -> &VariantManager {
        &self.variant_manager
    }

    // returns a CellSet containing all cells that the given cell sees.
    pub fn get_vision(&self, coords: CellCoords) -> CellSet {
        self.variant_manager.get_vision(coords)
    }

    pub fn get_full_regions(&self) -> &Vec<CellSet> {
        self.variant_manager.get_full_regions()
    }

    pub fn solve(&self) -> Result<Grid, SolveError> {
        let mut grid = Grid::new();
        // first, add all given digits to the grid
        self.handle_givens(&mut grid)?;
        // next, initialize all constraints
        self.init_constraints(&mut grid)?;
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
            let event = SolveEvent::WriteDigit(given.get_coords(), given.get_digit());
            event_heap.push(event);
        }
        self.drain_heap(grid, event_heap)
    }

    fn init_constraints(&self, grid: &mut Grid) -> Result<(), SolveError> {
        let mut event_heap = BinaryHeap::new();
        for (variant, index) in self.variant_manager.get_every_constraint() {
            let event = SolveEvent::CheckVariant(variant, index);
            event_heap.push(event);
        }
        self.drain_heap(grid, event_heap)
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
        // if the heap has any duplicate events, they will be at the top, and we can remove them.
        while let Some(peek_event) = heap.peek() && peek_event == &event {
            heap.pop();
        }
        match event {
            SolveEvent::EquateColors(color1, color2) => self.handle_equate_colors(color1, color2, grid, heap)?,
            SolveEvent::UpdateColorDigitData(color, data) => self.handle_update_color_digit_data(color, data, grid, heap)?,
            SolveEvent::RemoveColorPossibilities(coords, colors) => self.handle_remove_color_possibilities(coords, colors, grid, heap)?,
            SolveEvent::WriteColor(coords, color) => self.handle_write_color(coords, color, grid, heap)?,
            SolveEvent::NewColor(color_type, cells) => self.handle_new_color(color_type, cells, grid, heap)?,
            SolveEvent::CheckVariant(variant, index) => self.handle_check_variant(variant, index, grid, heap)?,
            SolveEvent::WriteDigit(coords, digit) => self.handle_write_digit(coords, digit, grid, heap)?,
            SolveEvent::RemoveDigitPossibilities(coords, digits) => self.handle_remove_possibilities(coords, digits, grid, heap)?,
        }
        Ok(())
    }

    fn handle_equate_colors(&self, color1: Color, color2: Color, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        // make sure that we retain the smaller color.
        if color1 > color2 {
            return self.handle_equate_colors(color2, color1, grid, heap);
        } else if color1 == color2 {
            // I doubt this can happen, but don't do anything if this somehow comes up.
            return Ok(());
        }
        if grid.get_color_type(color1) != grid.get_color_type(color2) {
            return Err(SolveError::ColorError);
        }
        let (_, _, cells) = grid.remove_color(color2).ok_or(SolveError::ColorError)?;
        for cell in cells {
            heap.push(SolveEvent::WriteColor(cell, color1));
        }
        Ok(())
    }

    fn handle_remove_color_possibilities(&self, coords: CellCoords, mut colors: ColorSet, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        // if the top of the heap is a RemoveDigitPossibilities event for the same coordinates, then consolidate them.
        while let Some(SolveEvent::RemoveColorPossibilities(peek_coords, peek_colors)) = heap.peek() && coords == *peek_coords {
            colors.insert_all(peek_colors);
            heap.pop();
        }
        grid.get_cell_mut(coords).get_color_data_mut().remove_possible_colors(&colors);
        Ok(())
    }

    fn handle_update_color_digit_data(&self, color: Color, mut digit_data: DigitData, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        // if the top of the heap is a UpdateColorDigitData event for the same color, then consolidate them.
        while let Some(SolveEvent::UpdateColorDigitData(peek_color, peek_data)) = heap.peek() && color == *peek_color {
            digit_data = digit_data.merge(peek_data).ok_or(SolveError::ColorError)?;
            heap.pop();
        }
        for i in 0..GRID_SIZE {
            let coord = CellCoords::from_u8(i).unwrap();
            if grid.get_cell(coord).get_color_data().get_actual_colors().contains(color) {
                heap.extend(SolveEvent::add_digit_data_merge_events(coord, &digit_data, grid)?);
            }
            if grid.get_cell(coord).get_color_data().get_possible_colors().contains(color) {
                if digit_data.merge(grid.get_cell(coord).get_digit_data()).is_none() {
                    heap.push(SolveEvent::RemoveColorPossibilities(coord, ColorSet::single(color)));
                }
            }
        }
        grid.update_color_digits(color, digit_data);
        Ok(())
    }

    fn handle_write_color(&self, coords: CellCoords, color: Color, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        if grid.is_exact_digit_color(&color) {
            let exact_digit_colors = grid.get_colors_by_type().get(&ColorType::ExactDigit).unwrap();
            let cell_colors = grid.get_cell(coords).get_color_data();
            let color_digits = grid.get_color_digits().get(&color).unwrap();
            if !cell_colors.get_actual_colors().contains(color) {
                let intersection = ColorSet::intersection(exact_digit_colors, cell_colors.get_actual_colors());
                if intersection.size() > 0 {
                    for int_color in intersection {
                        heap.push(SolveEvent::EquateColors(min(color, int_color), max(color, int_color)));
                    }
                }
                if color_digits != grid.get_cell(coords).get_digit_data() {
                    let merge = color_digits.merge(grid.get_cell(coords).get_digit_data()).ok_or(SolveError::ColorError)?;
                    heap.push(SolveEvent::UpdateColorDigitData(color, merge));
                }
                grid.get_cell_mut(coords).get_color_data_mut().add_actual_color(color);
                for cell in self.get_vision(coords) {
                    if grid.get_cell(cell).get_color_data().get_actual_colors().contains(color) {
                        return Err(SolveError::ColorError);
                    }
                    if grid.get_cell(cell).get_color_data().get_possible_colors().contains(color) {
                        heap.push(SolveEvent::RemoveColorPossibilities(cell, ColorSet::single(color)));
                    }
                }
            }
        } else {
            unimplemented!()
        }
        Ok(())
    }

    fn handle_new_color(&self, color_type: ColorType, cells: CellSet, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        if color_type == ColorType::ExactDigit {
            let mut color_digits = DigitData::Undetermined(DigitSet::full());
            let mut color_vision = CellSet::new();
            // first find the total vision and possible digits of the given cells
            for cell in cells.into_iter() {
                color_vision.insert_all(&self.get_vision(cell));
                let cell_digit = grid.get_cell(cell).get_digit_data();
                if &color_digits != cell_digit {
                    color_digits = color_digits.merge(cell_digit).ok_or(SolveError::ColorError)?;
                }
            }
            if CellSet::intersection(&cells, &color_vision).size() > 0 {
                return Err(SolveError::ColorError);
            }
            let color = grid.add_new_color(color_type, color_digits);
            for cell in cells.into_iter() {
                heap.push(SolveEvent::WriteColor(cell, color));
            }
        } else {
            unimplemented!();
        }
        Ok(())
    }

    fn handle_check_variant(&self, variant: VariantName, index: usize, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        let events = self.variant_manager.get_constraint(variant, index)?.check_constraint(&self, grid)?;
        if events.len() > 0 {
            heap.extend(events);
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
                if grid.get_cell(seen_coord).check_digit(digit) {
                    heap.push(SolveEvent::RemoveDigitPossibilities(seen_coord, DigitSet::single(digit)));
                }
            }
            // if this cell is constrained, update the constraints
            self.add_constraint_events(coords, heap);
            if grid.get_cell(coords).get_num_colors() > 0 {
                self.add_color_data_events(coords, grid, heap)?;
            }
            Ok(())
        }
    }

    fn handle_remove_possibilities(&self, coords: CellCoords, mut digits: DigitSet, grid: &mut Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        // if the top of the heap is a RemoveDigitPossibilities event for the same coordinates, then consolidate them.
        while let Some(SolveEvent::RemoveDigitPossibilities(peek_coords, peek_digits)) = heap.peek() && coords == *peek_coords {
            digits.insert_all(peek_digits);
            heap.pop();
        }
        if grid.get_cell(coords).has_digit() {
            return if digits.contains(grid.get_cell(coords).get_digit().unwrap()) {
                Err(SolveError::NoPossibleDigits(coords))
            } else {
                Ok(())
            }
        }
        let old_size = grid.get_cell(coords).get_num_possible_digits();
        grid.get_cell_mut(coords).remove_digit_possibilities(digits);
        let possibilities = grid.get_cell(coords).get_possible_digits().unwrap();
        if possibilities.size() == 0 {
            return Err(SolveError::NoPossibleDigits(coords));
        } else if possibilities.size() == 1 {
            let digit = possibilities.first().unwrap();
            heap.push(SolveEvent::WriteDigit(coords, digit));
        }
        // if the possibilities changed, update any constraints.
        if grid.get_cell(coords).get_num_possible_digits() != old_size {
            self.add_constraint_events(coords, heap);
            if grid.get_cell(coords).get_num_colors() > 0 {
                self.add_color_data_events(coords, grid, heap)?;
            }
        }
        Ok(())
    }

    fn add_constraint_events(&self, coords: CellCoords, heap: &mut BinaryHeap<SolveEvent>) {
        if self.variant_manager.is_cell_constrained(coords) {
            for (variant, index) in self.variant_manager.get_cell_constraints(coords) {
                heap.push(SolveEvent::CheckVariant(variant, index));
            }
        }
    }

    fn add_color_data_events(&self, coords: CellCoords, grid: &Grid, heap: &mut BinaryHeap<SolveEvent>) -> Result<(), SolveError> {
        for color in grid.get_cell(coords).get_color_data().get_possible_colors().into_iter() {
            let color_data = grid.get_color_digits().get(&color).unwrap();
            if color_data.merge(grid.get_cell(coords).get_digit_data()).is_none() {
                heap.push(SolveEvent::RemoveColorPossibilities(coords, ColorSet::single(color)));
            }
        }
        for color in grid.get_cell(coords).get_color_data().get_actual_colors().into_iter() {
            let color_data = grid.get_color_digits().get(&color).unwrap();
            let color_type = grid.get_color_type(color).unwrap();
            match color_type {
                ColorType::ExactDigit => {
                    if color_data != grid.get_cell(coords).get_digit_data() {
                        let merge = color_data.merge(grid.get_cell(coords).get_digit_data());
                        if merge.is_none() {
                            return Err(SolveError::ColorError);
                        }
                        heap.push(SolveEvent::UpdateColorDigitData(color, merge.unwrap()));
                    }
                },
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use sudoku::bit_set::BitSet;
    use sudoku::cell_set::{CellCoords, CellSet};
    use sudoku::color::ColorType;
    use sudoku::digit::Digit;
    use sudoku::grid::Grid;
    use crate::given_digit::{GivenDigit, GivensManager};
    use crate::solve_strategy::arrow_has_digit::ArrowHasDigitStrategy;
    use crate::solve_strategy::arrow_pairs::ArrowPairStrategy;
    use crate::solve_strategy::StrategyManager;
    use crate::solve_strategy::group_intersection::GroupIntersectionStrategy;
    use crate::solve_strategy::only_available_cell::OnlyAvailableCellStrategy;
    use crate::solve_strategy::pair_vision_overlap::PairVisionOverlapStrategy;
    use crate::solve_strategy::region_subgroup::RegionSubGroupStrategy;
    use crate::solve_strategy::triple_vision_overlap::TripleVisionOverlapStrategy;
    use crate::solver::Solver;
    use crate::variant_rules::arrow_rule::ArrowRule;
    use crate::variant_rules::variant_builder::VariantBuilder;

    fn test_classic(input: &str, sm: Option<StrategyManager>, show: bool) -> Grid {
        let givens = GivensManager::parse_givens(input);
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

        for given in expect_givens.iter() {
            let coords = given.get_coords();
            let grid_digit = grid.get_cell(coords).get_digit();
            assert!(grid_digit.is_some());
            assert_eq!(grid_digit.unwrap(), given.get_digit());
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

    #[test]
    fn test_hard3() {
        let input = "605004790;080000064;070900508;904000086;700000005;058000000;006008007;000150000;000020040";
        let mut sm = StrategyManager::singleton(OnlyAvailableCellStrategy);
        sm.add_strategy(GroupIntersectionStrategy);
        sm.add_strategy(RegionSubGroupStrategy);
        sm.add_strategy(PairVisionOverlapStrategy);
        sm.add_strategy(TripleVisionOverlapStrategy);
        let grid = test_classic(input, Some(sm), false);
        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }

    #[test]
    fn test_hard4() {
        let input = "405870000;067900000;089000000;600001000;050060004;002000065;000300456;500080790;090007008";
        let mut sm = StrategyManager::singleton(OnlyAvailableCellStrategy);
        sm.add_strategy(GroupIntersectionStrategy);
        sm.add_strategy(RegionSubGroupStrategy);
        sm.add_strategy(PairVisionOverlapStrategy);
        sm.add_strategy(TripleVisionOverlapStrategy);
        let grid = test_classic(input, Some(sm), false);
        assert!(grid.is_valid());
        assert!(grid.is_fully_marked());
        assert!(grid.is_complete());
    }

    #[test]
    fn test_arrow1() {
        let mut vb = VariantBuilder::new();
        let circle1 = CellCoords::new(Digit::Two, Digit::Eight);
        let arrow1 = CellSet::from_indices([7,8].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle1, arrow1));
        let circle2 = CellCoords::new(Digit::Four, Digit::Six);
        let arrow2 = CellSet::from_indices([11,21,22,23].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle2, arrow2));
        let circle3 = CellCoords::new(Digit::Five, Digit::Four);
        let arrow3 = CellSet::from_indices([37,46,47,48].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle3, arrow3));
        let circle4 = CellCoords::new(Digit::Seven, Digit::Eight);
        let arrow4 = CellSet::from_indices([26,34,44,53].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle4, arrow4));
        let circle5 = CellCoords::new(Digit::Eight, Digit::One);
        let arrow5 = CellSet::from_indices([73,65,66,75].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle5, arrow5));
        let circle6 = CellCoords::new(Digit::Eight, Digit::Seven);
        let arrow6 = CellSet::from_indices([58,68].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle6, arrow6));
        let vm = vb.into();

        let mut sm = StrategyManager::empty();
        sm.add_strategy(OnlyAvailableCellStrategy);
        sm.add_strategy(GroupIntersectionStrategy);
        sm.add_strategy(ArrowHasDigitStrategy);

        let mut solver = Solver::new();
        solver.set_variant_manager(vm);
        solver.set_strategy_manager(sm);

        let result = solver.solve();
        assert!(result.is_ok());
        let grid = result.unwrap();
        assert_eq!(grid.to_str(), "264987135;371562489;598431672;457619328;629843751;813275964;186724593;942356817;735198246");
        assert!(grid.is_complete());
        assert!(solver.get_variant_manager().validate(&grid));
    }

    #[test]
    fn test_arrow2() {
        let mut vb = VariantBuilder::new();
        let circle1 = CellCoords::new(Digit::Three, Digit::Three);
        let arrow1_1 = CellSet::from_indices([4,12].iter().cloned());
        let arrow1_2 = CellSet::from_indices([28,36].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle1, arrow1_1));
        vb.add_arrow_rule(ArrowRule::new(circle1, arrow1_2));
        let circle2 = CellCoords::new(Digit::Four, Digit::Four);
        let arrow2_1 = CellSet::from_indices([6,14, 22].iter().cloned());
        let arrow2_2 = CellSet::from_indices([38,46, 54].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle2, arrow2_1));
        vb.add_arrow_rule(ArrowRule::new(circle2, arrow2_2));
        let circle3 = CellCoords::new(Digit::Five, Digit::Five);
        let arrow3_1 = CellSet::from_indices([8, 16, 24, 32].iter().cloned());
        let arrow3_2 = CellSet::from_indices([48, 56, 64, 72].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle3, arrow3_1));
        vb.add_arrow_rule(ArrowRule::new(circle3, arrow3_2));
        let circle4 = CellCoords::new(Digit::Six, Digit::Six);
        let arrow4_1 = CellSet::from_indices([26, 34, 42].iter().cloned());
        let arrow4_2 = CellSet::from_indices([58, 66, 74].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle4, arrow4_1));
        vb.add_arrow_rule(ArrowRule::new(circle4, arrow4_2));
        let circle5 = CellCoords::new(Digit::Seven, Digit::Seven);
        let arrow5_1 = CellSet::from_indices([44, 52].iter().cloned());
        let arrow5_2 = CellSet::from_indices([68, 76].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle5, arrow5_1));
        vb.add_arrow_rule(ArrowRule::new(circle5, arrow5_2));
        let vm = vb.into();

        let mut gm = GivensManager::new();
        gm.add_given(GivenDigit::new(Digit::Two, Digit::Five, Digit::Nine));
        gm.add_given(GivenDigit::new(Digit::Six, Digit::Seven, Digit::Four));
        gm.add_given(GivenDigit::new(Digit::Seven, Digit::Three, Digit::Four));

        // the puzzle doesn't solve with just these four.
        let mut sm = StrategyManager::empty();
        sm.add_strategy(OnlyAvailableCellStrategy);
        sm.add_strategy(GroupIntersectionStrategy);
        sm.add_strategy(ArrowHasDigitStrategy);

        let mut solver = Solver::new();
        solver.set_variant_manager(vm);
        solver.set_strategy_manager(sm);
        solver.set_givens_manager(gm);

        let result = solver.solve();
        assert!(result.is_ok());
        let grid = result.unwrap();
        assert_eq!(grid.to_str(), "000000601;000091020;000020304;000902010;091080270;000107409;004010900;000370000;003009000");

        //if you add ArrowPairStrategy, it solves
        let mut sm2 = StrategyManager::empty();
        sm2.add_strategy(OnlyAvailableCellStrategy);
        sm2.add_strategy(GroupIntersectionStrategy);
        sm2.add_strategy(ArrowHasDigitStrategy);
        sm2.add_strategy(ArrowPairStrategy);
        solver.set_strategy_manager(sm2);

        let result = solver.solve();
        assert!(result.is_ok());
        let grid = result.unwrap();
        assert_eq!(grid.to_str(), "942735681;368491725;157826394;736942518;491583276;825167439;674218953;519374862;283659147");
    }

    #[test]
    fn test_arrow3() {
        let mut vb = VariantBuilder::new();
        let circle1 = CellCoords::new(Digit::Three, Digit::Three);
        let arrow1 = CellSet::from_indices([30, 40, 50, 60, 70].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle1, arrow1));
        let circle2 = CellCoords::new(Digit::Three, Digit::Seven);
        let arrow2 = CellSet::from_indices([34, 44].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle2, arrow2));
        let circle3 = CellCoords::new(Digit::Four, Digit::Three);
        let arrow3 = CellSet::from_indices([39].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle3, arrow3));
        let circle4 = CellCoords::new(Digit::Four, Digit::Nine);
        let arrow4 = CellSet::from_indices([25].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle4, arrow4));
        let circle5 = CellCoords::new(Digit::Five, Digit::Three);
        let arrow5 = CellSet::from_indices([48].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle5, arrow5));
        let circle6 = CellCoords::new(Digit::Six, Digit::Nine);
        let arrow6 = CellSet::from_indices([3, 13, 23, 33, 43].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle6, arrow6));
        let circle7 = CellCoords::new(Digit::Seven, Digit::Three);
        let arrow7 = CellSet::from_indices([36, 46].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle7, arrow7));
        let circle8 = CellCoords::new(Digit::Nine, Digit::Six);
        let arrow8 = CellSet::from_indices([37, 47, 57, 67].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle8, arrow8));
        let circle9 = CellCoords::new(Digit::Nine, Digit::Seven);
        let arrow9 = CellSet::from_indices([68].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle9, arrow9));
        let circle10 = CellCoords::new(Digit::Nine, Digit::Eight);
        let arrow10 = CellSet::from_indices([49, 59, 69].iter().cloned());
        vb.add_arrow_rule(ArrowRule::new(circle10, arrow10));
        let vm = vb.into();

        let mut sm = StrategyManager::empty();
        sm.add_strategy(OnlyAvailableCellStrategy);
        sm.add_strategy(GroupIntersectionStrategy);
        sm.add_strategy(RegionSubGroupStrategy);
        sm.add_strategy(PairVisionOverlapStrategy);
        sm.add_strategy(ArrowHasDigitStrategy);
        sm.add_strategy(ArrowPairStrategy);

        let mut solver = Solver::new();
        solver.set_variant_manager(vm);
        solver.set_strategy_manager(sm);

        let result = solver.solve();
        assert!(result.is_ok());
        let grid = result.unwrap();

        let coord53 = CellCoords(Digit::Five, Digit::Three);
        let color1 = grid.get_cell(coord53).get_color_data().get_actual_colors().first().unwrap();
        assert_eq!(grid.get_cell(CellCoords(Digit::Six, Digit::Four)).get_color_data().get_actual_colors().first().unwrap(), color1);
        assert!(grid.has_exact_digit_color());
        assert!(grid.get_colors_by_type().get(&ColorType::ExactDigit).unwrap().contains(color1));
        assert_eq!(grid.get_color_digits().get(&color1).unwrap(), grid.get_cell(coord53).get_digit_data());

        assert!(!grid.get_cell(CellCoords(Digit::Four, Digit::Seven)).get_color_data().get_possible_colors().contains(color1));
        assert!(!grid.get_cell(CellCoords(Digit::Four, Digit::Eight)).get_color_data().get_possible_colors().contains(color1));
        assert!(grid.get_cell(CellCoords(Digit::Four, Digit::Nine)).get_color_data().get_actual_colors().contains(color1));

        assert_eq!(grid.to_str(), "783254961;156937482;249861753;497186235;635729814;821543679;568392147;974615328;312478596");
    }
}
