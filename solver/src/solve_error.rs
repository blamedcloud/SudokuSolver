use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::digit::Digit;


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum SolveError {
    InputError,
    OverWriteError(CellCoords, Digit, Digit), // coordinate, old_digit, new_digit
    NoPossibleDigits(CellCoords),
    InvalidGroupSize(CellSet),
}
