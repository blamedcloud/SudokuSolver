use std::cmp::Ordering;
use std::collections::BTreeSet;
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
const FULL_SIZE: u8 = 9;

impl DigitSet {
    pub fn full() -> Self {
        Self {
            data: FULL_DIGIT_SET,
            len: FULL_SIZE,
        }
    }

    pub fn single(digit: Digit) -> Self {
        let mut digits = DigitSet::new();
        digits.insert(digit);
        digits
    }

    pub fn digit_sum(&self) -> u8 {
        let mut total = 0;
        for digit in self.into_iter() {
            total += digit.number();
        }
        total
    }

    pub fn subsets_sum_to(&self, sum: u8) -> BTreeSet<DigitSet> {
        let digit_sum = self.digit_sum();
        if digit_sum < sum {
            return BTreeSet::new();
        } else if digit_sum == sum {
            let mut subsets = BTreeSet::new();
            subsets.insert(self.clone());
            return subsets;
        }
        // digit_sum > sum
        let mut subsets = BTreeSet::new();
        for digit in self.into_iter() {
            if digit_sum - digit.number() >= sum {
                let mut subset = self.clone();
                subset.remove(digit);
                let reduced_subsets = subset.subsets_sum_to(sum);
                subsets.extend(reduced_subsets);
            }
        }
        subsets
    }
}

impl PartialOrd for DigitSet {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let size_cmp = self.size().cmp(&other.size());
        if size_cmp == Ordering::Equal {
            Some(self.get_data().cmp(&other.get_data()))
        } else {
            Some(size_cmp)
        }
    }
}

impl Ord for DigitSet {
    fn cmp(&self, other: &Self) -> Ordering {
        let size_cmp = self.size().cmp(&other.size());
        if size_cmp == Ordering::Equal {
            self.get_data().cmp(&other.get_data())
        } else {
            size_cmp
        }
    }
}


impl BitSet<Digit, u16> for DigitSet {
    fn new() -> Self {
        Self {
            data: 0,
            len: 0,
        }
    }

    fn from_data(data: u16) -> Self {
        let new_data = data & FULL_DIGIT_SET;
        DigitSet {
            data: new_data,
            len: new_data.count_ones() as u8,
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

    fn complement(&self) -> Self {
        let new_data = FULL_DIGIT_SET ^ self.data;
        Self {
            data: new_data,
            len: FULL_SIZE - self.size(),
        }
    }

    fn first(&self) -> Option<Digit> {
        if self.size() == 0 {
            None
        } else {
            Digit::from_u8(self.data.trailing_zeros() as u8)
        }
    }

    fn last(&self) -> Option<Digit> {
        if self.size() == 0 {
            None
        } else {
            Digit::from_u8(self.data.ilog2() as u8)
        }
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
    fn test_from_data() {
        let ds = DigitSet::from_data(FULL_DIGIT_SET);
        assert_eq!(ds.get_data(), FULL_DIGIT_SET);
        assert_eq!(ds.size(), 9);

        let ds = DigitSet::from_data(1025);
        assert_eq!(ds.get_data(), 0);
        assert_eq!(ds.size(), 0);

        let ds = DigitSet::from_data(2047);
        assert_eq!(ds.get_data(), FULL_DIGIT_SET);
        assert_eq!(ds.size(), 9);

        let ds = DigitSet::from_data(2049);
        assert_eq!(ds.get_data(), 0);
        assert_eq!(ds.size(), 0);

        let ds = DigitSet::from_data(146);
        assert_eq!(ds.get_data(), 146);
        assert_eq!(ds.size(), 3);
        assert!(ds.contains(Digit::One));
        assert!(ds.contains(Digit::Four));
        assert!(ds.contains(Digit::Seven));

        let ds2 = DigitSet::from_data(2194);
        assert_eq!(ds.get_data(), 146);
        assert_eq!(ds.size(), 3);
        assert_eq!(ds, ds2);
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

    #[test]
    fn test_complement() {
        let empty = DigitSet::new();
        let full = DigitSet::full();
        assert_eq!(empty.complement(), full);
        assert_eq!(full.complement(), empty);

        let mut ds = DigitSet::new();
        ds.insert(Digit::Three);
        ds.insert(Digit::Four);
        ds.insert(Digit::Seven);
        assert_eq!(ds.get_data(), 152);
        assert_eq!(ds.size(), 3);

        let complement = ds.complement();
        assert_eq!(complement.get_data(), 870);
        assert_eq!(complement.size(), 6);
    }

    #[test]
    fn test_first_last() {
        let ds1 = DigitSet::single(Digit::One);
        assert_eq!(ds1.first(), Some(Digit::One));
        assert_eq!(ds1.last(), Some(Digit::One));
        let ds9 = DigitSet::single(Digit::Nine);
        assert_eq!(ds9.first(), Some(Digit::Nine));
        assert_eq!(ds9.last(), Some(Digit::Nine));

        let ds19 = DigitSet::from_data(514);
        assert_eq!(ds19.first(), Some(Digit::One));
        assert_eq!(ds19.last(), Some(Digit::Nine));

        let ds357 = DigitSet::from_data(168);
        assert_eq!(ds357.first(), Some(Digit::Three));
        assert_eq!(ds357.last(), Some(Digit::Seven));
    }

    #[test]
    fn test_digit_sum() {
        let full = DigitSet::full();
        assert_eq!(full.digit_sum(), 45);

        let ds147 = DigitSet::from_data(146);
        assert_eq!(ds147.digit_sum(), 12);
    }

    #[test]
    fn test_digit_subset_sum() {
        let full = DigitSet::full();
        let sums_to_10 = full.subsets_sum_to(10);
        assert_eq!(sums_to_10.len(), 9);

        let ds19 = DigitSet::from_data(514);
        assert!(sums_to_10.contains(&ds19));
        let ds28 = DigitSet::from_data(260);
        assert!(sums_to_10.contains(&ds28));
        let ds37 = DigitSet::from_data(136);
        assert!(sums_to_10.contains(&ds37));
        let ds46 = DigitSet::from_data(80);
        assert!(sums_to_10.contains(&ds46));

        let ds127 = DigitSet::from_data(134);
        assert!(sums_to_10.contains(&ds127));
        let ds136 = DigitSet::from_data(74);
        assert!(sums_to_10.contains(&ds136));
        let ds145 = DigitSet::from_data(50);
        assert!(sums_to_10.contains(&ds145));
        let ds235 = DigitSet::from_data(44);
        assert!(sums_to_10.contains(&ds235));

        let ds1234 = DigitSet::from_data(30);
        assert!(sums_to_10.contains(&ds1234));

        let ds_no19 = DigitSet::from_data(FULL_DIGIT_SET - 514);
        assert_eq!(ds_no19.size(), 7);
        assert_eq!(ds_no19.digit_sum(), 35);

        let sums_to_22 = ds_no19.subsets_sum_to(22);
        assert_eq!(sums_to_22.len(), 6);

        let ds8752 = DigitSet::from_data(420);
        assert!(sums_to_22.contains(&ds8752));
        let ds8743 = DigitSet::from_data(408);
        assert!(sums_to_22.contains(&ds8743));
        let ds8653 = DigitSet::from_data(360);
        assert!(sums_to_22.contains(&ds8653));
        let ds7654 = DigitSet::from_data(240);
        assert!(sums_to_22.contains(&ds7654));

        let ds85432 = DigitSet::from_data(316);
        assert!(sums_to_22.contains(&ds85432));
        let ds76432 = DigitSet::from_data(220);
        assert!(sums_to_22.contains(&ds76432));
    }
}
