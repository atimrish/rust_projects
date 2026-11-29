use crate::common::primitives::Primitive;

use super::primitives::{Operator, ProgramError};
use super::split_expression::{SplitExressionResult, split_expression};
use super::tokenize;
use super::unwrap_braces;

pub fn solve(expression: &str) -> Result<f32, String> {
    let primitives = tokenize(expression).map_err(|err| match err {
        ProgramError::BracesMismatch => "Braces mismatch".to_string(),
        ProgramError::NothingGiven => "Nothing given".to_string(),
        ProgramError::Parse => "Parse error".to_string(),
        ProgramError::UnexpectedCharacter(c) => format!("Unexpected character: {}", c),
    })?;

    Ok(expr(&primitives))
}

fn expr(primitives: &[Primitive]) -> f32 {
    let temp_expr = unwrap_braces(primitives);
    let temp_expr = split_expression(temp_expr);

    match temp_expr {
        SplitExressionResult::SubExpression(sub) => {
            let left = expr(sub.left);
            let right = expr(sub.right);

            return match sub.operator {
                Operator::Addition => left + right,
                Operator::Subtraction => left - right,
                Operator::Multiplication => left * right,
                Operator::Division => left / right,
                Operator::Exponentiation => left.powf(right),
            };
        }
        SplitExressionResult::Number(n) => return n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_primitive() {
        match solve("1") {
            Ok(n) => assert_eq!(n, 1f32),
            Err(_) => assert!(false),
        }
    }

    #[test]
    fn simple_addition() {
        match solve("1 + 2") {
            Ok(n) => assert_eq!(n, 3f32),
            Err(_) => assert!(false),
        }
    }

    #[test]
    fn simple_subtraction() {
        match solve("1 - 2") {
            Ok(n) => assert_eq!(n, -1f32),
            Err(_) => assert!(false),
        }
    }

    #[test]
    fn simple_multiplication() {
        match solve("2 * 2") {
            Ok(n) => assert_eq!(n, 4f32),
            Err(_) => assert!(false),
        }
    }

    #[test]
    fn simple_division() {
        match solve("4 / 2") {
            Ok(n) => assert_eq!(n, 2f32),
            Err(_) => assert!(false),
        }
    }

    #[test]
    fn simple_exponentiation() {
        match solve("2 ^ 3") {
            Ok(n) => assert_eq!(n, 8f32),
            Err(_) => assert!(false),
        }
    }
}
