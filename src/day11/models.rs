#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Operator {
    Addition,
    Substraction,
}

impl Operator {
    pub fn neg(&self) -> Self {
        match self {
            Operator::Addition => Operator::Substraction,
            Operator::Substraction => Operator::Addition,
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ComparisonOperator {
    Superior,
    Inferior,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Operand {
    Constant(i64),
    Acc,
}

impl Operand {
    pub fn get_value(&self, acc: i64) -> i64 {
        match self {
            Operand::Constant(value) => *value,
            Operand::Acc => acc,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Comparison {
    pub left: Operand,
    pub comparison_operator: ComparisonOperator,
    pub right: Operand,
}

impl Comparison {
    pub fn evaluate(&self, acc: i64) -> bool {
        let left = self.left.get_value(acc);
        let right = self.right.get_value(acc);
        match self.comparison_operator {
            ComparisonOperator::Superior => left > right,
            ComparisonOperator::Inferior => left < right,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Operation {
    pub left: Operand,
    pub operator: Operator,
    pub right: Operand,
}

impl Operation {
    #[inline(always)]
    fn evaluate_inner(&self, left: i64, operator: Operator, right: i64) -> i64 {
        match operator {
            Operator::Addition => left + right,
            Operator::Substraction => left - right,
        }
    }

    pub fn evaluate(&self, acc: i64) -> i64 {
        let left = self.left.get_value(acc);
        let right = self.right.get_value(acc);
        self.evaluate_inner(left, self.operator, right)
    }

    pub fn evaluate_backward(&self, target: i64) -> i64 {
        // Resolution:
        // target = acc operator constant => acc = target neg(operator) constant
        // target = constant + acc => acc = target - constant
        // target = constant - acc => acc = constant - target
        match self {
            Self {
                left: Operand::Acc,
                operator,
                right: Operand::Constant(right),
            } => self.evaluate_inner(target, operator.neg(), *right),
            Self {
                left: Operand::Constant(left),
                operator: Operator::Addition,
                right: Operand::Acc,
            } => target - *left,
            Self {
                left: Operand::Constant(left),
                operator: Operator::Substraction,
                right: Operand::Acc,
            } => *left - target,
            _ => unimplemented!("We do not support this kind of operation"),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Instruction {
    pub operation: Operation,
    pub condition: Option<Comparison>,
}

impl Instruction {
    pub fn evaluate(&self, acc: i64) -> i64 {
        if let Some(condition) = &self.condition {
            if !condition.evaluate(acc) {
                return acc;
            }
        }

        self.operation.evaluate(acc)
    }

    pub fn evaluate_backward(&self, target: i64) -> impl Iterator<Item = i64> {
        // First compute the acc value that lead to target
        let acc = self.operation.evaluate_backward(target);

        let (first, second) = if let Some(condition) = &self.condition {
            // See if this value passed the condition
            let first = if condition.evaluate(acc) {
                Some(acc)
            } else {
                None
            };

            // The second one can be used if target did not pass the condition
            let second = if !condition.evaluate(target) {
                Some(target)
            } else {
                None
            };

            (first, second)
        } else {
            // No condition, we now the computed acc is what we get
            (Some(acc), None)
        };

        first.into_iter().chain(second)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_operation_backward() {
        assert_eq!(
            Operation {
                left: Operand::Acc,
                operator: Operator::Addition,
                right: Operand::Constant(-359)
            }
            .evaluate_backward(2026),
            2385
        );
        assert_eq!(
            Operation {
                left: Operand::Constant(1538),
                operator: Operator::Substraction,
                right: Operand::Acc
            }
            .evaluate_backward(2026),
            -488
        );
        assert_eq!(
            Operation {
                left: Operand::Constant(1538),
                operator: Operator::Addition,
                right: Operand::Acc
            }
            .evaluate_backward(2026),
            488
        );
    }

    #[test]
    fn test_evaluate_instruction_backward() {
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Acc,
                operator: Operator::Addition,
                right: Operand::Constant(-359),
            },
            condition: None,
        };
        assert_eq!(
            instruction.evaluate_backward(2026).collect::<Vec<_>>(),
            vec![2385]
        );
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Constant(4769),
                operator: Operator::Substraction,
                right: Operand::Acc,
            },
            condition: Some(
                Comparison {
                    left: Operand::Acc,
                    comparison_operator: ComparisonOperator::Inferior,
                    right: Operand::Constant(2385)
                }
            ),
        };
        assert_eq!(
            instruction.evaluate_backward(2385).collect::<Vec<_>>(),
            vec![2384, 2385]
        );
    }
}
