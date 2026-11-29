use super::primitives::{Brace, Operator, Primitive};
use std::fmt::Display;

enum SplitExpressionState {
    Default,
    WaitingStartBrace,
}

#[derive(Debug, PartialEq)]
pub struct SubExpression<'a> {
    pub left: &'a [Primitive],
    pub right: &'a [Primitive],
    pub operator: &'a Operator,
}

#[derive(Debug, PartialEq)]
pub enum SplitExressionResult<'a> {
    SubExpression(SubExpression<'a>),
    Number(f32),
}

impl<'a> Display for SubExpression<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Left: ")?;
        for p in self.left.iter() {
            write!(f, "{} ", p)?;
        }

        writeln!(f)?;
        write!(f, "Right: ")?;
        for p in self.right.iter() {
            write!(f, "{} ", p)?;
        }

        writeln!(f)?;
        writeln!(f, "Operator: {}", self.operator)?;

        writeln!(f, "")
    }
}

pub fn split_expression<'a>(primitives: &'a [Primitive]) -> SplitExressionResult<'a> {
    //нужно найти оператор с наименьшим приоритетом
    let mut state: SplitExpressionState = SplitExpressionState::Default;
    let mut braces_stack: Vec<Brace> = Vec::new();
    let mut min_operator_reverse_index: Option<usize> = None;
    let mut min_operator: Option<&Operator> = None;

    //есть ли выражение?
    for (i, primitive) in primitives.iter().rev().enumerate() {
        match primitive {
            Primitive::Brace(Brace::End) => {
                state = SplitExpressionState::WaitingStartBrace;
                braces_stack.push(Brace::End);
                continue;
            }
            Primitive::Brace(Brace::Start) => match braces_stack.pop() {
                Some(_) => {
                    if braces_stack.is_empty() {
                        state = SplitExpressionState::Default;
                    }

                    continue;
                }
                None => {
                    //unwrap_braces guarrantee safety
                    continue;
                }
            },
            Primitive::Operator(operator) => {
                match state {
                    SplitExpressionState::Default => match min_operator {
                        Some(min_op) => {
                            if *min_op == Operator::Exponentiation
                                && *operator == Operator::Exponentiation
                            {
                                min_operator_reverse_index = Some(i);
                                continue;
                            }

                            if min_op.get_order() > operator.get_order() {
                                min_operator = Some(operator);
                                min_operator_reverse_index = Some(i);
                                continue;
                            }
                        }
                        None => {
                            min_operator = Some(operator);
                            min_operator_reverse_index = Some(i);
                        }
                    },
                    _ => (),
                }
                continue;
            }
            _ => {
                continue;
            }
        };
    }

    let Some(min_operator_reverse_index) = min_operator_reverse_index else {
        return match primitives.first() {
            Some(Primitive::Number(n)) => SplitExressionResult::Number(*n),
            _ => {
                panic!("unreachable first primitive");
            }
        };
    };

    let Some(min_operator) = min_operator else {
        eprintln!("unreachable");
        panic!("unreachable min operator");
    };

    let absolute_index = primitives.len() - min_operator_reverse_index;
    let left = &primitives[..absolute_index - 1];
    let right = &primitives[absolute_index..];

    SplitExressionResult::SubExpression(SubExpression {
        left,
        right,
        operator: &min_operator,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_expression() {
        let primitives = [
            Primitive::Number(1f32),
            Primitive::Operator(Operator::Addition),
            Primitive::Number(2f32),
        ];

        let expect = SplitExressionResult::SubExpression(SubExpression {
            left: &[Primitive::Number(1f32)],
            right: &[Primitive::Number(2f32)],
            operator: &Operator::Addition,
        });

        let result = split_expression(&primitives);
        assert_eq!(result, expect);
    }

    #[test]
    fn simple_value() {
        let primitives = [Primitive::Number(1f32)];
        let expect = SplitExressionResult::Number(1f32);

        let result = split_expression(&primitives);
        assert_eq!(result, expect);
    }

    #[test]
    fn expression_with_braces() {
        let primitives = [
            Primitive::Brace(Brace::Start),
            Primitive::Number(1f32),
            Primitive::Operator(Operator::Addition),
            Primitive::Number(2f32),
            Primitive::Brace(Brace::End),
            Primitive::Operator(Operator::Multiplication),
            Primitive::Number(3f32),
        ];

        let expect = SplitExressionResult::SubExpression(SubExpression {
            left: &[
                Primitive::Brace(Brace::Start),
                Primitive::Number(1f32),
                Primitive::Operator(Operator::Addition),
                Primitive::Number(2f32),
                Primitive::Brace(Brace::End),
            ],
            right: &[Primitive::Number(3f32)],
            operator: &Operator::Multiplication,
        });

        let result = split_expression(&primitives);
        assert_eq!(result, expect);
    }

    #[test]
    fn expression_with_priorities() {
        let primitives = [
            Primitive::Number(1f32),
            Primitive::Operator(Operator::Addition),
            Primitive::Number(2f32),
            Primitive::Operator(Operator::Addition),
            Primitive::Number(3f32),
        ];

        let expect = SplitExressionResult::SubExpression(SubExpression {
            left: &[
                Primitive::Number(1f32),
                Primitive::Operator(Operator::Addition),
                Primitive::Number(2f32),
            ],
            right: &[Primitive::Number(3f32)],
            operator: &Operator::Addition,
        });

        let result = split_expression(&primitives);
        assert_eq!(result, expect);
    }
}
