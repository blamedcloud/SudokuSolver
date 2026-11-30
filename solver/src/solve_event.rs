use sudoku::cell_set::CellCoords;
use sudoku::digit::Digit;
use sudoku::digit_set::DigitSet;

// Solve Events are stored in a Max-Heap, so they should
// be ordered from least impactful to most impactful.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum SolveEvent {
    RemovePossibilities(CellCoords, DigitSet),
    WriteDigit(CellCoords, Digit),
}
