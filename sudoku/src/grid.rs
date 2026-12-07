use std::collections::BTreeMap;
use std::fmt::Display;
use crate::bit_set::{BitSet, IterHelp};
use crate::cell::{Cell, DigitData};
use crate::cell_set::{CellCoords, CellSet, GRID_SIZE};
use crate::color::{Color, ColorSet, ColorType};
use crate::digit::Digit;
use crate::digit_set::DigitSet;


#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Grid {
    cells: [Cell; GRID_SIZE as usize],
    used_colors: ColorSet,
    color_digits: BTreeMap<Color, DigitData>,
    type_by_color: BTreeMap<Color, ColorType>,
    colors_by_type: BTreeMap<ColorType, ColorSet>,
}

impl Grid {
    pub fn new() -> Self {
        Self {
            cells: std::array::from_fn(|_| Cell::new()),
            used_colors: ColorSet::new(),
            color_digits: BTreeMap::new(),
            type_by_color: BTreeMap::new(),
            colors_by_type: BTreeMap::new(),
        }
    }

    fn get_index(coords: CellCoords) -> usize {
        coords.get_index() as usize
    }

    pub fn get_cell(&self, coords: CellCoords) -> &Cell {
        &self.cells[Self::get_index(coords)]
    }

    fn get_cell_by_index(&self, index: usize) -> Option<&Cell> {
        self.cells.get(index)
    }

    pub fn get_cell_mut(&mut self, coords: CellCoords) -> &mut Cell {
        &mut self.cells[Self::get_index(coords)]
    }

    pub fn get_next_color(&self) -> Color {
        if self.used_colors.size() == 0 {
            Color::first()
        } else {
            self.used_colors.last().unwrap().next()
        }
    }

    pub fn find_all_n_sets(&self, n: u8) -> BTreeMap<DigitSet, CellSet> {
        let mut all_sets: BTreeMap<DigitSet, CellSet> = BTreeMap::new();
        for i in 0..GRID_SIZE {
            let coord = CellCoords::from_u8(i).unwrap();
            let cell = self.get_cell(coord);
            if !cell.has_digit() && cell.get_num_possible_digits() == n {
                let digits = cell.get_possible_digits().unwrap();
                if all_sets.contains_key(&digits) {
                    all_sets.get_mut(&digits).unwrap().insert(coord);
                } else {
                    all_sets.insert(*digits, CellSet::single(coord));
                }
            }
        }
        all_sets
    }

    pub fn add_new_color(&mut self, color_type: ColorType, digit_data: DigitData) -> Color {
        let color = self.get_next_color();
        self.used_colors.insert(color);
        self.type_by_color.insert(color, color_type);
        if self.colors_by_type.contains_key(&color_type) {
            self.colors_by_type.get_mut(&color_type).unwrap().insert(color);
        } else {
            self.colors_by_type.insert(color_type, ColorSet::single(color));
        }
        self.color_digits.insert(color, digit_data);
        for cell in self.cells.iter_mut() {
            if cell.get_digit_data().merge(&digit_data).is_some() {
                cell.get_color_data_mut().add_possible_color(color);
            }
        }
        color
    }

    pub fn remove_color(&mut self, color: Color) -> Option<(DigitData, ColorType, CellSet)> {
        if self.used_colors.contains(color) {
            self.used_colors.remove(color);
            let digit_data = self.color_digits.remove(&color).unwrap();
            let color_type = self.type_by_color.remove(&color).unwrap();
            if self.colors_by_type.get(&color_type).unwrap().size() == 1 {
                self.colors_by_type.remove(&color_type);
            } else {
                self.colors_by_type.get_mut(&color_type).unwrap().remove(color);
            }
            let mut cells = CellSet::new();
            for i in 0..GRID_SIZE {
                let coords = CellCoords::from_u8(i).unwrap();
                if self.get_cell_mut(coords).get_color_data_mut().delete_color(color) {
                    cells.insert(coords)
                }
            }
            Some((digit_data, color_type, cells))
        } else {
            None
        }
    }

