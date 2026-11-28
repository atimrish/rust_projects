use std::fmt::Display;

#[derive(Eq, PartialEq, Clone, Copy, Debug)]
pub enum Operator {
    Addition,
    Subtraction,
    Multiplication,
    Division,
    Exponentiation,
}

impl Operator {
    pub fn get_order(&self) -> u8 {
        match self {
            Self::Addition | Self::Subtraction => 0,
            Self::Multiplication | Self::Division => 1,
            Self::Exponentiation => 2,
        }
    }

    pub fn is(c: &char) -> Option<Self> {
        match c {
            '+' => Some(Self::Addition),
            '-' => Some(Self::Subtraction),
            '*' => Some(Self::Multiplication),
            '/' => Some(Self::Division),
            '^' => Some(Self::Exponentiation),
            _ => None,
        }
    }
}

impl Display for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Addition => write!(f, "Addition"),
            Self::Subtraction => write!(f, "Subtraction"),
            Self::Multiplication => write!(f, "Multiplication"),
            Self::Division => write!(f, "Division"),
            Self::Exponentiation => write!(f, "Exponentiation"),
        }
    }
}
