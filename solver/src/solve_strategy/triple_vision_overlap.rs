use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use sudoku::bit_set::BitSet;
use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::color::ColorType;
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::{SolveStrategy, SolveStrategyName};
use crate::solver::Solver;

pub struct TripleVisionOverlapStrategy;

const MINIMUM_CELLS_TRIPLES: u8 = 7;

impl SolveStrategy for TripleVisionOverlapStrategy {
    fn new() -> Self {
        Self
    }

    fn get_name(&self) -> SolveStrategyName {
        SolveStrategyName::TripleVisionOverlap
    }

    fn try_strategy(&self, solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
        let mut heap = BinaryHeap::new();
        let all_triples = self.find_all_triples(grid);
        for (digits, cells) in all_triples {
            if cells.size() >= MINIMUM_CELLS_TRIPLES {
                let (vision_overlap, triple_vision) = self.find_vision_overlap(&cells, solver)?;
                for cell in vision_overlap {
                    if !grid.get_cell(cell).has_digit() {
                        let cell_digits = grid.get_cell(cell).get_possible_digits().unwrap();
                        if cell_digits.nonempty_intersection(&digits) {
                            heap.push(SolveEvent::RemoveDigitPossibilities(cell, digits))
                        }
                    }
                }
                if triple_vision.is_some() {
                    // if there's only one way to construct the triple vision, then we can color the triples
                    self.add_colors(triple_vision.unwrap(), grid, &mut heap);
                }
            }
        }
        Ok(heap)
    }
}

impl TripleVisionOverlapStrategy {

    fn add_colors(&self, triple_vision: TripleVision, grid: &Grid, heap: &mut BinaryHeap<SolveEvent>) {
        if !grid.has_exact_digit_color() {
            heap.push(SolveEvent::NewColor(ColorType::ExactDigit, triple_vision.a_cells));
            heap.push(SolveEvent::NewColor(ColorType::ExactDigit, triple_vision.b_cells));
            heap.push(SolveEvent::NewColor(ColorType::ExactDigit, triple_vision.c_cells));
        } else {
            let all_cells = triple_vision.get_all_cells();
            let exact_digit_colors = grid.get_colors_by_type().get(&ColorType::ExactDigit).unwrap();
            for cell in all_cells {
                let actual_colors = grid.get_cell(cell).get_color_data().get_actual_colors();
                if actual_colors.size() == 0 || actual_colors.nonempty_intersection(&exact_digit_colors) {
                    // if any of the cells doesn't have an actual exact-digit color, then add the colors.
                    heap.push(SolveEvent::NewColor(ColorType::ExactDigit, triple_vision.a_cells));
                    heap.push(SolveEvent::NewColor(ColorType::ExactDigit, triple_vision.b_cells));
                    heap.push(SolveEvent::NewColor(ColorType::ExactDigit, triple_vision.c_cells));
                    break;
                }
            }
        }
    }

    fn find_all_triples(&self, grid: &Grid) -> BTreeMap<DigitSet, CellSet> {
        grid.find_all_n_sets(3)
    }

    fn find_vision_overlap(&self, cells: &CellSet, solver: &Solver) -> Result<(CellSet, Option<TripleVision>), SolveError> {
        if cells.size() < MINIMUM_CELLS_TRIPLES {
            return Err(SolveError::ConstraintError);
        }
        let (maybe_triple_vision, mut remaining) = self.preprocess(cells, solver);
        if remaining.size() == 0 {
            return Ok((CellSet::new(), None));
        }
        let triple_vision = match maybe_triple_vision {
            Some(tv) => tv,
            None => {
                let cell = remaining.first().unwrap();
                remaining.remove(cell);
                TripleVision::single(cell, solver)
            },
        };
        let mut all_visions = self.find_all_visions(triple_vision, remaining, solver);
        if all_visions.is_empty() {
            Ok((CellSet::new(), None))
        } else if all_visions.len() == 1 {
            let vision = all_visions.pop_first().unwrap();
            Ok((vision.get_vision_overlap(), Some(vision)))
        } else {
            let mut overlap = all_visions.pop_first().unwrap().get_vision_overlap();
            while overlap.size() > 0 && all_visions.len() > 0 {
                let next_overlap = all_visions.pop_first().unwrap().get_vision_overlap();
                overlap = CellSet::intersection(&overlap, &next_overlap);
            }
            Ok((overlap, None))
        }
    }

