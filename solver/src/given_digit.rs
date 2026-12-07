use sudoku::cell_set::CellCoords;
use sudoku::digit::Digit;
use crate::solve_error::{ParseError, SolveError};
use crate::solve_error::SolveError::InputError;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct GivenDigit {
    pub row: Digit,
    pub col: Digit,
    pub digit: Digit,
}

impl GivenDigit {
    pub fn new(row: Digit, col: Digit, digit: Digit) -> Self {
        Self { row, col, digit }
    }

    pub fn get_coords(&self) -> CellCoords {
        CellCoords::new(self.row, self.col)
    }

    pub fn get_digit(&self) -> Digit {
        self.digit
    }
}


#[derive(Debug, PartialEq, Eq, Clone)]
pub struct GivensManager {
    given_digits: Vec<GivenDigit>,
}

impl GivensManager {
    pub fn new() -> Self {
        Self {
            given_digits: Vec::new(),
        }
    }

    pub fn from(given_digits: Vec<GivenDigit>) -> Self {
        Self {
            given_digits
        }
    }

    pub fn add_given(&mut self, given_digit: GivenDigit) {
        self.given_digits.push(given_digit);
    }

    pub fn parse_givens(input: &str) -> Result<Self, SolveError> {
        let mut givens = Vec::new();
        let lines: Vec<&str> = input.split(';').collect();
        if lines.len() != 9 {
            return Err(InputError(ParseError::RowNumError(lines.len())));
        }
        for (i, row) in Digit::iterator().enumerate() {
            let line = lines[i];
            if line.len() != 9 {
                return Err(InputError(ParseError::RowSizeError(row, line.len())));
            }
            for (j, col) in Digit::iterator().enumerate() {
                let char = line.chars().nth(j);
                if char.is_none() {
                    return Err(InputError(ParseError::CellError(CellCoords(row, col), None)));
                } else {
                    let char = char.unwrap();
                    match char {
                        '0' => {},
                        '1' => givens.push(GivenDigit::new(row, col, Digit::One)),
                        '2' => givens.push(GivenDigit::new(row, col, Digit::Two)),
                        '3' => givens.push(GivenDigit::new(row, col, Digit::Three)),
                        '4' => givens.push(GivenDigit::new(row, col, Digit::Four)),
                        '5' => givens.push(GivenDigit::new(row, col, Digit::Five)),
                        '6' => givens.push(GivenDigit::new(row, col, Digit::Six)),
                        '7' => givens.push(GivenDigit::new(row, col, Digit::Seven)),
                        '8' => givens.push(GivenDigit::new(row, col, Digit::Eight)),
                        '9' => givens.push(GivenDigit::new(row, col, Digit::Nine)),
                        _ => return Err(InputError(ParseError::CellError(CellCoords(row, col), Some(char)))),
                    }
                }
            }
        }
        Ok(GivensManager::from(givens))
    }

    pub fn iter(&'_ self) -> std::slice::Iter<'_, GivenDigit> {
        self.given_digits.iter()
    }
}


#[cfg(test)]
mod tests {
    use sudoku::digit::Digit;
    use crate::given_digit::{GivenDigit, GivensManager};

    #[test]
    fn test_parse_givens() {
        let string = "100000000;020000000;003000000;000400000;000050000;000006000;000000700;000000080;000000009";
        let mut expected_givens = Vec::new();
        expected_givens.push(GivenDigit::new(Digit::One, Digit::One, Digit::One));
        expected_givens.push(GivenDigit::new(Digit::Two, Digit::Two, Digit::Two));
        expected_givens.push(GivenDigit::new(Digit::Three, Digit::Three, Digit::Three));
        expected_givens.push(GivenDigit::new(Digit::Four, Digit::Four, Digit::Four));
        expected_givens.push(GivenDigit::new(Digit::Five, Digit::Five, Digit::Five));
        expected_givens.push(GivenDigit::new(Digit::Six, Digit::Six, Digit::Six));
        expected_givens.push(GivenDigit::new(Digit::Seven, Digit::Seven, Digit::Seven));
        expected_givens.push(GivenDigit::new(Digit::Eight, Digit::Eight, Digit::Eight));
        expected_givens.push(GivenDigit::new(Digit::Nine, Digit::Nine, Digit::Nine));
        let expected_gm = GivensManager::from(expected_givens);

        let givens = GivensManager::parse_givens(string);
        assert!(givens.is_ok());
        assert_eq!(expected_gm, givens.unwrap());
    }
}
