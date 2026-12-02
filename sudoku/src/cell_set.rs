use std::cmp::Ordering;
use crate::bit_set::{BitSet, BitSetIter, IterHelp};
use crate::digit::{Digit, Entropy, Mod3};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct CellSet {
    data: u128,
    len: u8,
}

const ROW1_DATA: u128 = (1<<9)-1; //511
const COL1_DATA: u128 = 1 + (1<<9) + (1<<18) + (1<<27) + (1<<36) + (1<<45) + (1<<54) + (1<<63) + (1<<72);
const BOX1_DATA: u128 = 1 + (1<<1) + (1<<2) + (1<<9) + (1<<10) + (1<<11) + (1<<18) + (1<<19) + (1<<20);
const FULL_GRID_DATA: u128 = COL1_DATA * ROW1_DATA;

pub const GRID_SIZE: u8 = 81;

impl CellSet {

    pub fn full() -> Self {
        Self {
            data: FULL_GRID_DATA,
            len: GRID_SIZE,
        }
    }

    pub fn from_indices(indices: impl Iterator<Item = u8>) -> Self {
        let mut cells = Self::new();
        for index in indices {
            CellCoords::from_u8(index).map(|coords| cells.insert(coords));
        }
        cells
    }

    pub fn single(coords: CellCoords) -> Self {
        let mut cells = Self::new();
        cells.insert(coords);
        cells
    }

    pub fn new_row(row: Digit) -> Self {
        let offset = 9*(row.number() as u128 - 1);
        let mut data = ROW1_DATA;
        data = data << offset;
        Self {
            data,
            len: 9,
        }
    }

    pub fn new_column(column: Digit) -> Self {
        let offset = column.number() as u128 - 1;
        let mut data = COL1_DATA;
        data = data << offset;
        Self {
            data,
            len: 9,
        }
    }

    pub fn new_box(box_num: Digit) -> Self {
        let entropy_offset = match box_num.into() {
            Entropy::Low => 0,
            Entropy::Middle => 27,
            Entropy::High => 54,
        };
        let mod_offset = match box_num.into() {
            Mod3::One => 0,
            Mod3::Two => 3,
            Mod3::Zero => 6,
        };
        let mut data = BOX1_DATA;
        data = data << (entropy_offset + mod_offset);
        Self {
            data,
            len: 9,
        }
    }

    pub fn get_default_vision(coords: CellCoords) -> Self {
        let mut cells = CellSet::new_box(coords.get_box_num());
        cells.insert_all(&CellSet::new_row(coords.row()));
        cells.insert_all(&CellSet::new_column(coords.column()));
        cells
    }
}

impl PartialOrd for CellSet {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let size_cmp = self.size().cmp(&other.size());
        if size_cmp == Ordering::Equal {
            Some(self.get_data().cmp(&other.get_data()))
        } else {
            Some(size_cmp)
        }
    }
}

