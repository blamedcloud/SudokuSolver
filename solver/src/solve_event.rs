use sudoku::cell_set::CellCoords;
use sudoku::digit::Digit;
use sudoku::digit_set::DigitSet;
use crate::variant_rules::VariantName;

// Solve Events are stored in a Max-Heap, so they should
// be ordered from least impactful to most impactful.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum SolveEvent {
    CheckVariant(VariantName, usize),
    RemovePossibilities(CellCoords, DigitSet),
    WriteDigit(CellCoords, Digit),
}


#[cfg(test)]
mod tests {
    use std::collections::BinaryHeap;
    use sudoku::bit_set::IterHelp;
    use sudoku::cell_set::CellCoords;
    use sudoku::digit::Digit;
    use sudoku::digit_set::DigitSet;
    use crate::solve_event::SolveEvent::{RemovePossibilities, WriteDigit};

    #[test]
    fn order_test() {
        // This is mostly so I can be sure how the auto-derived traits work
        let coords = CellCoords::new(Digit::Three, Digit::Seven);
        let ds = DigitSet::single(Digit::Five);
        assert!(RemovePossibilities(coords, ds) < WriteDigit(coords, Digit::Five));
        assert!(WriteDigit(coords, Digit::Six) < WriteDigit(coords, Digit::Seven));
        assert!(WriteDigit(coords, Digit::Two) < WriteDigit(coords.next(), Digit::Two));
        assert!(RemovePossibilities(CellCoords::last(), ds) < WriteDigit(CellCoords::first(), Digit::One));
        let ds2 = DigitSet::single(Digit::Eight);
        assert!(ds < ds2);
        assert!(RemovePossibilities(coords, ds) < RemovePossibilities(coords, ds2));
        assert!(RemovePossibilities(coords, ds2) < RemovePossibilities(coords.next(), ds));
    }

    #[test]
    fn test_max_heap() {
        let mut heap = BinaryHeap::new();
        let rp1 = RemovePossibilities(CellCoords::first(), DigitSet::single(Digit::Five));
        heap.push(rp1);
        let wd1 = WriteDigit(CellCoords::new(Digit::Three, Digit::Seven), Digit::Three);
        heap.push(wd1);
        let rp2 = RemovePossibilities(CellCoords::last(), DigitSet::single(Digit::Seven));
        heap.push(rp2);
        let wd2 = WriteDigit(CellCoords::new(Digit::One, Digit::Nine), Digit::Three);
        heap.push(wd2);
        let rp3 = RemovePossibilities(CellCoords::last(), DigitSet::single(Digit::Six));
        heap.push(rp3);

        assert_eq!(heap.len(), 5);
        let event1 = heap.pop().unwrap();
        assert_eq!(event1, wd1);
        let event2 = heap.pop().unwrap();
        assert_eq!(event2, wd2);
        let event3 = heap.pop().unwrap();
        assert_eq!(event3, rp2);
        let peek = heap.peek_mut().unwrap().clone();
        assert_eq!(peek, rp3);
        let event4 = heap.pop().unwrap();
        assert_eq!(event4, peek);
        let event5 = heap.pop().unwrap();
        assert_eq!(event5, rp1);
        assert!(heap.is_empty());
    }
}
