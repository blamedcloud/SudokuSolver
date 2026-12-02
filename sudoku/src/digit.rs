use crate::bit_set::IterHelp;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Digit {
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
}

impl Digit {
    pub fn number(&self) -> u8 {
        match self {
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
            Self::Five => 5,
            Self::Six => 6,
            Self::Seven => 7,
            Self::Eight => 8,
            Self::Nine => 9,
        }
    }

    pub fn char(&self) -> char {
        match self {
            Self::One => '1',
            Self::Two => '2',
            Self::Three => '3',
            Self::Four => '4',
            Self::Five => '5',
            Self::Six => '6',
            Self::Seven => '7',
            Self::Eight => '8',
            Self::Nine => '9',
        }
    }

    pub fn iterator() -> impl Iterator<Item = Digit> {
        [Digit::One, Digit::Two, Digit::Three, Digit::Four, Digit::Five, Digit::Six, Digit::Seven, Digit::Eight, Digit::Nine].iter().copied()
    }

    pub fn from_u8(value: u8) -> Option<Self> {
        let digit = match value {
            1 => Digit::One,
            2 => Digit::Two,
            3 => Digit::Three,
            4 => Digit::Four,
            5 => Digit::Five,
            6 => Digit::Six,
            7 => Digit::Seven,
            8 => Digit::Eight,
            9 => Digit::Nine,
            _ => return None,
        };
        Some(digit)
    }
}

impl IterHelp for Digit {
    fn next(&self) -> Self {
        match self {
            Digit::One => Digit::Two,
            Digit::Two => Digit::Three,
            Digit::Three => Digit::Four,
            Digit::Four => Digit::Five,
            Digit::Five => Digit::Six,
            Digit::Six => Digit::Seven,
            Digit::Seven => Digit::Eight,
            Digit::Eight => Digit::Nine,
            Digit::Nine => Digit::One,
        }
    }

    fn first() -> Self {
        Digit::One
    }

    fn last() -> Self {
        Digit::Nine
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Entropy {
    Low,
    Middle,
    High,
}

impl From<Digit> for Entropy {
    fn from(digit: Digit) -> Self {
        match digit {
            Digit::One | Digit::Two | Digit::Three => Self::Low,
            Digit::Four | Digit::Five | Digit::Six => Self::Middle,
            Digit::Seven | Digit::Eight | Digit::Nine => Self::High,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Mod3 {
    Zero,
    One,
    Two,
}

impl From<Digit> for Mod3 {
    fn from(digit: Digit) -> Self {
        match digit {
            Digit::One | Digit::Four | Digit::Seven => Self::One,
            Digit::Two | Digit::Five | Digit::Eight => Self::Two,
            Digit::Three | Digit::Six | Digit::Nine => Self::Zero,
        }
    }
}
