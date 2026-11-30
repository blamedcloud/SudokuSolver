use std::collections::{BTreeSet, BinaryHeap};
use sudoku::bit_set::BitSet;
use sudoku::cell_set::CellSet;
use sudoku::digit::Digit;
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solver::Solver;

const GROUP_SIZE: u8 = 9; // a full group of every digit has 9 cells

// Solve strategies should ideally be ordered from least computationally
// expensive to most expensive. (Maybe also by how likely they are to help?)
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum SolveStrategy {
    CheckOnlyPlacement,
    CheckGroupIntersection,
}

impl SolveStrategy {
    pub fn default_iterator() -> impl Iterator<Item = SolveStrategy> {
        [SolveStrategy::CheckOnlyPlacement, SolveStrategy::CheckGroupIntersection].iter().copied()
    }

    pub fn full_strategy_list() -> Vec<SolveStrategy> {
        vec![SolveStrategy::CheckOnlyPlacement, SolveStrategy::CheckGroupIntersection]
    }
}

pub struct StrategyManager {
    strategy_vec: Option<Vec<SolveStrategy>>,
    strategy_set: Option<BTreeSet<SolveStrategy>>,
}

impl StrategyManager {
    pub fn new() -> Self {
        Self {
            strategy_vec: None,
            strategy_set: None,
        }
    }

    pub fn empty() -> Self {
        Self {
            strategy_vec: Some(Vec::new()),
            strategy_set: Some(BTreeSet::new()),
        }
    }

    pub fn singleton(strategy: SolveStrategy) -> Self {
        let strategy_vec = Some(vec![strategy]);
        let mut strategy_set = Some(BTreeSet::new());
        strategy_set.as_mut().unwrap().insert(strategy);
        Self {
            strategy_vec,
            strategy_set,
        }
    }

    pub fn add_strategy(&mut self, strategy: SolveStrategy) {
        if self.strategy_set.is_none() {
            self.strategy_vec = Some(vec![strategy]);
            self.strategy_set = Some(BTreeSet::new());
            self.strategy_set.as_mut().unwrap().insert(strategy);
        } else {
            if !self.strategy_set.as_ref().unwrap().contains(&strategy) {
                self.strategy_vec.as_mut().unwrap().push(strategy);
                self.strategy_set.as_mut().unwrap().insert(strategy);
            }
        }
    }

    pub fn get_strategy_iter(&self) -> impl Iterator<Item = SolveStrategy> {
        if let Some(vec) = &self.strategy_vec {
            vec.clone().into_iter()
        } else {
            SolveStrategy::full_strategy_list().into_iter()
        }
    }
}

pub fn try_solve(solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
    for strategy in solver.get_strategy_manager().get_strategy_iter() {
        match strategy {
            SolveStrategy::CheckOnlyPlacement => {
                let heap = try_check_only_placement(solver, grid)?;
                if heap.len() > 0 {
                    return Ok(heap);
                }
            },
            SolveStrategy::CheckGroupIntersection => {
                let heap = try_check_group_intersection(solver, grid)?;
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

fn try_check_group_intersection(solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
    let mut groups = solver.get_extra_regions();
    for digit in Digit::iterator() {
        groups.push(CellSet::new_row(digit));
        groups.push(CellSet::new_column(digit));
        groups.push(CellSet::new_box(digit));
    }
    let mut heap = BinaryHeap::new();
    for i in 0..(groups.len()-1) {
        for j in (i+1)..groups.len() {
            let intersection = CellSet::intersection(&groups[i], &groups[j]);
            if intersection.size() > 1 {
                let events = check_group_intersection(grid, &groups[i], &groups[j], &intersection)?;
                if events.len() > 0 {
                    heap.extend(events);
                }
            }
        }
    }
    Ok(heap)
}

fn check_group_intersection(grid: &Grid, group1: &CellSet, group2: &CellSet, intersection: &CellSet) -> Result<Vec<SolveEvent>, SolveError> {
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
