use sudoku::bit_set::BitSet;
use sudoku::cell::DigitData;
use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::color::{Color, ColorSet, ColorType};
use sudoku::digit::Digit;
use sudoku::digit_set::DigitSet;
use sudoku::grid::Grid;
use crate::solve_error::SolveError;
use crate::variant_rules::VariantName;

// Solve Events are stored in a Max-Heap, so they should
// be ordered from least impactful to most impactful.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum SolveEvent {
    CheckVariant(VariantName, usize),
    NewColor(ColorType, CellSet),
    EquateColors(Color, Color),
    UpdateColorDigitData(Color, DigitData),
    RemoveColorPossibilities(CellCoords, ColorSet),
    WriteColor(CellCoords, Color),
    RemoveDigitPossibilities(CellCoords, DigitSet),
    WriteDigit(CellCoords, Digit),
}

impl SolveEvent {

    pub fn add_digit_data_merge_events(coords: CellCoords, merge_data: &DigitData, grid: &Grid) -> Result<Vec<SolveEvent>, SolveError> {
        let mut events = Vec::new();
        let cell_data = grid.get_cell(coords).get_digit_data();
        if cell_data != merge_data {
            match (merge_data, cell_data) {
                (DigitData::HasDigit(new), DigitData::HasDigit(old)) => {
                    if old != new {
                        return Err(SolveError::NoPossibleDigits(coords));
                    }
                },
                (DigitData::HasDigit(new), DigitData::Undetermined(old)) => {
                    if !old.contains(*new) {
                        return Err(SolveError::NoPossibleDigits(coords));
                    } else {
                        events.push(SolveEvent::WriteDigit(coords, *new));
                    }
                },
                (DigitData::Undetermined(new), DigitData::HasDigit(old)) => {
                    if !new.contains(*old) {
                        return Err(SolveError::NoPossibleDigits(coords));
                    }
                },
                (DigitData::Undetermined(new), DigitData::Undetermined(old)) => {
                    let both = DigitSet::intersection(old, new);
                    if both.size() == 0 {
                        return Err(SolveError::NoPossibleDigits(coords));
                    }
                    if old.size() > both.size() {
                        let mut remove = old.clone();
                        remove.remove_all(&both);
                        events.push(SolveEvent::RemoveDigitPossibilities(coords, remove));
                    }
                },
            }
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BinaryHeap;
    use sudoku::bit_set::IterHelp;
    use sudoku::cell_set::CellCoords;
    use sudoku::digit::Digit;
    use sudoku::digit_set::DigitSet;
    use crate::solve_event::SolveEvent::{RemoveDigitPossibilities, WriteDigit};

    #[test]
    fn order_test() {
        // This is mostly so I can be sure how the auto-derived traits work
        let coords = CellCoords::new(Digit::Three, Digit::Seven);
        let ds = DigitSet::single(Digit::Five);
        assert!(RemoveDigitPossibilities(coords, ds) < WriteDigit(coords, Digit::Five));
        assert!(WriteDigit(coords, Digit::Six) < WriteDigit(coords, Digit::Seven));
        assert!(WriteDigit(coords, Digit::Two) < WriteDigit(coords.next(), Digit::Two));
        assert!(RemoveDigitPossibilities(CellCoords::last(), ds) < WriteDigit(CellCoords::first(), Digit::One));
        let ds2 = DigitSet::single(Digit::Eight);
        assert!(ds < ds2);
        assert!(RemoveDigitPossibilities(coords, ds) < RemoveDigitPossibilities(coords, ds2));
        assert!(RemoveDigitPossibilities(coords, ds2) < RemoveDigitPossibilities(coords.next(), ds));
    }

    #[test]
    fn test_max_heap() {
        let mut heap = BinaryHeap::new();
        let rp1 = RemoveDigitPossibilities(CellCoords::first(), DigitSet::single(Digit::Five));
        heap.push(rp1);
        let wd1 = WriteDigit(CellCoords::new(Digit::Three, Digit::Seven), Digit::Three);
        heap.push(wd1);
        let rp2 = RemoveDigitPossibilities(CellCoords::last(), DigitSet::single(Digit::Seven));
        heap.push(rp2);
        let wd2 = WriteDigit(CellCoords::new(Digit::One, Digit::Nine), Digit::Three);
        heap.push(wd2);
        let rp3 = RemoveDigitPossibilities(CellCoords::last(), DigitSet::single(Digit::Six));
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
