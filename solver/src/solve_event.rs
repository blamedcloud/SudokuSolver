use sudoku::cell_set::CellCoords;
use sudoku::digit::Digit;
use sudoku::digit_set::DigitSet;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum SolveEvent {
    RemovePossibilities(CellCoords, DigitSet),
    WriteDigit(CellCoords, Digit),
}
