use sudoku::cell_set::{CellCoords, CellSet};
use sudoku::digit::Digit;


#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum SolveError {
    InputError(ParseError),
    OverWriteError(CellCoords, Digit, Digit), // coordinate, old_digit, new_digit
    NoPossibleDigits(CellCoords),
    InvalidGroupSize(CellSet),
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ParseError {
    RowNumError(usize), // number of rows
    RowSizeError(Digit, usize), // offending row, row size
    CellError(CellCoords, Option<char>), // offending cell, character
}
