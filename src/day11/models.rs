use std::ops::{RangeBounds, RangeInclusive};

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

impl ComparisonOperator {
    pub fn neg(&self) -> Self {
        match self {
            ComparisonOperator::Superior => ComparisonOperator::Inferior,
            ComparisonOperator::Inferior => ComparisonOperator::Superior,
        }
    }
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

    /// Get a normalized cutoff to simplify latter operations
    /// the normalized cutoff is always of the form `acc ComparisonOperator constant`
    pub fn get_cutoff(&self) -> (ComparisonOperator, i64) {
        match self {
            Self {
                left: Operand::Acc,
                comparison_operator,
                right: Operand::Constant(right),
            } => (*comparison_operator, *right),
            Self {
                left: Operand::Constant(left),
                comparison_operator,
                right: Operand::Acc,
            } => (comparison_operator.neg(), *left),
            _ => unreachable!(),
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
        if let Some(condition) = &self.condition
            && !condition.evaluate(acc) {
                return acc;
            }

        self.operation.evaluate(acc)
    }

    pub fn evaluate_backward(
        &self,
        target: RangeInclusive<i64>,
    ) -> impl Iterator<Item = RangeInclusive<i64>> {
        // Compute the acc range for the target, ignore condition first
        let acc_start = self.operation.evaluate_backward(*target.start());
        let acc_end = self.operation.evaluate_backward(*target.end());
        let acc = if acc_start < acc_end {
            acc_start..=acc_end
        } else {
            acc_end..=acc_start
        };

        let (first, second) = if let Some(condition) = &self.condition {
            // Compute the cutoff of the condition
            let (operator, cutoff) = condition.get_cutoff();

            // Handle the case where the condition pass
            let first = match operator {
                ComparisonOperator::Superior => {
                    if acc.contains(&(cutoff + 1)) {
                        Some((cutoff + 1)..=*acc.end())
                    } else if acc.start() > &cutoff {
                        Some(acc)
                    } else {
                        None
                    }
                }
                ComparisonOperator::Inferior => {
                    if acc.contains(&(cutoff - 1)) {
                        Some(*acc.start()..=(cutoff - 1))
                    } else if acc.end() < &cutoff {
                        Some(acc)
                    } else {
                        None
                    }
                }
            };

            // The condition does not pass so we can use a part of the input target directly
            let second = if target.contains(&cutoff) {
                match operator {
                    ComparisonOperator::Superior => Some(*target.start()..=cutoff),
                    ComparisonOperator::Inferior => Some(cutoff..=*target.end()),
                }
            } else {
                // We can include the entire range depending on if it is before or after the value
                if (operator == ComparisonOperator::Inferior && &cutoff <= target.start())
                    || (operator == ComparisonOperator::Superior && &cutoff >= target.end())
                {
                    Some(target)
                } else {
                    None
                }
            };

            (first, second)
        } else {
            // No condition, we now the computed range is correct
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
        // No condition: acc - 359, target 2026 => 2385
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Acc,
                operator: Operator::Addition,
                right: Operand::Constant(-359),
            },
            condition: None,
        };
        assert_eq!(
            instruction
                .evaluate_backward(2026..=2026)
                .collect::<Vec<_>>(),
            vec![2385..=2385]
        );

        // No condition: acc = 100 - acc maps 70..=80 to 20..=30
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Constant(100),
                operator: Operator::Substraction,
                right: Operand::Acc,
            },
            condition: None,
        };
        assert_eq!(
            instruction.evaluate_backward(20..=30).collect::<Vec<_>>(),
            vec![70..=80]
        );

        // Condition true: acc > 5, then acc + 10, target 16..=20 => acc in 6..=10
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Acc,
                operator: Operator::Addition,
                right: Operand::Constant(10),
            },
            condition: Some(Comparison {
                left: Operand::Acc,
                comparison_operator: ComparisonOperator::Superior,
                right: Operand::Constant(5),
            }),
        };
        assert_eq!(
            instruction.evaluate_backward(16..=20).collect::<Vec<_>>(),
            vec![6..=10]
        );

        // Condition true and false: acc = 4769 - acc if acc < 2385, target 2385
        // - condition true: acc in 2384..=2384
        // - condition false: acc = target, so 2385..=2385 (cutoff included)
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Constant(4769),
                operator: Operator::Substraction,
                right: Operand::Acc,
            },
            condition: Some(Comparison {
                left: Operand::Acc,
                comparison_operator: ComparisonOperator::Inferior,
                right: Operand::Constant(2385),
            }),
        };
        assert_eq!(
            instruction
                .evaluate_backward(2385..=2385)
                .collect::<Vec<_>>(),
            vec![2384..=2384, 2385..=2385]
        );

        // Superior false keeps the cutoff: acc > 10, then acc - 1000, target 5..=10
        // - condition true: acc in 1005..=1010
        // - condition false: acc = target, so 5..=10 (cutoff included)
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Acc,
                operator: Operator::Addition,
                right: Operand::Constant(-1000),
            },
            condition: Some(Comparison {
                left: Operand::Acc,
                comparison_operator: ComparisonOperator::Superior,
                right: Operand::Constant(10),
            }),
        };
        assert_eq!(
            instruction.evaluate_backward(5..=10).collect::<Vec<_>>(),
            vec![1005..=1010, 5..=10]
        );

        // Inferior false keeps the cutoff: acc < 10, then acc - 1000, target 10..=15
        // The inverse range is 1010..=1015, so only the condition-false
        // target range remains: 10..=15 (cutoff included).
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Acc,
                operator: Operator::Addition,
                right: Operand::Constant(-1000),
            },
            condition: Some(Comparison {
                left: Operand::Acc,
                comparison_operator: ComparisonOperator::Inferior,
                right: Operand::Constant(10),
            }),
        };
        assert_eq!(
            instruction.evaluate_backward(10..=15).collect::<Vec<_>>(),
            vec![10..=15]
        );

        // No empty ranges: acc > 10, then acc + 10, target 11..=20 is unreachable:
        // - condition true implies result >= 21
        // - condition false implies result <= 10
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Acc,
                operator: Operator::Addition,
                right: Operand::Constant(10),
            },
            condition: Some(Comparison {
                left: Operand::Acc,
                comparison_operator: ComparisonOperator::Superior,
                right: Operand::Constant(10),
            }),
        };
        assert_eq!(
            instruction.evaluate_backward(11..=20).collect::<Vec<_>>(),
            Vec::<RangeInclusive<i64>>::new()
        );

        // Cutoff inside target: identity operation, so every acc in 0..=20
        // maps to itself and is valid regardless of the condition.
        // - condition true: 11..=20
        // - condition false: 0..=10 (cutoff included)
        let instruction = Instruction {
            operation: Operation {
                left: Operand::Acc,
                operator: Operator::Addition,
                right: Operand::Constant(0),
            },
            condition: Some(Comparison {
                left: Operand::Acc,
                comparison_operator: ComparisonOperator::Superior,
                right: Operand::Constant(10),
            }),
        };
        assert_eq!(
            instruction.evaluate_backward(0..=20).collect::<Vec<_>>(),
            vec![11..=20, 0..=10]
        );
    }
}
