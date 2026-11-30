use std::collections::BinaryHeap;
use sudoku::bit_set::BitSet;
use sudoku::cell_set::CellSet;
use sudoku::digit::Digit;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solver::Solver;

const GROUP_SIZE: u8 = 9; // a full group of every digit has 9 cells

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum SolveStrategy {
    CheckOnlyPlacement,
}

impl SolveStrategy {
    pub fn iterator() -> impl Iterator<Item = SolveStrategy> {
        [SolveStrategy::CheckOnlyPlacement].iter().copied()
    }
}

pub fn try_solve(solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
    for strategy in SolveStrategy::iterator() {
        match strategy {
            SolveStrategy::CheckOnlyPlacement => {
                let heap = try_check_only_placement(solver, grid)?;
                if heap.len() > 0 {
                    return Ok(heap);
                }
            }
        }
    }
    Ok(BinaryHeap::new())
}

fn try_check_only_placement(solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
    let mut heap = BinaryHeap::new();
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

fn check_group_only_placement(grid: &Grid, group: &CellSet) -> Result<Vec<SolveEvent>, SolveError> {
    if group.size() != GROUP_SIZE {
        return Err(SolveError::InvalidGroupSize(group.clone()));
    }
    let mut possibilities = Vec::new();
    for coords in group.into_iter() {
        possibilities.push((coords, grid.get_cell(coords).get_possibilities()));
    }
    let mut events = Vec::new();
    for digit in Digit::iterator() {
        let mut only_option = Ok(None);
        for (coords, possible_digits) in possibilities.iter() {
            if possible_digits.contains(digit) {
                if only_option.is_ok() {
                    if  only_option.unwrap() == None {
                        only_option = Ok(Some(*coords));
                    } else {
                        only_option = Err(false);
                        break;
                    }
                }
            }
        }
        if let Ok(Some(coords)) = only_option {
            events.push(SolveEvent::WriteDigit(coords, digit))
        }
    }
    Ok(events)
}
