use std::cmp::Ordering;
use crate::bit_set::{BitSet, BitSetIter, IterHelp};
use crate::cell_set::GRID_SIZE;


const FULL_COLOR_DATA: u128 = (1<<GRID_SIZE)-1;

// While technically you can make more, the accompanying ColorSet only allows 81 different colors,
// corresponding to Color(0) through Color(80).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Color(pub u8);

impl IterHelp for Color {
    fn next(&self) -> Self {
        if self.0 == GRID_SIZE-1 {
            Color(0)
        } else {
            Color(self.0+1)
        }
    }

    fn first() -> Self {
        Color(0)
    }

    fn last() -> Self {
        Color(GRID_SIZE-1)
    }
}


#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum ColorType {
    ExactDigit,
}


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct ColorSet {
    data: u128,
    len: u8,
}

impl ColorSet {
    pub fn single(color: Color) -> Self {
        let mut colors = Self::new();
        colors.insert(color);
        colors
    }
}

impl BitSet<Color, u128> for ColorSet {
    fn new() -> Self {
        Self {
            data: 0,
            len: 0,
        }
    }

    fn from_data(data: u128) -> Self {
        let new_data = data & FULL_COLOR_DATA;
        Self {
            data: new_data,
            len: new_data.count_ones() as u8,
        }
    }

    fn get_data(&self) -> u128 {
        self.data
    }

    fn size(&self) -> u8 {
        self.len
    }

    fn contains(&self, color: Color) -> bool {
        let index = color.0;
        ((self.data >> index) & 1) == 1
    }

    fn insert(&mut self, color: Color) {
        if !self.contains(color) {
            let index = color.0;
            self.data |= 1 << index;
            self.len += 1;
        }
    }

    fn insert_all(&mut self, colors: &ColorSet) {
        self.data |= colors.get_data();
        self.len = self.data.count_ones() as u8;
    }

    fn remove(&mut self, color: Color) {
        if self.contains(color) {
            let index = color.0;
            self.data &= !(1 << index);
            self.len -= 1;
        }
    }

    fn remove_all(&mut self, colors: &ColorSet) {
        self.data = self.data & (self.data ^ colors.get_data());
        self.len = self.data.count_ones() as u8;
    }

    fn complement(&self) -> Self {
        let new_data = FULL_COLOR_DATA ^ self.data;
        Self {
            data: new_data,
            len: GRID_SIZE - self.len
        }
    }

    fn first(&self) -> Option<Color> {
        if self.size() == 0 {
            None
        } else {
            Some(Color(self.data.trailing_zeros() as u8))
        }
    }

    fn last(&self) -> Option<Color> {
        if self.size() == 0 {
            None
        } else {
            Some(Color(self.data.ilog2() as u8))
        }
    }

    fn nonempty_intersection(&self, other: &Self) -> bool {
        self.data & other.get_data() != 0
    }
}

impl PartialOrd for ColorSet {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.standard_cmp(other))
    }
}

impl Ord for ColorSet {
    fn cmp(&self, other: &Self) -> Ordering {
        self.standard_cmp(other)
    }
}

impl IntoIterator for ColorSet {
    type Item = Color;
    type IntoIter = BitSetIter<Color, u128, ColorSet>;
    fn into_iter(self) -> Self::IntoIter {
        BitSetIter::new(self)
    }
}
