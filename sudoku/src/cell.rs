use crate::bit_set::BitSet;
use crate::color::{Color, ColorSet};
use crate::digit::Digit;
use crate::digit_set::DigitSet;


#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum DigitData {
    Undetermined(DigitSet),
    HasDigit(Digit),
}

impl DigitData {
    pub fn has_digit(&self) -> bool {
        match self {
            DigitData::Undetermined(_) => false,
            DigitData::HasDigit(_) => true,
        }
    }

    pub fn get_digit(&self) -> Option<Digit> {
        match self {
            DigitData::Undetermined(_) => None,
            DigitData::HasDigit(digit) => Some(*digit),
        }
    }

    pub fn get_possible_digits(&self) -> Option<&DigitSet> {
        match &self {
            DigitData::Undetermined(digits) => Some(digits),
            DigitData::HasDigit(_) => None,
        }
    }

    pub fn get_num_possible_digits(&self) -> u8 {
        match self {
            DigitData::Undetermined(digits) => digits.size(),
            DigitData::HasDigit(_) => 1,
        }
    }

    pub fn merge(&self, other: &DigitData) -> Option<DigitData> {
        match (self, other) {
            (DigitData::Undetermined(a), DigitData::Undetermined(b)) => {
                let intersection = DigitSet::intersection(a, b);
                match intersection.size() {
                    0 => None,
                    1 => Some(DigitData::HasDigit(intersection.first().unwrap())),
                    _ => Some(DigitData::Undetermined(intersection)),
                }
            },
            (DigitData::HasDigit(a), DigitData::HasDigit(b)) => {
                if a == b {
                    Some(DigitData::HasDigit(*a))
                } else {
                    None
                }
            },
            (DigitData::Undetermined(a), DigitData::HasDigit(b)) => {
                if a.contains(*b) {
                    Some(DigitData::HasDigit(*b))
                } else {
                    None
                }
            },
            (DigitData::HasDigit(a), DigitData::Undetermined(b)) => {
                if b.contains(*a) {
                    Some(DigitData::HasDigit(*a))
                } else {
                    None
                }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct ColorData {
    undetermined: ColorSet,
    has_color: ColorSet,
}

impl ColorData {
    pub fn new() -> Self {
        Self {
            undetermined: ColorSet::new(),
            has_color: ColorSet::new(),
        }
    }

    pub fn add_possible_color(&mut self, color: Color) {
        self.undetermined.insert(color);
    }

    pub fn add_actual_color(&mut self, color: Color) {
        self.has_color.insert(color);
        self.undetermined.remove(color);
    }

    pub fn remove_possible_colors(&mut self, colors: &ColorSet) {
        self.undetermined.remove_all(colors);
    }

    pub fn get_possible_colors(&self) -> &ColorSet {
        &self.undetermined
    }

    pub fn get_actual_colors(&self) -> &ColorSet {
        &self.has_color
    }

    pub fn delete_color(&mut self, color: Color) -> bool {
        let had_color = self.has_color.contains(color);
        self.has_color.remove(color);
        self.undetermined.remove(color);
        had_color
    }
}


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Cell {
    digit_data: DigitData,
    color_data: ColorData,
}

impl Cell {
    pub fn new() -> Self {
        Self {
            digit_data: DigitData::Undetermined(DigitSet::full()),
            color_data: ColorData::new(),
        }
    }

    pub fn get_digit_data(&self) -> &DigitData {
        &self.digit_data
    }

    pub fn get_digit_iter(&self) -> impl Iterator<Item = Digit> {
        match self.digit_data {
            DigitData::Undetermined(digits) => digits.into_iter(),
            DigitData::HasDigit(digit) => DigitSet::single(digit).into_iter(),
        }
    }

    pub fn check_digit(&self, check_digit: Digit) -> bool {
        match self.digit_data {
            DigitData::Undetermined(digits) => digits.contains(check_digit),
            DigitData::HasDigit(digit) => digit == check_digit,
        }
    }

    pub fn matches_possibilities(&self, possibilities: &DigitSet) -> bool {
        match self.digit_data {
            DigitData::Undetermined(digits) => &digits == possibilities,
            DigitData::HasDigit(digit) => possibilities.size() == 1 && possibilities.contains(digit),
        }
    }

    pub fn get_digit(&self) -> Option<Digit> {
        self.digit_data.get_digit()
    }

    pub fn set_digit(&mut self, digit: Digit) {
        self.digit_data = DigitData::HasDigit(digit);
    }

    pub fn has_digit(&self) -> bool {
        self.digit_data.has_digit()
    }

    pub fn get_possible_digits(&self) -> Option<&DigitSet> {
        self.digit_data.get_possible_digits()
    }

    pub fn get_num_possible_digits(&self) -> u8 {
        self.digit_data.get_num_possible_digits()
    }

    pub fn remove_possible_digit(&mut self, digit: Digit) {
        match &mut self.digit_data {
            DigitData::Undetermined(digits) => digits.remove(digit),
            DigitData::HasDigit(_) => {},
        }
    }

    pub fn remove_digit_possibilities(&mut self, digits: DigitSet) {
        match &mut self.digit_data {
            DigitData::Undetermined(my_digits) => my_digits.remove_all(&digits),
            DigitData::HasDigit(_) => {},
        }
    }

    pub fn get_color_data(&self) -> &ColorData {
        &self.color_data
    }

    pub fn set_color_data(&mut self, data: ColorData) {
        self.color_data = data;
    }

    pub fn get_color_data_mut(&mut self) -> &mut ColorData {
        &mut self.color_data
    }

    pub fn get_num_colors(&self) -> u8 {
        self.color_data.get_actual_colors().size() + self.color_data.get_possible_colors().size()
    }
}