    fn preprocess(&self, cells: &CellSet, solver: &Solver) -> (Option<TripleVision>, CellSet) {
        let mut remaining_cells = CellSet::new();
        // remove "lonely" cells
        for cell in cells.into_iter() {
            let vision = solver.get_vision(cell);
            if vision.nonempty_intersection(cells) {
                remaining_cells.insert(cell);
            }
        }
        let mut triple_vision = None;
        for region in solver.get_full_regions() {
            let mut intersection = CellSet::intersection(&remaining_cells, region);
            if intersection.size() == 3 {
                remaining_cells.remove_all(&intersection);
                let cell_a = intersection.first().unwrap();
                intersection.remove(cell_a);
                let cell_b = intersection.first().unwrap();
                let cell_c = intersection.last().unwrap();
                triple_vision = Some(TripleVision::new(cell_a, cell_b, cell_c, solver));
                break;
            }
        }
        (triple_vision, remaining_cells)
    }

    fn find_all_visions(&self, mut triple_vision: TripleVision, mut cells: CellSet, solver: &Solver) -> BTreeSet<TripleVision> {
        if cells.size() == 0 {
            // if there are no more cells, the only possible vision is this one.
            return BTreeSet::from([triple_vision]);
        }
        if cells.nonempty_intersection(&triple_vision.get_vision_overlap()) {
            // at least one cell can't be in the triple, so this is a contradiction.
            return BTreeSet::new();
        }
        let cell = cells.first().unwrap();
        cells.remove(cell);
        let mut visions = BTreeSet::new();
        let options = triple_vision.get_options(cell);
        match options {
            TripleVisionOption::None => {},
            TripleVisionOption::A => {
                triple_vision.add_cell_a(cell, solver);
                visions = self.find_all_visions(triple_vision, cells, solver);
            },
            TripleVisionOption::B => {
                triple_vision.add_cell_b(cell, solver);
                visions = self.find_all_visions(triple_vision, cells, solver);
            },
            TripleVisionOption::C => {
                triple_vision.add_cell_c(cell, solver);
                visions = self.find_all_visions(triple_vision, cells, solver);
            },
            TripleVisionOption::AB => {
                let mut tv_a = triple_vision.clone();
                tv_a.add_cell_a(cell, solver);
                let mut tv_b = triple_vision.clone();
                tv_b.add_cell_b(cell, solver);
                visions = self.find_all_visions(tv_a, cells, solver);
                visions.extend(self.find_all_visions(tv_b, cells, solver));
            },
            TripleVisionOption::AC => {
                let mut tv_a = triple_vision.clone();
                tv_a.add_cell_a(cell, solver);
                let mut tv_c = triple_vision.clone();
                tv_c.add_cell_c(cell, solver);
                visions = self.find_all_visions(tv_a, cells, solver);
                visions.extend(self.find_all_visions(tv_c, cells, solver));
            },
            TripleVisionOption::BC => {
                let mut tv_b = triple_vision.clone();
                tv_b.add_cell_b(cell, solver);
                let mut tv_c = triple_vision.clone();
                tv_c.add_cell_c(cell, solver);
                visions = self.find_all_visions(tv_b, cells, solver);
                visions.extend(self.find_all_visions(tv_c, cells, solver));
            },
            TripleVisionOption::ABC => {
                let mut tv_a = triple_vision.clone();
                tv_a.add_cell_a(cell, solver);
                let mut tv_b = triple_vision.clone();
                tv_b.add_cell_b(cell, solver);
                let mut tv_c = triple_vision.clone();
                tv_c.add_cell_c(cell, solver);
                visions = self.find_all_visions(tv_a, cells, solver);
                visions.extend(self.find_all_visions(tv_b, cells, solver));
                visions.extend(self.find_all_visions(tv_c, cells, solver));
            },
        }
        visions
    }
}


#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum TripleVisionOption {
    None,
    A,
    B,
    C,
    AB,
    AC,
    BC,
    ABC,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
struct TripleVision {
    a_cells: CellSet,
    a_vision: CellSet,
    b_cells: CellSet,
    b_vision: CellSet,
    c_cells: CellSet,
    c_vision: CellSet,
}

impl TripleVision {
    fn new(cell_a: CellCoords, cell_b: CellCoords, cell_c: CellCoords, solver: &Solver) -> Self {
        Self {
            a_cells: CellSet::single(cell_a),
            a_vision: solver.get_vision(cell_a),
            b_cells: CellSet::single(cell_b),
            b_vision: solver.get_vision(cell_b),
            c_cells: CellSet::single(cell_c),
            c_vision: solver.get_vision(cell_c),
        }
    }