    pub fn has_exact_digit_color(&self) -> bool {
        self.colors_by_type.get(&ColorType::ExactDigit).is_some_and(|cs| cs.size() > 0)
    }

    pub fn is_exact_digit_color(&self, color: &Color) -> bool {
        self.type_by_color.get(color).is_some_and(|t| *t == ColorType::ExactDigit)
    }

    pub fn get_used_colors(&self) -> &ColorSet {
        &self.used_colors
    }

    pub fn get_color_digits(&self) -> &BTreeMap<Color, DigitData> {
        &self.color_digits
    }

    pub fn update_color_digits(&mut self, color: Color, digit_data: DigitData) {
        self.color_digits.insert(color, digit_data);
    }

    pub fn get_colors_by_type(&self) -> &BTreeMap<ColorType, ColorSet> {
        &self.colors_by_type
    }

    pub fn get_color_type(&self, color: Color) -> Option<ColorType> {
        self.type_by_color.get(&color).cloned()
    }

    pub fn has_same_exact_digit_color(&self, cell1: &CellCoords, cell2: &CellCoords) -> bool {
        if !self.has_exact_digit_color() {
            return false;
        }
        let exact_digit_colors = self.get_colors_by_type().get(&ColorType::ExactDigit).unwrap();
        let shared_colors = ColorSet::intersection(self.get_cell(*cell1).get_color_data().get_actual_colors(), self.get_cell(*cell2).get_color_data().get_actual_colors());
        ColorSet::intersection(exact_digit_colors, &shared_colors).size() > 0
    }

    pub fn to_str(&self) -> String {
        let mut string = String::new();
        for i in  0..(GRID_SIZE as usize) {
            if i % 9 == 0 && i > 0 {
                string.push(';');
            }
            if self.cells[i].has_digit() {
                string.push(self.cells[i].get_digit().unwrap().char())
            } else {
                string.push('0');
            }
        }
        string
    }

    pub fn is_fully_marked(&self) -> bool {
        for i in 0..(GRID_SIZE as usize) {
            if self.cells[i].get_digit().is_none() {
                return false;
            }
        }
        true
    }

    pub fn is_valid(&self) -> bool {
        for digit in Digit::iterator() {
            if self.has_duplicates(CellSet::new_row(digit)) {
                return false;
            }
            if self.has_duplicates(CellSet::new_column(digit)) {
                return false;
            }
            if self.has_duplicates(CellSet::new_box(digit)) {
                return false;
            }
        }
        true
    }

    fn has_duplicates(&self, cells: CellSet) -> bool {
        let mut digits = DigitSet::new();
        for coords in cells.into_iter() {
            let digit = self.get_cell(coords).get_digit();
            if digit.is_some() {
                if digits.contains(digit.unwrap()) {
                    return true;
                } else {
                    digits.insert(digit.unwrap());
                }
            }
        }
        false
    }

