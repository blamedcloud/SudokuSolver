use std::collections::{BTreeMap, BinaryHeap};
use sudoku::bit_set::BitSet;
use sudoku::cell_set::{CellCoords, CellSet, GRID_SIZE};
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::{SolveStrategy, SolveStrategyName};
use crate::solver::Solver;

pub struct PairVisionOverlapStrategy;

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
            if cells.size() >= 3 {
                let vision_overlap = self.find_vision_overlap(&cells, solver)?;
                for cell in vision_overlap {
                    if !grid.get_cell(cell).has_digit() {
                        let cell_digits = grid.get_cell(cell).get_possible_digits().unwrap();
                        if DigitSet::intersection(&digits, &cell_digits).size() > 0 {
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
        let mut all_pairs: BTreeMap<DigitSet, CellSet> = BTreeMap::new();
        for i in 0..GRID_SIZE {
            let coord = CellCoords::from_u8(i).unwrap();
            let cell = grid.get_cell(coord);
            if !cell.has_digit() && cell.get_num_possible_digits() == 2 {
                let digits = cell.get_possible_digits().unwrap();
                if all_pairs.contains_key(&digits) {
                    all_pairs.get_mut(&digits).unwrap().insert(coord);
                } else {
                    all_pairs.insert(*digits, CellSet::single(coord));
                }
            }
        }
        all_pairs
    }

    fn find_vision_overlap(&self, cells: &CellSet, solver: &Solver) -> Result<CellSet, SolveError> {
        if cells.size() < 3 {
            return Err(SolveError::ConstraintError);
        }
        let mut overlap_cells = CellSet::new();
        for cell_a in cells.into_iter() {
            let mut remaining = cells.clone();
            remaining.remove(cell_a);
            let mut a_cells = CellSet::single(cell_a);
            let mut b_cells = CellSet::new();
            let mut vision_a = solver.get_vision(cell_a);
            let mut vision_b = CellSet::new();
            while remaining.size() > 0 {
                let new_a_cells = CellSet::intersection(&remaining, &vision_b);
                let new_b_cells = CellSet::intersection(&remaining, &vision_a);
                if new_a_cells.size() == 0 && new_b_cells.size() == 0 {
                    break;
                } else {
                    a_cells.insert_all(&new_a_cells);
                    b_cells.insert_all(&new_b_cells);
                    remaining.remove_all(&new_a_cells);
                    remaining.remove_all(&new_b_cells);
                    for cell in new_a_cells.into_iter() {
                        vision_a.insert_all(&solver.get_vision(cell))
                    }
                    for cell in new_b_cells.into_iter() {
                        vision_b.insert_all(&solver.get_vision(cell))
                    }
                }
            }
            overlap_cells.insert_all(&CellSet::intersection(&vision_a, &vision_b));
            if remaining.size() == 0 {
                break;
            }
        }
        Ok(overlap_cells)
    }
}