    fn single(cell: CellCoords, solver: &Solver) -> Self {
        Self {
            a_cells: CellSet::single(cell),
            a_vision: solver.get_vision(cell),
            b_cells: CellSet::new(),
            b_vision: CellSet::new(),
            c_cells: CellSet::new(),
            c_vision: CellSet::new(),
        }
    }

    fn get_all_cells(&self) -> CellSet {
        let mut all_cells = self.a_cells.clone();
        all_cells.insert_all(&self.b_cells);
        all_cells.insert_all(&self.c_cells);
        all_cells
    }

    fn get_vision_overlap(&self) -> CellSet {
        let ab = CellSet::intersection(&self.a_vision, &self.b_vision);
        CellSet::intersection(&ab, &self.c_vision)
    }

    fn get_options(&self, cell: CellCoords) -> TripleVisionOption {
        let valid_a = !self.a_vision.contains(cell);
        let valid_b = !self.b_vision.contains(cell);
        let valid_c = !self.c_vision.contains(cell);
        match (valid_a, valid_b, valid_c) {
            (false, false, false) => TripleVisionOption::None,
            (false, false, true) => TripleVisionOption::C,
            (false, true, false) => TripleVisionOption::B,
            (false, true, true) => TripleVisionOption::BC,
            (true, false, false) => TripleVisionOption::A,
            (true, false, true) => TripleVisionOption::AC,
            (true, true, false) => TripleVisionOption::AB,
            (true, true, true) => TripleVisionOption::ABC,
        }
    }

    fn add_cell_a(&mut self, cell: CellCoords, solver: &Solver) {
        self.a_cells.insert(cell);
        let new_vision = solver.get_vision(cell);
        self.a_vision.insert_all(&new_vision);
    }

    fn add_cell_b(&mut self, cell: CellCoords, solver: &Solver) {
        self.b_cells.insert(cell);
        let new_vision = solver.get_vision(cell);
        self.b_vision.insert_all(&new_vision);
    }

    fn add_cell_c(&mut self, cell: CellCoords, solver: &Solver) {
        self.c_cells.insert(cell);
        let new_vision = solver.get_vision(cell);
        self.c_vision.insert_all(&new_vision);
    }
}

#[cfg(test)]
mod tests {
    use sudoku::bit_set::BitSet;
    use sudoku::cell_set::{CellCoords, CellSet};
    use sudoku::digit::Digit;
    use crate::solve_strategy::triple_vision_overlap::TripleVisionOverlapStrategy;
    use crate::solver::Solver;

    #[test]
    fn test_triple_vision_overlap() {
        let solver = Solver::new();
        let triples = CellSet::from_indices([1,8,9,15,20,25,28,33,38,43,45].iter().copied());
        let result = TripleVisionOverlapStrategy.find_vision_overlap(&triples, &solver);
        assert!(result.is_ok());
        let (vision_overlap, triple_vision) = result.unwrap();
        assert_eq!(vision_overlap.size(), 19);
        assert!(triple_vision.is_none());
        assert!(vision_overlap.contains(CellCoords::new(Digit::Six, Digit::Nine)));
    }

    #[test]
    fn single_option() {
        let solver = Solver::new();
        let triples = CellSet::from_indices([1,7,9,17,18,71,72,78,79].iter().copied());

        let (tv, remaining) = TripleVisionOverlapStrategy.preprocess(&triples, &solver);
        assert!(tv.is_some());
        assert_eq!(remaining.size(), triples.size() - 3);

        let all_visions = TripleVisionOverlapStrategy.find_all_visions(tv.unwrap(), remaining, &solver);
        assert_eq!(all_visions.len(), 1);

        let result = TripleVisionOverlapStrategy.find_vision_overlap(&triples, &solver);
        assert!(result.is_ok());
        let (vision_overlap, triple_vision) = result.unwrap();
        assert_eq!(vision_overlap.size(), 25);
        assert!(triple_vision.is_some());
        let triple_vision = triple_vision.unwrap();
        assert_eq!(triple_vision.a_cells, CellSet::from_indices([7,9,78].iter().copied()));
        assert_eq!(triple_vision.b_cells, CellSet::from_indices([17,18,79].iter().copied()));
        assert_eq!(triple_vision.c_cells, CellSet::from_indices([1,71,72].iter().copied()));
    }
}
