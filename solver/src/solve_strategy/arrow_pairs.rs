use std::collections::{BTreeMap, BinaryHeap};
use sudoku::bit_set::BitSet;
use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::digit::Digit;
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

        let complete_options = self.consolidate_options(&options1, &options2, solver, grid);
        ArrowRule::create_events(&complete_options, grid)
    }

    fn consolidate_options(&self, options1: &ArrowOptions, options2: &ArrowOptions, solver: &Solver, grid: &Grid) -> ArrowOptions {
        let mut final_options = ArrowOptions::new();
        for option1 in options1 {
            for option2 in options2 {
                let full_option = self.combine_options(option1, option2, solver, grid);
                if full_option.is_some() {
                    final_options.push(full_option.unwrap());
                }
            }
        }
        final_options
    }

    fn combine_options(&self, option1: &BTreeMap<CellCoords, Digit>, option2: &BTreeMap<CellCoords, Digit>, solver: &Solver, grid: &Grid) -> Option<BTreeMap<CellCoords, Digit>> {
        for (coord1, digit1) in option1 {
            for (coord2, digit2) in option2 {
                if coord1 == coord2 {
                    if digit1 != digit2 {
                        return None;
                    }
                } else {
                    if solver.get_variant_manager().see_each_other(*coord1, *coord2) && digit1 == digit2 {
                        return None;
                    }
                    if digit1 != digit2 && grid.has_same_exact_digit_color(coord1, coord2) {
                        return None;
                    }
                }
            }
        }
        let mut combined = option1.clone();
        combined.extend(option2.clone());
        Some(combined)
    }
}

#[cfg(test)]
mod tests {
    use sudoku::bit_set::BitSet;
    use sudoku::cell::DigitData;
    use sudoku::cell_set::{CellCoords, CellSet};
    use sudoku::color::ColorType;
    use sudoku::digit::Digit;
    use sudoku::digit_set::DigitSet;
    use sudoku::grid::Grid;
    use crate::solve_event::SolveEvent;
    use crate::solve_strategy::arrow_pairs::ArrowPairStrategy;
    use crate::solve_strategy::SolveStrategy;
    use crate::solver::Solver;
    use crate::variant_rules::arrow_rule::ArrowRule;
    use crate::variant_rules::variant_builder::VariantBuilder;

    fn solver_from_arrows(arrow1: ArrowRule, arrow2: ArrowRule) -> Solver {
        let mut builder = VariantBuilder::new();
        builder.add_arrow_rule(arrow1);
        builder.add_arrow_rule(arrow2);
        let vm = builder.into();
        let mut solver = Solver::new();
        solver.set_variant_manager(vm);
        solver
    }

    #[test]
    fn test_5arrow_cells() {
        let circle1 = CellCoords::new(Digit::One, Digit::One);
        let arrow_cells1 = CellSet::from_indices([1,2,3].iter().cloned());
        let arrow1 = ArrowRule::new(circle1, arrow_cells1);
        let circle2 = CellCoords::new(Digit::One, Digit::Nine);
        let arrow_cells2 = CellSet::from_indices([6,7].iter().cloned());
        let arrow2 = ArrowRule::new(circle2, arrow_cells2);

        let solver = solver_from_arrows(arrow1, arrow2);
        let grid = Grid::new();

        let result = ArrowPairStrategy.try_strategy(&solver, &grid);
        assert!(result.is_ok());
        let mut heap = result.unwrap();
        assert_eq!(heap.len(), 7);
        let ds12345 = DigitSet::from_data(62);
        let ds89 = DigitSet::from_data(768);
        let ds789 = DigitSet::from_data(896);
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle2, ds12345));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(7).unwrap(), ds89));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(6).unwrap(), ds89));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(3).unwrap(), ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(2).unwrap(), ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(1).unwrap(), ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle1, ds12345));
    }

    #[test]
    fn test_color_arrows() {
        let circle1 = CellCoords::new(Digit::Four, Digit::One);
        let arrow_cells1 = CellSet::from_indices([28,19,20].iter().cloned());
        let arrow1 = ArrowRule::new(circle1, arrow_cells1);
        let circle2 = CellCoords::new(Digit::Four, Digit::Nine);
        let arrow_cells2 = CellSet::from_indices([34,25,24].iter().cloned());
        let arrow2 = ArrowRule::new(circle2, arrow_cells2);

        let solver = solver_from_arrows(arrow1, arrow2);
        let mut grid = Grid::new();

        let options1 = arrow1.get_valid_options(&solver, &grid);
        let options2 = arrow2.get_valid_options(&solver, &grid);
        // 1 [make 4] + 2 [make 5] + (6+1) [make 6] + (6+3) [make 7] + (6*2+3) [make 8] + (6*3+3) [make 9] = 55
        assert_eq!(options1.len(), 55);
        assert_eq!(options2.len(), 55);
        assert!(ArrowPairStrategy.is_valid_pair(&arrow1, &arrow2, &solver, &grid));

        let combined_options = ArrowPairStrategy.consolidate_options(&options1, &options2, &solver, &grid);
        assert_eq!(combined_options.len(), 452); // source: trust me, bro
        let result = ArrowPairStrategy.try_strategy(&solver, &grid);
        assert!(result.is_ok());
        let mut heap = result.unwrap();
        assert_eq!(heap.len(), 8);
        let ds123 = DigitSet::from_data(14);
        let ds89 = DigitSet::from_data(768);
        let ds789 = DigitSet::from_data(896);
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle2, ds123));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(34).unwrap(), ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(28).unwrap(), ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle1, ds123));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(25).unwrap(), ds89));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(24).unwrap(), ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(20).unwrap(), ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(19).unwrap(), ds89));
        assert!(heap.is_empty());

        // now add some color and try again.
        let color1 = grid.add_new_color(ColorType::ExactDigit, DigitData::Undetermined(DigitSet::full()));
        let color2 = grid.add_new_color(ColorType::ExactDigit, DigitData::Undetermined(DigitSet::full()));
        grid.get_cell_mut(CellCoords::from_u8(28).unwrap()).get_color_data_mut().add_actual_color(color1);
        grid.get_cell_mut(CellCoords::from_u8(25).unwrap()).get_color_data_mut().add_actual_color(color1);
        grid.get_cell_mut(CellCoords::from_u8(34).unwrap()).get_color_data_mut().add_actual_color(color2);
        grid.get_cell_mut(CellCoords::from_u8(20).unwrap()).get_color_data_mut().add_actual_color(color2);

        // these shouldn't have changed
        let options1_c = arrow1.get_valid_options(&solver, &grid);
        let options2_c = arrow2.get_valid_options(&solver, &grid);
        assert_eq!(options1, options1_c);
        assert_eq!(options2, options2_c);

        // this should change
        let combined_options_c = ArrowPairStrategy.consolidate_options(&options1_c, &options2_c, &solver, &grid);
        assert!(combined_options_c.len() < combined_options.len());
        assert_eq!(combined_options_c.len(), 56);

        let result = ArrowPairStrategy.try_strategy(&solver, &grid);
        assert!(result.is_ok());
        let mut heap = result.unwrap();
        assert_eq!(heap.len(), 8);
        let ds12345 = DigitSet::from_data(62);
        let ds6789 = DigitSet::from_data(960);
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle2, ds12345));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(34).unwrap(), ds6789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(28).unwrap(), ds6789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle1, ds12345));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(25).unwrap(), ds6789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(24).unwrap(), ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(20).unwrap(), ds6789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(CellCoords::from_u8(19).unwrap(), ds789));
        assert!(heap.is_empty());
    }
}
