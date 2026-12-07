use std::collections::{BTreeMap, BinaryHeap};
use sudoku::bit_set::BitSet;
use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::{SolveStrategy, SolveStrategyName};
use crate::solver::Solver;

pub struct PairVisionOverlapStrategy;

const MINIMUM_CELLS_PAIRS: u8 = 4;

impl SolveStrategy for PairVisionOverlapStrategy {
    fn new() -> Self {
        Self
    }

    fn get_name(&self) -> SolveStrategyName {
        SolveStrategyName::PairVisionOverlap
    }

    fn try_strategy(&self, solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
        let mut heap = BinaryHeap::new();
        let all_pairs = self.find_all_pairs(grid);
        for (digits, cells) in all_pairs {
            if cells.size() >= MINIMUM_CELLS_PAIRS {
                let vision_overlap = self.find_vision_overlap(&cells, solver)?;
                for cell in vision_overlap {
                    if !grid.get_cell(cell).has_digit() {
                        let cell_digits = grid.get_cell(cell).get_possible_digits().unwrap();
                        if cell_digits.nonempty_intersection(&digits) {
                            heap.push(SolveEvent::RemoveDigitPossibilities(cell, digits))
                        }
                    }
                }
            }
        }
        Ok(heap)
    }
}

impl PairVisionOverlapStrategy {
    fn find_all_pairs(&self, grid: &Grid) -> BTreeMap<DigitSet, CellSet> {
        grid.find_all_n_sets(2)
    }

    fn find_vision_overlap(&self, cells: &CellSet, solver: &Solver) -> Result<CellSet, SolveError> {
        if cells.size() < MINIMUM_CELLS_PAIRS {
            return Err(SolveError::ConstraintError);
        }
        let mut overlap_cells = CellSet::new();
        for cell_a in cells.into_iter() {
            let mut remaining = cells.clone();
            remaining.remove(cell_a);
            let (mut pair_vision, mut leftovers, mut valid) = PairVision::construct(cell_a, remaining, solver);
            while valid && leftovers.size() > 0 {
                (leftovers, valid) = pair_vision.add_cells(leftovers, solver);
            }
            overlap_cells.insert_all(&pair_vision.get_vision_overlap());
            if leftovers.size() == 0 {
                break;
            }
        }
        Ok(overlap_cells)
    }
}


#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
struct PairVision {
    a_cells: CellSet,
    b_cells: CellSet,
    a_vision: CellSet,
    b_vision: CellSet,
}

impl PairVision {
    fn construct(first_cell: CellCoords, remaining: CellSet, solver: &Solver) -> (Self, CellSet, bool) {
        let mut pair_vision = Self {
            a_cells: CellSet::single(first_cell),
            b_cells: CellSet::new(),
            a_vision: solver.get_vision(first_cell),
            b_vision: CellSet::new(),
        };
        let (leftovers, valid) = pair_vision.add_cells(remaining, solver);
        (pair_vision, leftovers, valid)
    }

    fn add_cells(&mut self, mut cells: CellSet, solver: &Solver) -> (CellSet, bool) {
        let new_a_cells = CellSet::intersection(&cells, &self.b_vision);
        let new_b_cells = CellSet::intersection(&cells, &self.a_vision);
        if new_a_cells.size() == 0 && new_b_cells.size() == 0 {
            (cells, false)
        } else {
            self.a_cells.insert_all(&new_a_cells);
            self.b_cells.insert_all(&new_b_cells);
            cells.remove_all(&new_a_cells);
            cells.remove_all(&new_b_cells);
            for cell in new_a_cells.into_iter() {
                self.a_vision.insert_all(&solver.get_vision(cell));
            }
            for cell in new_b_cells.into_iter() {
                self.b_vision.insert_all(&solver.get_vision(cell));
            }
            (cells, true)
        }
    }

    fn get_vision_overlap(&self) -> CellSet {
        CellSet::intersection(&self.a_vision, &self.b_vision)
    }
}