impl Ord for CellSet {
    fn cmp(&self, other: &Self) -> Ordering {
        let size_cmp = self.size().cmp(&other.size());
        if size_cmp == Ordering::Equal {
            self.get_data().cmp(&other.get_data())
        } else {
            size_cmp
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct CellCoords(pub Digit, pub Digit);

impl CellCoords {
    pub fn new(row: Digit, column: Digit) -> Self {
        Self(row, column)
    }

    // takes a value in [0,80]
    pub fn from_u8(value: u8) -> Option<Self> {
        if value >= GRID_SIZE {
            return None;
        }
        let col = Digit::from_u8((value % 9)+1).unwrap();
        let row = Digit::from_u8((value / 9)+1).unwrap();
        Some(Self(row, col))
    }

    pub fn row(&self) -> Digit {
        self.0
    }

    pub fn column(&self) -> Digit {
        self.1
    }

    pub fn get_index(&self) -> u128 {
        9*(self.row().number() as u128 - 1) + (self.column().number() as u128 - 1)
    }

    pub fn get_box_num(&self) -> Digit {
        match (self.row().into(), self.column().into()) {
            (Entropy::Low, Entropy::Low) => Digit::One,
            (Entropy::Low, Entropy::Middle) => Digit::Two,
            (Entropy::Low, Entropy::High) => Digit::Three,
            (Entropy::Middle, Entropy::Low) => Digit::Four,
            (Entropy::Middle, Entropy::Middle) => Digit::Five,
            (Entropy::Middle, Entropy::High) => Digit::Six,
            (Entropy::High, Entropy::Low) => Digit::Seven,
            (Entropy::High, Entropy::Middle) => Digit::Eight,
            (Entropy::High, Entropy::High) => Digit::Nine,
        }
    }
}

impl PartialOrd for CellCoords {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let row_cmp = self.row().cmp(&other.row());
        if row_cmp == Ordering::Equal {
            Some(self.column().cmp(&other.column()))
        } else {
            Some(row_cmp)
        }
    }
}

impl Ord for CellCoords {
    fn cmp(&self, other: &Self) -> Ordering {
        let row_cmp = self.row().cmp(&other.row());
        if row_cmp == Ordering::Equal {
            self.column().cmp(&other.column())
        } else {
            row_cmp
        }
    }
}

impl IterHelp for CellCoords {
    fn next(&self) -> Self {
        if self.column() == Digit::last() {
            CellCoords(self.row().next(), Digit::first())
        } else {
            CellCoords(self.row(), self.column().next())
        }
    }

    fn first() -> Self {
        CellCoords(Digit::One, Digit::One)
    }

    fn last() -> Self {
        CellCoords(Digit::Nine, Digit::Nine)
    }
}

impl BitSet<CellCoords, u128> for CellSet {
    fn new() -> Self {
        Self {
            data: 0,
            len: 0,
        }
    }

    fn from_data(data: u128) -> Self {
        let new_data = data & FULL_GRID_DATA;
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

    fn contains(&self, coords: CellCoords) -> bool {
        let index = coords.get_index();
        ((self.data >> index) & 1) == 1
    }

    fn insert(&mut self, coords: CellCoords) {
        if !self.contains(coords) {
            let index = coords.get_index();
            self.data |= 1 << index;
            self.len += 1;
        }
    }

    fn insert_all(&mut self, cells: &CellSet) {
        self.data |= cells.get_data();
        self.len = self.data.count_ones() as u8;
    }

    fn remove(&mut self, coords: CellCoords) {
        if self.contains(coords) {
            let index = coords.get_index();
            self.data &= !(1 << index);
            self.len -= 1;
        }
    }

    fn remove_all(&mut self, cells: &CellSet) {
        self.data = self.data & (self.data ^ cells.get_data());
        self.len = self.data.count_ones() as u8;
    }

    fn complement(&self) -> Self {
        let new_data = FULL_GRID_DATA ^ self.data;
        Self {
            data: new_data,
            len: GRID_SIZE - self.len,
        }
    }

    fn first(&self) -> Option<CellCoords> {
        if self.size() == 0 {
            None
        } else {
            CellCoords::from_u8(self.data.trailing_zeros() as u8)
        }
    }

    fn last(&self) -> Option<CellCoords> {
        if self.size() == 0 {
            None
        } else {
            CellCoords::from_u8(self.data.ilog2() as u8)
        }
    }
}

impl IntoIterator for CellSet {
    type Item = CellCoords;
    type IntoIter = BitSetIter<CellCoords, u128, CellSet>;
    fn into_iter(self) -> Self::IntoIter {
        BitSetIter::new(self)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use crate::bit_set::BitSet;
    use crate::cell_set::{CellSet, COL1_DATA, ROW1_DATA, BOX1_DATA, CellCoords, FULL_GRID_DATA, GRID_SIZE};
    use crate::digit::Digit;

    #[test]
    fn test_coords_indexing() {
        for i in 0..GRID_SIZE {
            let coords = CellCoords::from_u8(i as u8);
            assert!(coords.is_some());
            assert_eq!(i, coords.unwrap().get_index() as u8);
        }
    }

    #[test]
    fn test_constructors() {
        let full = CellSet::full();
        assert_eq!(full.get_data(), FULL_GRID_DATA);
        assert_eq!(full.size(), GRID_SIZE);
        assert_eq!(full.get_data().count_ones() as u8, GRID_SIZE);
        assert_eq!(FULL_GRID_DATA, (1<<GRID_SIZE)-1);
        assert_eq!(((1<<GRID_SIZE)-1)/511, COL1_DATA);
        let mut coords: BTreeSet<CellCoords> = BTreeSet::new();
        for coord in full.into_iter() {
            coords.insert(coord);
        }
        assert_eq!(coords.len(), GRID_SIZE as usize);

        let cs = CellSet::new();
        assert_eq!(cs.get_data(), 0);
        assert_eq!(cs.size(), 0);

        let row1 = CellSet::new_row(Digit::One);
        assert_eq!(row1.get_data(), ROW1_DATA);
        assert_eq!(row1.size(), 9);
        assert_eq!(row1.get_data().count_ones() as u8, row1.size());
        assert!(row1.contains(CellCoords(Digit::One, Digit::One)));
        assert!(row1.contains(CellCoords(Digit::One, Digit::Two)));
        assert!(row1.contains(CellCoords(Digit::One, Digit::Three)));
        assert!(row1.contains(CellCoords(Digit::One, Digit::Four)));
        assert!(row1.contains(CellCoords(Digit::One, Digit::Five)));
        assert!(row1.contains(CellCoords(Digit::One, Digit::Six)));
        assert!(row1.contains(CellCoords(Digit::One, Digit::Seven)));
        assert!(row1.contains(CellCoords(Digit::One, Digit::Eight)));
        assert!(row1.contains(CellCoords(Digit::One, Digit::Nine)));

        let row5 = CellSet::new_row(Digit::Five);
        assert_eq!(row5.get_data(), ROW1_DATA << (9*4));
        assert_eq!(row5.size(), 9);
        assert_eq!(row5.get_data().count_ones() as u8, row5.size());
        assert!(row5.contains(CellCoords(Digit::Five, Digit::One)));
        assert!(row5.contains(CellCoords(Digit::Five, Digit::Two)));
        assert!(row5.contains(CellCoords(Digit::Five, Digit::Three)));
        assert!(row5.contains(CellCoords(Digit::Five, Digit::Four)));
        assert!(row5.contains(CellCoords(Digit::Five, Digit::Five)));
        assert!(row5.contains(CellCoords(Digit::Five, Digit::Six)));
        assert!(row5.contains(CellCoords(Digit::Five, Digit::Seven)));
        assert!(row5.contains(CellCoords(Digit::Five, Digit::Eight)));
        assert!(row5.contains(CellCoords(Digit::Five, Digit::Nine)));

        let row9 = CellSet::new_row(Digit::Nine);
        assert_eq!(row9.get_data(), ROW1_DATA << (9*8));
        assert_eq!(row9.size(), 9);
        assert_eq!(row9.get_data().count_ones() as u8, row9.size());
        assert!(row9.contains(CellCoords(Digit::Nine, Digit::One)));
        assert!(row9.contains(CellCoords(Digit::Nine, Digit::Two)));
        assert!(row9.contains(CellCoords(Digit::Nine, Digit::Three)));
        assert!(row9.contains(CellCoords(Digit::Nine, Digit::Four)));
        assert!(row9.contains(CellCoords(Digit::Nine, Digit::Five)));
        assert!(row9.contains(CellCoords(Digit::Nine, Digit::Six)));
        assert!(row9.contains(CellCoords(Digit::Nine, Digit::Seven)));
        assert!(row9.contains(CellCoords(Digit::Nine, Digit::Eight)));
        assert!(row9.contains(CellCoords(Digit::Nine, Digit::Nine)));


        let col1 = CellSet::new_column(Digit::One);
        assert_eq!(col1.get_data(), COL1_DATA);
        assert_eq!(col1.size(), 9);
        assert_eq!(col1.get_data().count_ones() as u8, col1.size());
        assert!(col1.contains(CellCoords(Digit::One, Digit::One)));
        assert!(col1.contains(CellCoords(Digit::Two, Digit::One)));
        assert!(col1.contains(CellCoords(Digit::Three, Digit::One)));
        assert!(col1.contains(CellCoords(Digit::Four, Digit::One)));
        assert!(col1.contains(CellCoords(Digit::Five, Digit::One)));
        assert!(col1.contains(CellCoords(Digit::Six, Digit::One)));
        assert!(col1.contains(CellCoords(Digit::Seven, Digit::One)));
        assert!(col1.contains(CellCoords(Digit::Eight, Digit::One)));
        assert!(col1.contains(CellCoords(Digit::Nine, Digit::One)));

        let col2 = CellSet::new_column(Digit::Two);
        assert_eq!(col2.get_data(), COL1_DATA << 1);
        assert_eq!(col2.size(), 9);
        assert_eq!(col2.get_data().count_ones() as u8, col2.size());
        assert!(col2.contains(CellCoords(Digit::One, Digit::Two)));
        assert!(col2.contains(CellCoords(Digit::Two, Digit::Two)));
        assert!(col2.contains(CellCoords(Digit::Three, Digit::Two)));
        assert!(col2.contains(CellCoords(Digit::Four, Digit::Two)));
        assert!(col2.contains(CellCoords(Digit::Five, Digit::Two)));
        assert!(col2.contains(CellCoords(Digit::Six, Digit::Two)));
        assert!(col2.contains(CellCoords(Digit::Seven, Digit::Two)));
        assert!(col2.contains(CellCoords(Digit::Eight, Digit::Two)));
        assert!(col2.contains(CellCoords(Digit::Nine, Digit::Two)));

        let col7 = CellSet::new_column(Digit::Seven);
        assert_eq!(col7.get_data(), COL1_DATA << 6);
        assert_eq!(col7.size(), 9);
        assert_eq!(col7.get_data().count_ones() as u8, col7.size());
        assert!(col7.contains(CellCoords(Digit::One, Digit::Seven)));
        assert!(col7.contains(CellCoords(Digit::Two, Digit::Seven)));
        assert!(col7.contains(CellCoords(Digit::Three, Digit::Seven)));
        assert!(col7.contains(CellCoords(Digit::Four, Digit::Seven)));
        assert!(col7.contains(CellCoords(Digit::Five, Digit::Seven)));
        assert!(col7.contains(CellCoords(Digit::Six, Digit::Seven)));
        assert!(col7.contains(CellCoords(Digit::Seven, Digit::Seven)));
        assert!(col7.contains(CellCoords(Digit::Eight, Digit::Seven)));
        assert!(col7.contains(CellCoords(Digit::Nine, Digit::Seven)));

        let box1 = CellSet::new_box(Digit::One);
        assert_eq!(box1.get_data(), BOX1_DATA);
        assert_eq!(box1.size(), 9);
        assert_eq!(box1.get_data().count_ones() as u8, box1.size());
        assert!(box1.contains(CellCoords(Digit::One, Digit::One)));
        assert!(box1.contains(CellCoords(Digit::One, Digit::Two)));
        assert!(box1.contains(CellCoords(Digit::One, Digit::Three)));
        assert!(box1.contains(CellCoords(Digit::Two, Digit::One)));
        assert!(box1.contains(CellCoords(Digit::Two, Digit::Two)));
        assert!(box1.contains(CellCoords(Digit::Two, Digit::Three)));
        assert!(box1.contains(CellCoords(Digit::Three, Digit::One)));
        assert!(box1.contains(CellCoords(Digit::Three, Digit::Two)));
        assert!(box1.contains(CellCoords(Digit::Three, Digit::Three)));

        let box2 = CellSet::new_box(Digit::Two);
        assert_eq!(box2.get_data(), BOX1_DATA << 3);
        assert_eq!(box2.size(), 9);
        assert_eq!(box2.get_data().count_ones() as u8, box2.size());
        assert!(box2.contains(CellCoords(Digit::One, Digit::Four)));
        assert!(box2.contains(CellCoords(Digit::One, Digit::Five)));
        assert!(box2.contains(CellCoords(Digit::One, Digit::Six)));
        assert!(box2.contains(CellCoords(Digit::Two, Digit::Four)));
        assert!(box2.contains(CellCoords(Digit::Two, Digit::Five)));
        assert!(box2.contains(CellCoords(Digit::Two, Digit::Six)));
        assert!(box2.contains(CellCoords(Digit::Three, Digit::Four)));
        assert!(box2.contains(CellCoords(Digit::Three, Digit::Five)));
        assert!(box2.contains(CellCoords(Digit::Three, Digit::Six)));

        let box4 = CellSet::new_box(Digit::Four);
        assert_eq!(box4.get_data(), BOX1_DATA << 27);
        assert_eq!(box4.size(), 9);
        assert_eq!(box4.get_data().count_ones() as u8, box4.size());
        assert!(box4.contains(CellCoords(Digit::Four, Digit::One)));
        assert!(box4.contains(CellCoords(Digit::Four, Digit::Two)));
        assert!(box4.contains(CellCoords(Digit::Four, Digit::Three)));
        assert!(box4.contains(CellCoords(Digit::Five, Digit::One)));
        assert!(box4.contains(CellCoords(Digit::Five, Digit::Two)));
        assert!(box4.contains(CellCoords(Digit::Five, Digit::Three)));
        assert!(box4.contains(CellCoords(Digit::Six, Digit::One)));
        assert!(box4.contains(CellCoords(Digit::Six, Digit::Two)));
        assert!(box4.contains(CellCoords(Digit::Six, Digit::Three)));

        let box9 = CellSet::new_box(Digit::Nine);
        assert_eq!(box9.get_data(), BOX1_DATA << 60);
        assert_eq!(box9.size(), 9);
        assert_eq!(box9.get_data().count_ones() as u8, box9.size());
        assert!(box9.contains(CellCoords(Digit::Seven, Digit::Seven)));
        assert!(box9.contains(CellCoords(Digit::Seven, Digit::Eight)));
        assert!(box9.contains(CellCoords(Digit::Seven, Digit::Nine)));
        assert!(box9.contains(CellCoords(Digit::Eight, Digit::Seven)));
        assert!(box9.contains(CellCoords(Digit::Eight, Digit::Eight)));
        assert!(box9.contains(CellCoords(Digit::Eight, Digit::Nine)));
        assert!(box9.contains(CellCoords(Digit::Nine, Digit::Seven)));
        assert!(box9.contains(CellCoords(Digit::Nine, Digit::Eight)));
        assert!(box9.contains(CellCoords(Digit::Nine, Digit::Nine)));
    }

    #[test]
    fn test_insert() {
        let mut cs = CellSet::new();
        assert_eq!(cs.get_data(), 0);
        assert_eq!(cs.size(), 0);
        cs.insert(CellCoords(Digit::One, Digit::One));
        assert_eq!(cs.get_data(), 1);
        assert_eq!(cs.size(), 1);
        cs.insert(CellCoords(Digit::One, Digit::Seven));
        assert_eq!(cs.get_data(), 65);
        assert_eq!(cs.size(), 2);
        cs.insert(CellCoords(Digit::One, Digit::Seven));
        assert_eq!(cs.get_data(), 65);
        assert_eq!(cs.size(), 2);
        cs.insert(CellCoords(Digit::Seven, Digit::Two));
        assert_eq!(cs.get_data(), 65 + (1<<55));
        assert_eq!(cs.size(), 3);

        cs.insert_all(&CellSet::new_row(Digit::One));
        assert_eq!(cs.get_data(), ROW1_DATA + (1<<55));
        assert_eq!(cs.size(), 10);

        cs.insert_all(&CellSet::new_column(Digit::Two));
        assert_eq!(cs.get_data(), ROW1_DATA | (COL1_DATA<<1));
        assert_eq!(cs.size(), 17);
        assert_eq!(cs.get_data().count_ones() as u8, cs.size());
    }

    #[test]
    fn test_remove() {
        let mut cs = CellSet::new_box(Digit::One);
        assert_eq!(cs.get_data(), BOX1_DATA);
        assert_eq!(cs.size(), 9);
        cs.remove(CellCoords(Digit::One, Digit::Two));
        assert_eq!(cs.get_data(), BOX1_DATA - 2);
        assert_eq!(cs.size(), 8);
        cs.remove(CellCoords(Digit::Two, Digit::Three));
        assert_eq!(cs.get_data(), BOX1_DATA - 2 - (1<<11));
        assert_eq!(cs.size(), 7);
        cs.remove(CellCoords(Digit::Two, Digit::Three));
        assert_eq!(cs.get_data(), BOX1_DATA - 2 - (1<<11));
        assert_eq!(cs.size(), 7);

        cs.remove_all(&CellSet::new_row(Digit::Three));
        assert_eq!(cs.get_data(), 1 + 4 + (1<<9) + (1<<10));
        assert_eq!(cs.size(), 4);

        cs.remove_all(&CellSet::new_column(Digit::One));
        assert_eq!(cs.get_data(), 4 + (1<<10));
        assert_eq!(cs.size(), 2);

        cs.remove_all(&CellSet::new_box(Digit::Five));
        assert_eq!(cs.get_data(), 4 + (1<<10));
        assert_eq!(cs.size(), 2);
    }

    #[test]
    fn test_phistomofel() {
        let mut set1 = CellSet::new();
        set1.insert_all(&CellSet::new_row(Digit::Three));
        set1.insert_all(&CellSet::new_box(Digit::Four));
        set1.insert_all(&CellSet::new_box(Digit::Six));
        set1.insert_all(&CellSet::new_row(Digit::Seven));
        assert_eq!(set1.size(), 9*4);

        let col12 = CellSet::union(&CellSet::new_column(Digit::One), &CellSet::new_column(Digit::Two));
        let col89 = CellSet::union(&CellSet::new_column(Digit::Nine), &CellSet::new_column(Digit::Eight));
        let set2 = CellSet::union(&col12, &col89);
        assert_eq!(set2.size(), 9*4);

        let (ring, boxes) = CellSet::unique_split(&set1, &set2);
        assert_eq!(ring.size(), 16);
        assert_eq!(boxes.size(), 16);

        // central ring
        {
            assert!(ring.contains(CellCoords(Digit::Three, Digit::Three)));
            assert!(ring.contains(CellCoords(Digit::Three, Digit::Four)));
            assert!(ring.contains(CellCoords(Digit::Three, Digit::Five)));
            assert!(ring.contains(CellCoords(Digit::Three, Digit::Six)));
            assert!(ring.contains(CellCoords(Digit::Three, Digit::Seven)));

            assert!(ring.contains(CellCoords(Digit::Four, Digit::Three)));
            assert!(ring.contains(CellCoords(Digit::Four, Digit::Seven)));

            assert!(ring.contains(CellCoords(Digit::Five, Digit::Three)));
            assert!(ring.contains(CellCoords(Digit::Five, Digit::Seven)));

            assert!(ring.contains(CellCoords(Digit::Six, Digit::Three)));
            assert!(ring.contains(CellCoords(Digit::Six, Digit::Seven)));

            assert!(ring.contains(CellCoords(Digit::Seven, Digit::Three)));
            assert!(ring.contains(CellCoords(Digit::Seven, Digit::Four)));
            assert!(ring.contains(CellCoords(Digit::Seven, Digit::Five)));
            assert!(ring.contains(CellCoords(Digit::Seven, Digit::Six)));
            assert!(ring.contains(CellCoords(Digit::Seven, Digit::Seven)));
        }

        // outer 2x2s
        {
            assert!(boxes.contains(CellCoords(Digit::One, Digit::One)));
            assert!(boxes.contains(CellCoords(Digit::One, Digit::Two)));
            assert!(boxes.contains(CellCoords(Digit::Two, Digit::One)));
            assert!(boxes.contains(CellCoords(Digit::Two, Digit::Two)));

            assert!(boxes.contains(CellCoords(Digit::One, Digit::Eight)));
            assert!(boxes.contains(CellCoords(Digit::One, Digit::Nine)));
            assert!(boxes.contains(CellCoords(Digit::Two, Digit::Eight)));
            assert!(boxes.contains(CellCoords(Digit::Two, Digit::Nine)));

            assert!(boxes.contains(CellCoords(Digit::Eight, Digit::One)));
            assert!(boxes.contains(CellCoords(Digit::Eight, Digit::Two)));
            assert!(boxes.contains(CellCoords(Digit::Nine, Digit::One)));
            assert!(boxes.contains(CellCoords(Digit::Nine, Digit::Two)));

            assert!(boxes.contains(CellCoords(Digit::Eight, Digit::Eight)));
            assert!(boxes.contains(CellCoords(Digit::Eight, Digit::Nine)));
            assert!(boxes.contains(CellCoords(Digit::Nine, Digit::Eight)));
            assert!(boxes.contains(CellCoords(Digit::Nine, Digit::Nine)));
        }

    }

    #[test]
    fn test_iterator() {
        let mut set1 = CellSet::new();

        set1.insert(CellCoords(Digit::Three, Digit::Eight));
        set1.insert(CellCoords(Digit::Five, Digit::Five));
        set1.insert(CellCoords(Digit::One, Digit::Three));
        set1.insert(CellCoords(Digit::Nine, Digit::Nine));

        let mut iter = set1.into_iter();

        let cell = iter.next();
        assert!(cell.is_some());
        assert_eq!(cell.unwrap(), CellCoords(Digit::One, Digit::Three));

        let cell = iter.next();
        assert!(cell.is_some());
        assert_eq!(cell.unwrap(), CellCoords(Digit::Three, Digit::Eight));

        let cell = iter.next();
        assert!(cell.is_some());
        assert_eq!(cell.unwrap(), CellCoords(Digit::Five, Digit::Five));

        let cell = iter.next();
        assert!(cell.is_some());
        assert_eq!(cell.unwrap(), CellCoords(Digit::Nine, Digit::Nine));

        let cell = iter.next();
        assert!(cell.is_none());
    }

    #[test]
    fn test_first_last() {
        let row1 = CellSet::new_row(Digit::One);
        assert_eq!(row1.first(), Some(CellCoords(Digit::One, Digit::One)));
        assert_eq!(row1.last(), Some(CellCoords(Digit::One, Digit::Nine)));

        let col9 = CellSet::new_column(Digit::Nine);
        assert_eq!(col9.first(), Some(CellCoords(Digit::One, Digit::Nine)));
        assert_eq!(col9.last(), Some(CellCoords(Digit::Nine, Digit::Nine)));

        let box5 = CellSet::new_box(Digit::Five);
        assert_eq!(box5.first(), Some(CellCoords(Digit::Four, Digit::Four)));
        assert_eq!(box5.last(), Some(CellCoords(Digit::Six, Digit::Six)));
    }
}