    pub fn is_complete(&self) -> bool {
        self.is_fully_marked() && self.is_valid()
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for row in 0..=8 {
            for column in 0..=8 {
                let index = 9*row + column;
                let cell = self.get_cell_by_index(index).unwrap();
                if cell.get_digit().is_some() {
                    write!(f, "{}", cell.get_digit().unwrap().number())?;
                } else {
                    write!(f, " ")?;
                }
                if column == 2 || column == 5 {
                    write!(f, "|")?;
                }
            }
            write!(f, "\n")?;
            if row == 2 || row == 5 {
                write!(f, "---+---+---\n")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::cell_set::{CellCoords, CellSet};
    use crate::digit::Digit;
    use crate::grid::Grid;

    static SHOW: bool = false;

    #[test]
    fn test_get_index() {
        assert_eq!(Grid::get_index(CellCoords(Digit::One, Digit::One)), 0);
        assert_eq!(Grid::get_index(CellCoords(Digit::Nine, Digit::Nine)), 80);
        assert_eq!(Grid::get_index(CellCoords(Digit::Three, Digit::Seven)), 24);
    }

    #[test]
    fn test_display() {
        let grid = Grid::new();
        if SHOW {
            println!("{}", grid);
        }
        assert!(grid.is_valid());
        assert!(!grid.is_fully_marked());
        assert!(!grid.is_complete());
    }

    #[test]
    fn test_invalid() {
        let mut grid1 = Grid::new();
        grid1.get_cell_mut(CellCoords(Digit::Three, Digit::Two)).set_digit(Digit::One);
        grid1.get_cell_mut(CellCoords(Digit::Three, Digit::Seven)).set_digit(Digit::One);
        if SHOW {
            println!("{}", grid1);
        }
        assert!(grid1.has_duplicates(CellSet::new_row(Digit::Three)));
        assert!(!grid1.is_valid());

        let mut grid2 = Grid::new();
        grid2.get_cell_mut(CellCoords(Digit::Six, Digit::Five)).set_digit(Digit::Four);
        grid2.get_cell_mut(CellCoords(Digit::Nine, Digit::Five)).set_digit(Digit::Four);
        if SHOW {
            println!("{}", grid2);
        }
        assert!(grid2.has_duplicates(CellSet::new_column(Digit::Five)));
        assert!(!grid2.is_valid());

        let mut grid3 = Grid::new();
        grid3.get_cell_mut(CellCoords(Digit::Seven, Digit::Seven)).set_digit(Digit::Nine);
        grid3.get_cell_mut(CellCoords(Digit::Nine, Digit::Eight)).set_digit(Digit::Nine);
        if SHOW {
            println!("{}", grid3);
        }
        assert!(grid3.has_duplicates(CellSet::new_box(Digit::Nine)));
        assert!(!grid3.is_valid());
    }

    #[test]
    fn test_complete() {
        let mut grid = Grid::new();
        grid.get_cell_mut(CellCoords(Digit::One, Digit::One)).set_digit(Digit::Five);
        grid.get_cell_mut(CellCoords(Digit::One, Digit::Two)).set_digit(Digit::One);
        grid.get_cell_mut(CellCoords(Digit::One, Digit::Three)).set_digit(Digit::Six);
        grid.get_cell_mut(CellCoords(Digit::One, Digit::Four)).set_digit(Digit::Three);
        grid.get_cell_mut(CellCoords(Digit::One, Digit::Five)).set_digit(Digit::Eight);
        grid.get_cell_mut(CellCoords(Digit::One, Digit::Six)).set_digit(Digit::Four);
        grid.get_cell_mut(CellCoords(Digit::One, Digit::Seven)).set_digit(Digit::Two);
        grid.get_cell_mut(CellCoords(Digit::One, Digit::Eight)).set_digit(Digit::Seven);
        grid.get_cell_mut(CellCoords(Digit::One, Digit::Nine)).set_digit(Digit::Nine);

        grid.get_cell_mut(CellCoords(Digit::Two, Digit::One)).set_digit(Digit::Four);
        grid.get_cell_mut(CellCoords(Digit::Two, Digit::Two)).set_digit(Digit::Two);
        grid.get_cell_mut(CellCoords(Digit::Two, Digit::Three)).set_digit(Digit::Eight);
        grid.get_cell_mut(CellCoords(Digit::Two, Digit::Four)).set_digit(Digit::Five);
        grid.get_cell_mut(CellCoords(Digit::Two, Digit::Five)).set_digit(Digit::Nine);
        grid.get_cell_mut(CellCoords(Digit::Two, Digit::Six)).set_digit(Digit::Seven);
        grid.get_cell_mut(CellCoords(Digit::Two, Digit::Seven)).set_digit(Digit::One);
        grid.get_cell_mut(CellCoords(Digit::Two, Digit::Eight)).set_digit(Digit::Six);
        grid.get_cell_mut(CellCoords(Digit::Two, Digit::Nine)).set_digit(Digit::Three);

        grid.get_cell_mut(CellCoords(Digit::Three, Digit::One)).set_digit(Digit::Nine);
        grid.get_cell_mut(CellCoords(Digit::Three, Digit::Two)).set_digit(Digit::Seven);
        grid.get_cell_mut(CellCoords(Digit::Three, Digit::Three)).set_digit(Digit::Three);
        grid.get_cell_mut(CellCoords(Digit::Three, Digit::Four)).set_digit(Digit::One);
        grid.get_cell_mut(CellCoords(Digit::Three, Digit::Five)).set_digit(Digit::Six);
        grid.get_cell_mut(CellCoords(Digit::Three, Digit::Six)).set_digit(Digit::Two);
        grid.get_cell_mut(CellCoords(Digit::Three, Digit::Seven)).set_digit(Digit::Five);
        grid.get_cell_mut(CellCoords(Digit::Three, Digit::Eight)).set_digit(Digit::Four);
        grid.get_cell_mut(CellCoords(Digit::Three, Digit::Nine)).set_digit(Digit::Eight);

        grid.get_cell_mut(CellCoords(Digit::Four, Digit::One)).set_digit(Digit::One);
        grid.get_cell_mut(CellCoords(Digit::Four, Digit::Two)).set_digit(Digit::Nine);
        grid.get_cell_mut(CellCoords(Digit::Four, Digit::Three)).set_digit(Digit::Five);
        grid.get_cell_mut(CellCoords(Digit::Four, Digit::Four)).set_digit(Digit::Seven);
        grid.get_cell_mut(CellCoords(Digit::Four, Digit::Five)).set_digit(Digit::Two);
        grid.get_cell_mut(CellCoords(Digit::Four, Digit::Six)).set_digit(Digit::Six);
        grid.get_cell_mut(CellCoords(Digit::Four, Digit::Seven)).set_digit(Digit::Three);
        grid.get_cell_mut(CellCoords(Digit::Four, Digit::Eight)).set_digit(Digit::Eight);
        grid.get_cell_mut(CellCoords(Digit::Four, Digit::Nine)).set_digit(Digit::Four);

        grid.get_cell_mut(CellCoords(Digit::Five, Digit::One)).set_digit(Digit::Six);
        grid.get_cell_mut(CellCoords(Digit::Five, Digit::Two)).set_digit(Digit::Three);
        grid.get_cell_mut(CellCoords(Digit::Five, Digit::Three)).set_digit(Digit::Seven);
        grid.get_cell_mut(CellCoords(Digit::Five, Digit::Four)).set_digit(Digit::Eight);
        grid.get_cell_mut(CellCoords(Digit::Five, Digit::Five)).set_digit(Digit::Four);
        grid.get_cell_mut(CellCoords(Digit::Five, Digit::Six)).set_digit(Digit::One);
        grid.get_cell_mut(CellCoords(Digit::Five, Digit::Seven)).set_digit(Digit::Nine);
        grid.get_cell_mut(CellCoords(Digit::Five, Digit::Eight)).set_digit(Digit::Five);
        grid.get_cell_mut(CellCoords(Digit::Five, Digit::Nine)).set_digit(Digit::Two);

        grid.get_cell_mut(CellCoords(Digit::Six, Digit::One)).set_digit(Digit::Two);
        grid.get_cell_mut(CellCoords(Digit::Six, Digit::Two)).set_digit(Digit::Eight);
        grid.get_cell_mut(CellCoords(Digit::Six, Digit::Three)).set_digit(Digit::Four);
        grid.get_cell_mut(CellCoords(Digit::Six, Digit::Four)).set_digit(Digit::Nine);
        grid.get_cell_mut(CellCoords(Digit::Six, Digit::Five)).set_digit(Digit::Five);
        grid.get_cell_mut(CellCoords(Digit::Six, Digit::Six)).set_digit(Digit::Three);
        grid.get_cell_mut(CellCoords(Digit::Six, Digit::Seven)).set_digit(Digit::Seven);
        grid.get_cell_mut(CellCoords(Digit::Six, Digit::Eight)).set_digit(Digit::One);
        grid.get_cell_mut(CellCoords(Digit::Six, Digit::Nine)).set_digit(Digit::Six);

        grid.get_cell_mut(CellCoords(Digit::Seven, Digit::One)).set_digit(Digit::Eight);
        grid.get_cell_mut(CellCoords(Digit::Seven, Digit::Two)).set_digit(Digit::Five);
        grid.get_cell_mut(CellCoords(Digit::Seven, Digit::Three)).set_digit(Digit::Two);
        grid.get_cell_mut(CellCoords(Digit::Seven, Digit::Four)).set_digit(Digit::Four);
        grid.get_cell_mut(CellCoords(Digit::Seven, Digit::Five)).set_digit(Digit::Seven);
        grid.get_cell_mut(CellCoords(Digit::Seven, Digit::Six)).set_digit(Digit::Nine);
        grid.get_cell_mut(CellCoords(Digit::Seven, Digit::Seven)).set_digit(Digit::Six);
        grid.get_cell_mut(CellCoords(Digit::Seven, Digit::Eight)).set_digit(Digit::Three);
        grid.get_cell_mut(CellCoords(Digit::Seven, Digit::Nine)).set_digit(Digit::One);

        grid.get_cell_mut(CellCoords(Digit::Eight, Digit::One)).set_digit(Digit::Seven);
        grid.get_cell_mut(CellCoords(Digit::Eight, Digit::Two)).set_digit(Digit::Six);
        grid.get_cell_mut(CellCoords(Digit::Eight, Digit::Three)).set_digit(Digit::One);
        grid.get_cell_mut(CellCoords(Digit::Eight, Digit::Four)).set_digit(Digit::Two);
        grid.get_cell_mut(CellCoords(Digit::Eight, Digit::Five)).set_digit(Digit::Three);
        grid.get_cell_mut(CellCoords(Digit::Eight, Digit::Six)).set_digit(Digit::Eight);
        grid.get_cell_mut(CellCoords(Digit::Eight, Digit::Seven)).set_digit(Digit::Four);
        grid.get_cell_mut(CellCoords(Digit::Eight, Digit::Eight)).set_digit(Digit::Nine);
        grid.get_cell_mut(CellCoords(Digit::Eight, Digit::Nine)).set_digit(Digit::Five);

        grid.get_cell_mut(CellCoords(Digit::Nine, Digit::One)).set_digit(Digit::Three);
        grid.get_cell_mut(CellCoords(Digit::Nine, Digit::Two)).set_digit(Digit::Four);
        grid.get_cell_mut(CellCoords(Digit::Nine, Digit::Three)).set_digit(Digit::Nine);
        grid.get_cell_mut(CellCoords(Digit::Nine, Digit::Four)).set_digit(Digit::Six);
        grid.get_cell_mut(CellCoords(Digit::Nine, Digit::Five)).set_digit(Digit::One);
        grid.get_cell_mut(CellCoords(Digit::Nine, Digit::Six)).set_digit(Digit::Five);
        grid.get_cell_mut(CellCoords(Digit::Nine, Digit::Seven)).set_digit(Digit::Eight);
        grid.get_cell_mut(CellCoords(Digit::Nine, Digit::Eight)).set_digit(Digit::Two);
        grid.get_cell_mut(CellCoords(Digit::Nine, Digit::Nine)).set_digit(Digit::Seven);

        if SHOW {
            println!("{}", grid);
        }
        assert!(grid.is_complete());
        assert_eq!(grid.to_str(), "516384279;428597163;973162548;195726384;637841952;284953716;852479631;761238495;349615827");

        let mut bad_grid = grid.clone();
        bad_grid.get_cell_mut(CellCoords(Digit::Nine, Digit::Nine)).set_digit(Digit::One);
        assert!(bad_grid.is_fully_marked());
        assert!(!bad_grid.is_valid());
    }
}
