use std::collections::BinaryHeap;
use sudoku::bit_set::BitSet;
use sudoku::cell_set::CellSet;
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
        for digit in Digit::iterator() {
            let row = CellSet::new_row(digit);
            let events = check_group_only_placement(grid, &row)?;
            if events.len() > 0 {
                heap.extend(events);
            }
            let col = CellSet::new_column(digit);
            let events = check_group_only_placement(grid, &col)?;
            if events.len() > 0 {
                heap.extend(events);
            }
            let box_group = CellSet::new_box(digit);
            let events = check_group_only_placement(grid, &box_group)?;
            if events.len() > 0 {
                heap.extend(events);
            }
        }
        for group in solver.get_extra_regions() {
            let events = check_group_only_placement(grid, &group)?;
            if events.len() > 0 {
                heap.extend(events);
            }
        }
        Ok(heap)
    }
}

fn check_group_only_placement(grid: &Grid, group: &CellSet) -> Result<Vec<SolveEvent>, SolveError> {
    if group.size() != GROUP_SIZE {
        return Err(SolveError::InvalidGroupSize(group.clone()));
    }
    // get the possibilities for every cell in the group that isn't already set.
    let mut possibilities = Vec::new();
    for coords in group.into_iter() {
        if !grid.get_cell(coords).has_digit() {
            possibilities.push((coords, grid.get_cell(coords).get_possibilities()));
        }
    }
    // check each digit to see if it only appears once in all the above possibilities sets.
    let mut events = Vec::new();
    for digit in Digit::iterator() {
        let mut only_option = Ok(None);
        for (coords, possible_digits) in possibilities.iter() {
            if possible_digits.contains(digit) {
                if only_option.is_ok() {
                    if only_option.unwrap().is_none() {
                        only_option = Ok(Some(*coords));
                    } else {
                        only_option = Err(false);
                        break;
                    }
                }
            }
        }
        if let Ok(Some(coords)) = only_option {
            events.push(SolveEvent::WriteDigit(coords, digit));
        }
    }
    Ok(events)
}
