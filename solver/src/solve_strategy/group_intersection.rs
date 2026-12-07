use std::collections::BinaryHeap;
use sudoku::bit_set::BitSet;
use sudoku::cell_set::CellSet;
use sudoku::color::{ColorSet, ColorType};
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
        let has_color = grid.has_exact_digit_color();
        let mut heap = BinaryHeap::new();
        for i in 0..(groups.len()-1) {
            for j in (i+1)..groups.len() {
                let intersection = CellSet::intersection(&groups[i], &groups[j]);
                if intersection.size() > 1 {
                    let events = self.check_group_intersection(grid, &groups[i], &groups[j], &intersection)?;
                    if events.len() > 0 {
                        heap.extend(events);
                    }
                    if has_color {
                        let events = self.check_group_intersection_color(grid, &groups[i], &groups[j], &intersection)?;
                        if events.len() > 0 {
                            heap.extend(events);
                        }
                    }
                }
            }
        }
        Ok(heap)
    }
}

impl GroupIntersectionStrategy {

    fn get_possible_digits(&self, cells: &CellSet, grid: &Grid) -> DigitSet {
        let mut possible_digits = DigitSet::new();
        for cell in cells.into_iter() {
            if !grid.get_cell(cell).has_digit() {
                let digits = grid.get_cell(cell).get_possible_digits().unwrap();
                possible_digits.insert_all(digits);
            }
        }
        possible_digits
    }

    fn remove_illegal_digit_events(&self, grid: &Grid, illegal_digits: &DigitSet, cells: &CellSet) -> Vec<SolveEvent> {
        let mut events = Vec::new();
        if illegal_digits.size() > 0 {
            for cell in cells.into_iter() {
                if !grid.get_cell(cell).has_digit() {
                    let digits = grid.get_cell(cell).get_possible_digits().unwrap();
                    if DigitSet::intersection(digits, illegal_digits).size() > 0 {
                        events.push(SolveEvent::RemoveDigitPossibilities(cell, *illegal_digits));
                    }
                }
            }
        }
        events
    }

    fn check_group_intersection(&self, grid: &Grid, group1: &CellSet, group2: &CellSet, intersection: &CellSet) -> Result<Vec<SolveEvent>, SolveError> {
        if group1.size() != GROUP_SIZE {
            return Err(SolveError::InvalidGroupSize(group1.clone()));
        }
        if group2.size() != GROUP_SIZE {
            return Err(SolveError::InvalidGroupSize(group2.clone()));
        }

        // find the digits that are possible to put in the intersected cells
        let check_digits = self.get_possible_digits(intersection, grid);

        // get the cells only in each group
        let (remainder1, remainder2) = CellSet::unique_split(group1, group2);

        // find the digits that are possible to put in the remaining cells of each group
        let remainder1_digits = self.get_possible_digits(&remainder1, grid);
        let remainder2_digits = self.get_possible_digits(&remainder2, grid);

        // if there are any digits that can go in the intersection but not in one of the remainders,
        // then those digit(s) must be in the intersection. Therefore, they cannot go in the other
        // remainder either. So, we can create events to pull them out.
        let mut events = Vec::new();

        let mut not_in_remainder1 = check_digits.clone();
        not_in_remainder1.remove_all(&remainder1_digits);
        events.extend(self.remove_illegal_digit_events(grid, &not_in_remainder1, &remainder2));

        let mut not_in_remainder2 = check_digits.clone();
        not_in_remainder2.remove_all(&remainder2_digits);
        events.extend(self.remove_illegal_digit_events(grid, &not_in_remainder2, &remainder1));

        Ok(events)
    }

    fn get_possible_colors(&self, cells: &CellSet, grid: &Grid) -> ColorSet {
        let exact_digit_colors = grid.get_colors_by_type().get(&ColorType::ExactDigit).unwrap();
        let mut all_possible_colors = ColorSet::new();
        for cell in cells.into_iter() {
            let cell_possible_colors = ColorSet::intersection(exact_digit_colors, grid.get_cell(cell).get_color_data().get_possible_colors());
            if cell_possible_colors.size() > 0 {
                all_possible_colors.insert_all(&cell_possible_colors);
            }
        }
        all_possible_colors
    }

    fn remove_illegal_color_events(&self, grid: &Grid, illegal_colors: &ColorSet, cells: &CellSet) -> Vec<SolveEvent> {
        let mut events = Vec::new();
        if illegal_colors.size() > 0 {
            for cell in cells.into_iter() {
                let colors = grid.get_cell(cell).get_color_data().get_possible_colors();
                if ColorSet::intersection(colors, illegal_colors).size() > 0 {
                    events.push(SolveEvent::RemoveColorPossibilities(cell, *illegal_colors));
                }
            }
        }
        events
    }

    fn check_group_intersection_color(&self, grid: &Grid, group1: &CellSet, group2: &CellSet, intersection: &CellSet) -> Result<Vec<SolveEvent>, SolveError> {
        if group1.size() != GROUP_SIZE {
            return Err(SolveError::InvalidGroupSize(group1.clone()));
        }
        if group2.size() != GROUP_SIZE {
            return Err(SolveError::InvalidGroupSize(group2.clone()));
        }

        // find the colors that are possible to put in the intersection
        let check_colors = self.get_possible_colors(intersection, grid);

        // get the cells only in each group
        let (remainder1, remainder2) = CellSet::unique_split(group1, group2);

        // find the colors that are possible to put in the remaining cells of each group
        let remainder1_colors = self.get_possible_colors(&remainder1, grid);
        let remainder2_colors = self.get_possible_colors(&remainder2, grid);

        // if there are any ExactDigit type colors that can go in the intersection but not in one of
        // the remainders, then those color(s) must be in the intersection.
        let mut events = Vec::new();

        let mut not_in_remainder1 = check_colors.clone();
        not_in_remainder1.remove_all(&remainder1_colors);
        events.extend(self.remove_illegal_color_events(grid, &not_in_remainder1, &remainder2));

        let mut not_in_remainder2 = check_colors.clone();
        not_in_remainder2.remove_all(&remainder2_colors);
        events.extend(self.remove_illegal_color_events(grid, &not_in_remainder2, &remainder1));

        Ok(events)
    }
}
