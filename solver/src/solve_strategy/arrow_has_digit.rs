use std::collections::{BTreeMap, BinaryHeap};
use sudoku::bit_set::BitSet;
use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::digit::Digit;
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solve_strategy::{SolveStrategy, SolveStrategyName};
use crate::solver::Solver;
use crate::variant_rules::arrow_rule::ArrowRule;

pub struct ArrowHasDigitStrategy;

impl SolveStrategy for ArrowHasDigitStrategy {
    fn new() -> Self {
        Self
    }

    fn get_name(&self) -> SolveStrategyName {
        SolveStrategyName::ArrowHasDigit
    }

    fn try_strategy(&self, solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
        let possible_arrows = solver.get_variant_manager().get_arrows();
        if possible_arrows.is_none() || possible_arrows.as_ref().unwrap().len() == 0 {
            return Ok(BinaryHeap::new());
        }
        let mut heap = BinaryHeap::new();
        // for every arrow, check its non-trivial regions for digits that must go on the arrow
        for arrow in possible_arrows.as_ref().unwrap().iter() {
            let regions = arrow.get_nontrivial_groups(solver);
            if regions.len() > 0 {
                let possibilities = arrow.get_valid_options(solver, grid);
                for region in regions {
                    let events = self.check_arrow_region(grid, arrow, &region, &possibilities)?;
                    if events.len() > 0 {
                        heap.extend(events);
                    }
                }
            }
        }
        Ok(heap)
    }
}

impl ArrowHasDigitStrategy {
    fn check_arrow_region(&self, grid: &Grid, arrow: &ArrowRule, region: &CellSet, possibilities: &Vec<BTreeMap<CellCoords, Digit>>) -> Result<Vec<SolveEvent>, SolveError> {
        let intersection_set = arrow.get_intersection(region);
        let intersection_vec: Vec<CellCoords> = intersection_set.into_iter().collect();
        // find any digit(s) that are required to go in the intersection to fill the arrow
        let mut required_digits = DigitSet::full();
        for possibility in possibilities {
            let mut digits = DigitSet::new();
            for coord in intersection_vec.iter() {
                let digit = possibility.get(&coord);
                if digit.is_none() {
                    return Err(SolveError::ConstraintError)
                }
                digits.insert(*digit.unwrap());
            }
            required_digits = DigitSet::intersection(&required_digits, &digits);
            if required_digits.size() == 0 {
                break;
            }
        }
        let mut events = Vec::new();
        if required_digits.size() > 0 {
            // there are one or more digits that must be on the arrow within this group.
            // so remove those digits from the remainder of this region.
            let mut remainder = region.clone();
            remainder.remove_all(&intersection_set);
            for coords in remainder.into_iter() {
                if !grid.get_cell(coords).has_digit() {
                    let cell_possibilities = grid.get_cell(coords).get_possibilities();
                    if DigitSet::intersection(&cell_possibilities, &required_digits).size() > 0 {
                        events.push(SolveEvent::RemovePossibilities(coords, required_digits.clone()));
                    }
                }
            }
        }
        Ok(events)
    }
}
