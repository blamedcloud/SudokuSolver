use std::collections::{BTreeMap, BTreeSet};
use sudoku::bit_set::BitSet;
use sudoku::cell::DigitData;
use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::color::{Color, ColorSet, ColorType};
use sudoku::digit::Digit;
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::solve_event::SolveEvent;
use crate::solver::Solver;
use crate::variant_rules::{CellConstraints, VariantName};

// The standard arrow variant Sudoku means that the sum of the
// cells along the arrow is equal to the digit in the circle.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct ArrowRule {
    circle: CellCoords,
    arrow_cells: CellSet,
}

pub type ArrowOptions = Vec<BTreeMap<CellCoords, Digit>>;

impl ArrowRule {
    pub fn new(circle: CellCoords, arrow_cells: CellSet) -> Self {
        Self {
            circle,
            arrow_cells,
        }
    }

    pub fn get_unfilled_cells(&self, grid: &Grid) -> CellSet {
        let mut unfilled_cells = CellSet::new();
        if !grid.get_cell(self.circle).has_digit() {
            unfilled_cells.insert(self.circle);
        }
        for coord in self.arrow_cells.into_iter() {
            if !grid.get_cell(coord).has_digit() {
                unfilled_cells.insert(coord);
            }
        }
        unfilled_cells
    }

    pub fn get_nontrivial_groups(&self, solver: &Solver) -> Vec<CellSet> {
        let mut all_cells = self.arrow_cells.clone();
        all_cells.insert(self.circle);
        let mut nontrivial_groups = Vec::new();
        for region in solver.get_full_regions() {
            let intersection = CellSet::intersection(&all_cells, &region);
            // a region is non-trivial if it contains at least two arrow cells.
            if intersection.size() > 2 || (intersection.size() == 2 && !intersection.contains(self.circle)) {
                nontrivial_groups.push(region.clone());
            }
        }
        nontrivial_groups
    }

    pub fn get_intersection(&self, region: &CellSet) -> CellSet {
        let mut all_cells = self.arrow_cells.clone();
        all_cells.insert(self.circle);
        CellSet::intersection(&all_cells, region)
    }

    pub fn get_valid_options(&self, solver: &Solver, grid: &Grid) -> ArrowOptions {
        if self.arrow_cells.size() == 0 {
            return Vec::new();
        }
        let mut options = Vec::new();
        let cells: Vec<CellCoords> = self.arrow_cells.clone().into_iter().collect();
        let max_sum = match grid.get_cell(self.circle).get_digit_data() {
            DigitData::HasDigit(digit) => digit.number(),
            DigitData::Undetermined(digits) => digits.last().unwrap().number()
        };
        let index = 0;
        for digit in grid.get_cell(cells[index]).get_digit_iter() {
            let partial_sum = digit.number();
            if partial_sum + ((cells.len() - 1) as u8) <= max_sum {
                let mut option = BTreeMap::new();
                option.insert(cells[index], digit);
                if cells.len() == 1 {
                    options.push(option);
                } else {
                    options.extend(self.get_valid_suboptions(solver, grid, &cells, index + 1, option, partial_sum, max_sum))
                }
            }
        }
        // now add the circle to every option
        let has_color = grid.has_exact_digit_color();
        let mut complete_options = Vec::new();
        for mut map in options.into_iter() {
            let mut sum = 0;
            for digit in map.values() {
                sum += digit.number();
            }
            if let Some(digit) = Digit::from_u8(sum) && grid.get_cell(self.circle).check_digit(digit) {
                map.insert(self.circle, digit);
                if !has_color || self.validate_option_colors(&map, grid) {
                    complete_options.push(map);
                }
            }
        }
        complete_options
    }

    fn get_valid_suboptions(&self, solver: &Solver, grid: &Grid, cells: &Vec<CellCoords>, index: usize, partial_option: BTreeMap<CellCoords, Digit>, partial_sum: u8, max_sum: u8) -> ArrowOptions {
        let current_coords = cells[index];
        let mut options = Vec::new();
        for digit in grid.get_cell(current_coords).get_digit_iter(){
            let mut skip_digit = false;
            for (coords, old_digit) in partial_option.iter() {
                if digit == *old_digit && solver.get_variant_manager().see_each_other(current_coords, *coords) {
                    skip_digit = true;
                    break;
                }
            }
            if skip_digit {
                continue;
            }
            let new_sum = digit.number() + partial_sum;
            if new_sum + ((cells.len() - 1 - index) as u8) > max_sum {
                break;
            }
            // at this point, digit seems like a valid option for this cell, so recurse
            let mut option = partial_option.clone();
            option.insert(current_coords, digit);
            if index == cells.len() - 1 {
                options.push(option);
            } else {
                options.extend(self.get_valid_suboptions(solver, grid, cells, index + 1, option, new_sum, max_sum));
            }
        }
        options
    }

