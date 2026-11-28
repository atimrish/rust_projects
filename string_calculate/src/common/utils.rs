use super::primitives::ProgramError;
use std::str::FromStr;

pub fn parse_slice<T: FromStr>(
    expression: &str,
    start: &usize,
    end: &usize,
) -> Result<T, ProgramError> {
    let slice = &expression[*start..*end + 1];
    slice.parse::<T>().map_err(|_| ProgramError::Parse)
}
