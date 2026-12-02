use std::collections::BinaryHeap;
use sudoku::bit_set::BitSet;
use sudoku::cell_set::CellSet;
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::{SolveStrategy, SolveStrategyName, GROUP_SIZE};
use crate::solver::Solver;

pub struct GroupIntersectionStrategy;

impl SolveStrategy for GroupIntersectionStrategy {
    fn new() -> Self {
        Self
    }

    fn get_name(&self) -> SolveStrategyName {
        SolveStrategyName::GroupIntersection
    }

    fn try_strategy(&self, solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
        // for every pair of 9-cell regions, check if any digit(s) must go in the intersection if you
        // consider one of the regions. Remove those digit(s) as possibilities in the other region.
        let groups = solver.get_full_regions();
        let mut heap = BinaryHeap::new();
        for i in 0..(groups.len()-1) {
            for j in (i+1)..groups.len() {
                let intersection = CellSet::intersection(&groups[i], &groups[j]);
                if intersection.size() > 1 {
                    let events = self.check_group_intersection(grid, &groups[i], &groups[j], &intersection)?;
                    if events.len() > 0 {
                        heap.extend(events);
                    }
                }
            }
        }
        Ok(heap)
    }
}

impl GroupIntersectionStrategy {

    fn check_group_intersection(&self, grid: &Grid, group1: &CellSet, group2: &CellSet, intersection: &CellSet) -> Result<Vec<SolveEvent>, SolveError> {
        if group1.size() != GROUP_SIZE {
            return Err(SolveError::InvalidGroupSize(group1.clone()));
        }
        if group2.size() != GROUP_SIZE {
            return Err(SolveError::InvalidGroupSize(group2.clone()));
        }

        // find the digits that are possible to put in the intersected cells
        let mut check_digits = DigitSet::new();
        for coord in intersection.clone().into_iter() {
            if !grid.get_cell(coord).has_digit() {
                check_digits.insert_all(grid.get_cell(coord).get_possibilities());
            }
        }

        // find the digits that are possible to put in the remaining cells of group1
        let mut remainder1 = group1.clone();
        remainder1.remove_all(intersection);
        let mut remainder1_digits = DigitSet::new();
        for coord in remainder1.clone().into_iter() {
            remainder1_digits.insert_all(grid.get_cell(coord).get_possibilities());
        }

        // find the digits that are possible to put in the remaining cells of group2
        let mut remainder2 = group2.clone();
        remainder2.remove_all(intersection);
        let mut remainder2_digits = DigitSet::new();
        for coord in remainder2.clone().into_iter() {
            remainder2_digits.insert_all(grid.get_cell(coord).get_possibilities());
        }

        // if there are any digits that can go in the intersection but not in one of the remainders,
        // then those digit(s) must be in the intersection. Therefore, they cannot go in the other
        // remainder either. So, we can create events to pull them out.
        let mut events = Vec::new();

        let mut not_in_remainder1 = check_digits.clone();
        not_in_remainder1.remove_all(&remainder1_digits);
        if not_in_remainder1.size() > 0 {
            for coords in remainder2.into_iter() {
                if !grid.get_cell(coords).has_digit() {
                    let cell_possibilities = grid.get_cell(coords).get_possibilities();
                    if DigitSet::intersection(cell_possibilities, &not_in_remainder1).size() > 0 {
                        events.push(SolveEvent::RemovePossibilities(coords, not_in_remainder1.clone()));
                    }
                }
            }
        }

        let mut not_in_remainder2 = check_digits.clone();
        not_in_remainder2.remove_all(&remainder2_digits);
        if not_in_remainder2.size() > 0 {
            for coords in remainder1.into_iter() {
                if !grid.get_cell(coords).has_digit() {
                    let cell_possibilities = grid.get_cell(coords).get_possibilities();
                    if DigitSet::intersection(cell_possibilities, &not_in_remainder2).size() > 0 {
                        events.push(SolveEvent::RemovePossibilities(coords, not_in_remainder2.clone()));
                    }
                }
            }
        }

        Ok(events)
    }
}