    fn validate_option_colors(&self, option: &BTreeMap<CellCoords, Digit>, grid: &Grid) -> bool {
        let exact_digit_colors = grid.get_colors_by_type().get(&ColorType::ExactDigit).unwrap();
        let mut colored_cells: BTreeMap<Color, CellSet> = BTreeMap::new();
        for cell in option.keys() {
            let colors = ColorSet::intersection(exact_digit_colors, grid.get_cell(*cell).get_color_data().get_actual_colors());
            if colors.size() > 1 {
                return false;
            } else if colors.size() == 1 {
                let color = colors.first().unwrap();
                if colored_cells.contains_key(&color) {
                    colored_cells.get_mut(&color).unwrap().insert(*cell);
                } else {
                    colored_cells.insert(color, CellSet::single(*cell));
                }
            }
        }
        for (_, cells) in colored_cells.iter() {
            if cells.size() > 1 {
                let mut digit = None;
                for cell in cells.into_iter() {
                    if digit.is_none() {
                        digit = Some(*option.get(&cell).unwrap());
                    } else {
                        if digit.unwrap() != *option.get(&cell).unwrap() {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    fn handle_1cell_arrow(&self, grid: &Grid) -> Result<Vec<SolveEvent>, SolveError> {
        if self.arrow_cells.size() != 1 {
            return Err(SolveError::ConstraintError);
        }
        let arrow_cell = self.arrow_cells.first().unwrap();
        let circle_data = grid.get_cell(self.circle).get_digit_data();
        let arrow_data = grid.get_cell(arrow_cell).get_digit_data();
        let merge = circle_data.merge(&arrow_data).ok_or(SolveError::ConstraintError)?;
        let mut events = SolveEvent::add_digit_data_merge_events(self.circle, &merge, grid)?;
        events.extend(SolveEvent::add_digit_data_merge_events(arrow_cell, &merge, grid)?);
        let unfilled_cells = self.get_unfilled_cells(grid);
        if unfilled_cells.size() == 2 {
            let shared_colors = ColorSet::intersection(grid.get_cell(self.circle).get_color_data().get_actual_colors(), grid.get_cell(arrow_cell).get_color_data().get_actual_colors());
            if shared_colors.size() == 0 {
                events.push(SolveEvent::NewColor(ColorType::ExactDigit, unfilled_cells));
            } else {
                let exact_digit_colors = grid.get_colors_by_type().get(&ColorType::ExactDigit);
                if exact_digit_colors.is_some() {
                    if ColorSet::intersection(&shared_colors, exact_digit_colors.unwrap()).size() == 0 {
                        events.push(SolveEvent::NewColor(ColorType::ExactDigit, unfilled_cells));
                    }
                } else {
                    events.push(SolveEvent::NewColor(ColorType::ExactDigit, unfilled_cells));
                }
            }
        }
        Ok(events)
    }

    pub fn create_events(options: &ArrowOptions, grid: &Grid) -> Result<Vec<SolveEvent>, SolveError> {
        if options.is_empty() {
            return Err(SolveError::ConstraintError);
        }
        let mut events = Vec::new();
        let mut cell_possibilities = BTreeMap::new();
        for coords in options[0].keys() {
            cell_possibilities.insert(*coords, DigitSet::new());
        }
        for option in options {
            for (coord, digit) in option {
                cell_possibilities.get_mut(&coord).unwrap().insert(*digit);
            }
        }
        for (coord, digits) in cell_possibilities {
            if !grid.get_cell(coord).matches_possibilities(&digits) {
                events.push(SolveEvent::RemoveDigitPossibilities(coord, digits.complement()));
            }
        }
        Ok(events)
    }
}

impl CellConstraints for ArrowRule {
    fn get_name(&self) -> VariantName {
        VariantName::Arrow
    }
    fn update_map(&self, constraint_map: &mut BTreeMap<CellCoords, BTreeSet<VariantName>>) {
        let name_set = BTreeSet::from([self.get_name()]);
        if constraint_map.contains_key(&self.circle) {
            constraint_map.get_mut(&self.circle).unwrap().insert(self.get_name());
        } else {
            constraint_map.insert(self.circle, name_set.clone());
        }
        for coord in self.arrow_cells.into_iter() {
            if constraint_map.contains_key(&coord) {
                constraint_map.get_mut(&coord).unwrap().insert(self.get_name());
            } else {
                constraint_map.insert(coord, name_set.clone());
            }
        }
    }

    fn constrains_cell(&self, coords: CellCoords) -> bool {
        coords == self.circle || self.arrow_cells.contains(coords)
    }

    fn check_constraint(&self, solver: &Solver, grid: &Grid) -> Result<Vec<SolveEvent>, SolveError> {
        if self.arrow_cells.size() > 1 {
            let valid_options = self.get_valid_options(solver, grid);
            ArrowRule::create_events(&valid_options, grid)
        } else {
            self.handle_1cell_arrow(grid)
        }
    }

    fn validate(&self, grid: &Grid) -> bool {
        let mut total = 0;
        for coord in self.arrow_cells.into_iter() {
            if grid.get_cell(coord).has_digit() {
                total += grid.get_cell(coord).get_digit().unwrap().number();
            } else {
                return false;
            }
        }
        if !grid.get_cell(self.circle).has_digit() {
            false
        } else {
            total == grid.get_cell(self.circle).get_digit().unwrap().number()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BinaryHeap};
    use sudoku::bit_set::BitSet;
    use sudoku::cell::DigitData;
    use sudoku::cell_set::{CellCoords, CellSet};
    use sudoku::color::ColorType;
    use sudoku::digit::Digit;
    use sudoku::digit_set::DigitSet;
    use sudoku::grid::Grid;
    use crate::solve_event::SolveEvent;
    use crate::solver::Solver;
    use crate::variant_rules::arrow_rule::ArrowRule;
    use crate::variant_rules::CellConstraints;
    use crate::variant_rules::variant_builder::VariantBuilder;

    fn solver_from_arrow(arrow: ArrowRule) -> Solver {
        let mut builder = VariantBuilder::new();
        builder.add_arrow_rule(arrow);
        let vm = builder.into();
        let mut solver = Solver::new();
        solver.set_variant_manager(vm);
        solver
    }

    #[test]
    fn test_one_cell_arrow() {
        let circle = CellCoords::new(Digit::Three, Digit::Three);
        let arrow_cells = CellSet::single(CellCoords::new(Digit::Four, Digit::Four));
        let arrow = ArrowRule::new(circle, arrow_cells);
        let solver = solver_from_arrow(arrow);

        let mut grid = Grid::new();

        let possible_options = arrow.get_valid_options(&solver, &grid);
        assert_eq!(possible_options.len(), 9);
        for digit in Digit::iterator() {
            let mut option = BTreeMap::new();
            option.insert(circle, digit);
            option.insert(arrow_cells.first().unwrap(), digit);
            assert!(possible_options.contains(&option));
        }

        grid.get_cell_mut(circle).remove_digit_possibilities(DigitSet::single(Digit::Seven));
        grid.get_cell_mut(arrow_cells.first().unwrap()).remove_digit_possibilities(DigitSet::single(Digit::Three));

        let possible_options = arrow.get_valid_options(&solver, &grid);
        assert_eq!(possible_options.len(), 7);

        let result = arrow.check_constraint(&solver, &grid);
        assert!(result.is_ok());
        let events = result.unwrap();
        assert_eq!(events.len(), 3);
        let mut heap = BinaryHeap::from(events);
        let cells = CellSet::from_indices([20, 30].iter().cloned());
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cells.first().unwrap(), DigitSet::single(Digit::Seven)));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle, DigitSet::single(Digit::Three)));
        assert_eq!(heap.pop().unwrap(), SolveEvent::NewColor(ColorType::ExactDigit, cells));
    }

    #[test]
    fn test_two_cell_arrow() {
        let circle = CellCoords::new(Digit::Seven, Digit::Six);
        let arrow_cell1 = CellCoords::new(Digit::Seven, Digit::Seven);
        let arrow_cell2 = CellCoords::new(Digit::Seven, Digit::Eight);
        let mut arrow_cells = CellSet::new();
        arrow_cells.insert(arrow_cell1);
        arrow_cells.insert(arrow_cell2);
        let arrow = ArrowRule::new(circle, arrow_cells);
        let solver = solver_from_arrow(arrow);

        let mut grid = Grid::new();

        let possible_options = arrow.get_valid_options(&solver, &grid);
        // 2*(4 ways to get 9) + 2*(3 ways to get 8) + 2*(3 ways to get 7) + 2*(2 ways to get 6)
        // + 2*(2 ways to get 5) + 2*(1 way to get 4) + 2*(1 way to get 3) = 32
        assert_eq!(possible_options.len(), 32);

        let result = arrow.check_constraint(&solver, &grid);
        assert!(result.is_ok());
        let events = result.unwrap();
        assert_eq!(events.len(), 3);
        let mut heap = BinaryHeap::from(events);
        let ds12 = DigitSet::from_data(6);
        let ds9 = DigitSet::single(Digit::Nine);
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell2, ds9));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell1, ds9));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle, ds12));

        grid.get_cell_mut(circle).set_digit(Digit::Six);
        let possible_options = arrow.get_valid_options(&solver, &grid);
        assert_eq!(possible_options.len(), 4);

        let result = arrow.check_constraint(&solver, &grid);
        assert!(result.is_ok());
        let events = result.unwrap();
        assert_eq!(events.len(), 2);
        let mut heap = BinaryHeap::from(events);
        let ds36789 = DigitSet::from_data(968);
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell2, ds36789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell1, ds36789));
    }

    #[test]
    fn test_three_cell_arrow() {
        let circle = CellCoords::new(Digit::Five, Digit::Eight);
        let arrow_cell1 = CellCoords::new(Digit::Six, Digit::Eight);
        let arrow_cell2 = CellCoords::new(Digit::Seven, Digit::Eight);
        let arrow_cell3 = CellCoords::new(Digit::Eight, Digit::Eight);
        let mut arrow_cells = CellSet::new();
        arrow_cells.insert(arrow_cell1);
        arrow_cells.insert(arrow_cell2);
        arrow_cells.insert(arrow_cell3);
        let arrow = ArrowRule::new(circle, arrow_cells);
        let solver = solver_from_arrow(arrow);

        let mut grid = Grid::new();

        let possible_options = arrow.get_valid_options(&solver, &grid);
        // 3!*(1 way to make 6) + 3!*(1 way to make 7) + 3!*(2 ways to make 8) + 3!*(3 ways to make 9) = 42
        assert_eq!(possible_options.len(), 42);

        let result = arrow.check_constraint(&solver, &grid);
        assert!(result.is_ok());
        let events = result.unwrap();
        assert_eq!(events.len(), 4);
        let mut heap = BinaryHeap::from(events);
        let ds12345 = DigitSet::from_data(62);
        let ds789 = DigitSet::from_data(896);
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell3, ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell2, ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell1, ds789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle, ds12345));

        grid.get_cell_mut(arrow_cell2).set_digit(Digit::Five);
        let possible_options = arrow.get_valid_options(&solver, &grid);
        assert_eq!(possible_options.len(), 4);

        let result = arrow.check_constraint(&solver, &grid);
        assert!(result.is_ok());
        let events = result.unwrap();
        assert_eq!(events.len(), 3);
        let mut heap = BinaryHeap::from(events);
        let ds456789 = DigitSet::from_data(1008);
        let ds1234567 = DigitSet::from_data(254);
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell3, ds456789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell1, ds456789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle, ds1234567));
    }

    #[test]
    fn test_colored_arrow() {
        let circle = CellCoords::new(Digit::Two, Digit::Five);
        let arrow_cell1 = CellCoords::new(Digit::Three, Digit::Six);
        let arrow_cell2 = CellCoords::new(Digit::Four, Digit::Seven);
        let arrow_cell3 = CellCoords::new(Digit::Five, Digit::Eight);
        let mut arrow_cells = CellSet::new();
        arrow_cells.insert(arrow_cell1);
        arrow_cells.insert(arrow_cell2);
        arrow_cells.insert(arrow_cell3);
        let arrow = ArrowRule::new(circle, arrow_cells);
        let solver = solver_from_arrow(arrow);

        let mut grid = Grid::new();
        let color = grid.add_new_color(ColorType::ExactDigit, DigitData::Undetermined(DigitSet::full()));
        grid.get_cell_mut(arrow_cell1).get_color_data_mut().add_actual_color(color);
        grid.get_cell_mut(arrow_cell3).get_color_data_mut().add_actual_color(color);
        assert!(grid.has_exact_digit_color());

        let possible_options = arrow.get_valid_options(&solver, &grid);
        // 6 (double 1) + 4 (double 2) + 2 (double 3) + 1 (double 4) = 13
        assert_eq!(possible_options.len(), 13);

        let result = arrow.check_constraint(&solver, &grid);
        assert!(result.is_ok());
        let events = result.unwrap();
        assert_eq!(events.len(), 4);
        let mut heap = BinaryHeap::from(events);
        let ds56789 = DigitSet::from_data(992);
        let ds89 = DigitSet::from_data(768);
        let ds123 = DigitSet::from_data(14);
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell3, ds56789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell2, ds89));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(arrow_cell1, ds56789));
        assert_eq!(heap.pop().unwrap(), SolveEvent::RemoveDigitPossibilities(circle, ds123));
    }
}
