use crate::bit_set::{BitSet, BitSetIter};
use crate::digit::Digit;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct DigitSet {
    // essentially a bitvector
    data: u16,
    len: u8,
}

// 2^1 + 2^2 + ... + 2^9
const FULL_DIGIT_SET: u16 = 1022;

impl DigitSet {
    pub fn full() -> Self {
        Self {
            data: FULL_DIGIT_SET,
            len: 9,
        }
    }

    pub fn single(digit: Digit) -> Self {
        let mut digits = DigitSet::new();
        digits.insert(digit);
        digits
    }
}

impl BitSet<Digit, u16> for DigitSet {
    fn new() -> Self {
        Self {
            data: 0,
            len: 0,
        }
    }

    fn from(data: u16) -> Self {
        DigitSet {
            data,
            len: data.count_ones() as u8,
        }
    }

    fn get_data(&self) -> u16 {
        self.data
    }

    fn size(&self) -> u8 {
        self.len
    }

    fn contains(&self, digit: Digit) -> bool {
        // checks if the correct bit is set.
        ((self.data >> digit.number()) & 1) == 1
    }

    fn insert(&mut self, digit: Digit) {
        if !self.contains(digit) {
            self.data |= 1 << digit.number();
            self.len += 1;
        }
    }

    fn insert_all(&mut self, digits: &DigitSet) {
        self.data |= digits.get_data();
        self.len = self.data.count_ones() as u8;
    }

    fn remove(&mut self, digit: Digit) {
        if self.contains(digit) {
            self.data &= !(1 << digit.number());
            self.len -= 1;
        }
    }

    fn remove_all(&mut self, digits: &DigitSet) {
        self.data = self.data & (self.data ^ digits.get_data());
        self.len = self.data.count_ones() as u8;
    }
}

impl IntoIterator for DigitSet {
    type Item = Digit;
    type IntoIter = BitSetIter<Digit, u16, DigitSet>;
    fn into_iter(self) -> Self::IntoIter {
        BitSetIter::new(self)
    }
}

#[cfg(test)]
mod tests {
    use crate::bit_set::BitSet;
    use crate::digit::Digit;
    use crate::digit_set::{DigitSet, FULL_DIGIT_SET};

    #[test]
    fn test_new() {
        let ds = DigitSet::full();
        assert_eq!(ds.get_data(), FULL_DIGIT_SET);
        assert_eq!(ds.size(), 9);

        let empty = DigitSet::new();
        assert_eq!(empty.get_data(), 0);
        assert_eq!(empty.size(), 0);
    }

    #[test]
    fn test_contains() {
        let ds = DigitSet::full();
        assert!(ds.contains(Digit::One));
        assert!(ds.contains(Digit::Two));
        assert!(ds.contains(Digit::Three));
        assert!(ds.contains(Digit::Four));
        assert!(ds.contains(Digit::Five));
        assert!(ds.contains(Digit::Six));
        assert!(ds.contains(Digit::Seven));
        assert!(ds.contains(Digit::Eight));
        assert!(ds.contains(Digit::Nine));

        let ds = DigitSet::new();
        assert!(!ds.contains(Digit::One));
        assert!(!ds.contains(Digit::Two));
        assert!(!ds.contains(Digit::Three));
        assert!(!ds.contains(Digit::Four));
        assert!(!ds.contains(Digit::Five));
        assert!(!ds.contains(Digit::Six));
        assert!(!ds.contains(Digit::Seven));
        assert!(!ds.contains(Digit::Eight));
        assert!(!ds.contains(Digit::Nine));
    }

    #[test]
    fn test_insert() {
        let mut ds = DigitSet::new();

        ds.insert(Digit::Four);
        assert!(ds.contains(Digit::Four));
        assert_eq!(ds.size(), 1);
        assert_eq!(ds.get_data(), 16);

        ds.insert(Digit::Seven);
        assert!(ds.contains(Digit::Four));
        assert!(ds.contains(Digit::Seven));
        assert_eq!(ds.size(), 2);
        assert_eq!(ds.get_data(), 144);

        ds.insert(Digit::Four);
        assert!(ds.contains(Digit::Four));
        assert!(ds.contains(Digit::Seven));
        assert_eq!(ds.size(), 2);
        assert_eq!(ds.get_data(), 144);

        ds.insert(Digit::One);
        assert!(ds.contains(Digit::One));
        assert!(ds.contains(Digit::Four));
        assert!(ds.contains(Digit::Seven));
        assert_eq!(ds.size(), 3);
        assert_eq!(ds.get_data(), 146);
    }

    #[test]
    fn test_insert_all() {
        let mut ds1 = DigitSet::new();

        let mut ds2 = DigitSet::new();
        ds2.insert(Digit::One);
        ds2.insert(Digit::Four);
        ds2.insert(Digit::Seven);

        ds1.insert_all(&ds2);
        assert_eq!(ds1.size(), 3);
        assert_eq!(ds1.get_data(), 146);

        let mut ds3 = DigitSet::new();
        ds3.insert(Digit::Four);
        ds3.insert(Digit::Five);
        ds3.insert(Digit::Six);

        ds1.insert_all(&ds3);
        assert_eq!(ds1.size(), 5);
        assert_eq!(ds1.get_data(), 242);
    }

    #[test]
    fn test_remove() {
        let mut ds = DigitSet::full();

        ds.remove(Digit::Nine);
        assert!(!ds.contains(Digit::Nine));
        assert_eq!(ds.size(), 8);
        assert_eq!(ds.get_data(), 510);

        ds.remove(Digit::Six);
        assert!(!ds.contains(Digit::Six));
        assert_eq!(ds.size(), 7);
        assert_eq!(ds.get_data(), 446);

        ds.remove(Digit::Nine);
        assert!(!ds.contains(Digit::Nine));
        assert_eq!(ds.size(), 7);
        assert_eq!(ds.get_data(), 446);
    }

    #[test]
    fn test_remove_all() {
        let mut ds = DigitSet::full();

        let mut ds2 = DigitSet::new();
        ds2.insert(Digit::Two);
        ds2.insert(Digit::Five);
        ds2.insert(Digit::Eight);

        ds.remove_all(&ds2);
        assert_eq!(ds.size(), 6);
        assert_eq!(ds.get_data(), 730);

        let mut ds3 = DigitSet::new();
        ds3.insert(Digit::One);
        ds3.insert(Digit::Two);
        ds3.insert(Digit::Three);

        ds.remove_all(&ds3);
        assert_eq!(ds.size(), 4);
        assert_eq!(ds.get_data(), 720);
    }

    #[test]
    fn test_iterator() {
        let mut ds = DigitSet::new();

        ds.insert(Digit::Two);
        ds.insert(Digit::Seven);
        ds.insert(Digit::Three);
        ds.insert(Digit::Nine);

        let mut iter = ds.into_iter();

        let digit = iter.next();
        assert!(digit.is_some());
        assert_eq!(digit.unwrap(), Digit::Two);

        let digit = iter.next();
        assert!(digit.is_some());
        assert_eq!(digit.unwrap(), Digit::Three);

        let digit = iter.next();
        assert!(digit.is_some());
        assert_eq!(digit.unwrap(), Digit::Seven);

        let digit = iter.next();
        assert!(digit.is_some());
        assert_eq!(digit.unwrap(), Digit::Nine);

        let digit = iter.next();
        assert!(digit.is_none());
    }
}
