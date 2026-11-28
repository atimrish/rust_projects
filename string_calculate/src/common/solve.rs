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
