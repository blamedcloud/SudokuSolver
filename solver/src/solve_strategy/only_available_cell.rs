use std::collections::BinaryHeap;
use sudoku::bit_set::BitSet;
use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::color::{ColorSet, ColorType};
use sudoku::digit::Digit;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::{SolveStrategy, GROUP_SIZE, SolveStrategyName};
use crate::solver::Solver;

pub struct OnlyAvailableCellStrategy;

impl SolveStrategy for OnlyAvailableCellStrategy {
    fn new() -> Self {
        Self
    }

    fn get_name(&self) -> SolveStrategyName {
        SolveStrategyName::OnlyAvailableCell
    }

    fn try_strategy(&self, solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
        let mut heap = BinaryHeap::new();
        // for every 9-cell region, check if there are any digits that can only go in one cell.
        let has_color = grid.has_exact_digit_color();
        for group in solver.get_full_regions() {
            let events = self.check_group_only_placement(grid, &group)?;
            if events.len() > 0 {
                heap.extend(events);
            }
            if has_color {
                let events = self.check_group_only_placement_color(grid, &group)?;
                if events.len() > 0 {
                    heap.extend(events);
                }
            }
        }
        Ok(heap)
    }
}

impl OnlyAvailableCellStrategy {

    fn check_group_only_placement(&self, grid: &Grid, group: &CellSet) -> Result<Vec<SolveEvent>, SolveError> {
        if group.size() != GROUP_SIZE {
            return Err(SolveError::InvalidGroupSize(group.clone()));
        }
        // get the possibilities for every cell in the group that isn't already set.
        let mut possibilities = Vec::new();
        for coords in group.into_iter() {
            if !grid.get_cell(coords).has_digit() {
                let digits = grid.get_cell(coords).get_possible_digits().unwrap();
                possibilities.push((coords, *digits));
            }
        }
        // check each digit to see if it only appears once in all the above possibilities sets.
        let mut events = Vec::new();
        for digit in Digit::iterator() {
            let only_option = self.find_only_possible(digit, &possibilities);
            if let Some(coords) = only_option {
                events.push(SolveEvent::WriteDigit(coords, digit));
            }
        }
        Ok(events)
    }

    fn check_group_only_placement_color(&self, grid: &Grid, group: &CellSet) -> Result<Vec<SolveEvent>, SolveError> {
        if group.size() != GROUP_SIZE {
            return Err(SolveError::InvalidGroupSize(group.clone()));
        }
        let exact_digit_colors = grid.get_colors_by_type().get(&ColorType::ExactDigit).unwrap();
        let mut possibilities = Vec::new();
        for coords in group.into_iter() {
            let possible_colors = ColorSet::intersection(exact_digit_colors, grid.get_cell(coords).get_color_data().get_possible_colors());
            if possible_colors.size() > 0 {
                possibilities.push((coords, possible_colors));
            }
        }
        let mut events = Vec::new();
        for color in exact_digit_colors.into_iter() {
            let only_option = self.find_only_possible(color, &possibilities);
            if let Some(coords) = only_option {
                events.push(SolveEvent::WriteColor(coords, color));
            }
        }
        Ok(events)
    }

    fn find_only_possible<K: Copy, T: Copy>(&self, k: K, vec: &Vec<(CellCoords, impl BitSet<K, T>)>) -> Option<CellCoords> {
        let mut only_option = None;
        for (coords, possible) in vec.iter() {
            if possible.contains(k) {
                if only_option.is_none() {
                    only_option = Some(*coords);
                } else {
                    only_option = None;
                    break;
                }
            }
        }
        only_option
    }
}
