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
use crate::variant_rules::arrow_rule::{ArrowOptions, ArrowRule};

pub struct ArrowPairStrategy;

impl SolveStrategy for ArrowPairStrategy {
    fn new() -> Self {
        Self
    }

    fn get_name(&self) -> SolveStrategyName {
        SolveStrategyName::ArrowPairs
    }

    fn try_strategy(&self, solver: &Solver, grid: &Grid) -> Result<BinaryHeap<SolveEvent>, SolveError> {
        let possible_arrows = solver.get_variant_manager().get_arrows();
        if possible_arrows.is_none() || possible_arrows.as_ref().unwrap().len() < 2 {
            return Ok(BinaryHeap::new());
        }
        let mut heap = BinaryHeap::new();
        let arrows = possible_arrows.as_ref().unwrap();
        for i in 0..(arrows.len()-1) {
            for j in i+1..arrows.len() {
                if self.is_valid_pair(&arrows[i], &arrows[j], solver, grid) {
                    let events = self.check_pair_options(&arrows[i], &arrows[j], solver, grid)?;
                    if events.len() > 0 {
                        heap.extend(events);
                    }
                }
            }
        }
        Ok(heap)
    }
}

impl ArrowPairStrategy {

    // two arrows make a valid pair for this strategy if they share unfilled cells in common,
    // or if at least one unfilled cell sees an unfilled cell in the other arrow.
    fn is_valid_pair(&self, arrow1: &ArrowRule, arrow2: &ArrowRule, solver: &Solver, grid: &Grid) -> bool {
        // check for intersection
        let unfilled1 = arrow1.get_unfilled_cells(grid);
        let unfilled2 = arrow2.get_unfilled_cells(grid);
        let intersection = CellSet::intersection(&unfilled1, &unfilled2);
        if intersection.size() > 0 {
            return true;
        }
        // check for vision
        for coord1 in unfilled1.into_iter() {
            for coord2 in unfilled2.into_iter() {
                if solver.get_variant_manager().see_each_other(coord1, coord2) {
                    return true;
                }
            }
        }
        false
    }

    fn check_pair_options(&self, arrow1: &ArrowRule, arrow2: &ArrowRule, solver: &Solver, grid: &Grid) -> Result<Vec<SolveEvent>, SolveError> {
        let options1 = arrow1.get_valid_options(solver, grid);
        let options2 = arrow2.get_valid_options(solver, grid);

        let complete_options = self.consolidate_options(solver, &options1, &options2);
        if complete_options.is_empty() {
            return Err(SolveError::ConstraintError);
        }

        let mut events = Vec::new();
        let mut cell_possibilities = BTreeMap::new();
        for coords in complete_options[0].keys() {
            cell_possibilities.insert(*coords, DigitSet::new());
        }
        for option in complete_options {
            for (coord, digit) in option {
                cell_possibilities.get_mut(&coord).unwrap().insert(digit);
            }
        }
        for (coord, digits) in cell_possibilities {
            if grid.get_cell(coord).get_possibilities() != &digits {
                events.push(SolveEvent::RemovePossibilities(coord, digits.complement()));
            }
        }
        Ok(events)
    }

    fn consolidate_options(&self, solver: &Solver, options1: &ArrowOptions, options2: &ArrowOptions) -> ArrowOptions {
        let mut final_options = ArrowOptions::new();
        for option1 in options1 {
            for option2 in options2 {
                let full_option = self.combine_options(solver, option1, option2);
                if full_option.is_some() {
                    final_options.push(full_option.unwrap());
                }
            }
        }
        final_options
    }

    fn combine_options(&self, solver: &Solver, option1: &BTreeMap<CellCoords, Digit>, option2: &BTreeMap<CellCoords, Digit>) -> Option<BTreeMap<CellCoords, Digit>> {
        for (coord1, digit1) in option1 {
            for (coord2, digit2) in option2 {
                if coord1 == coord2 && digit1 != digit2 {
                    return None;
                }
                if solver.get_variant_manager().see_each_other(*coord1, *coord2) && digit1 == digit2 {
                    return None;
                }
            }
        }
        let mut combined = option1.clone();
        combined.extend(option2.clone());
        Some(combined)
    }
}
