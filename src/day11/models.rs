#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Operator {
    Addition,
    Substraction,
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
    pub condition: Option<Comparison>,
}

impl Operation {
    pub fn evaluate(&self, acc: i64) -> i64 {
        if let Some(condition) = &self.condition && !condition.evaluate(acc) {
            return acc
        }

        let left = self.left.get_value(acc);
        let right = self.right.get_value(acc);
        match self.operator {
            Operator::Addition => left + right,
            Operator::Substraction => left - right,
        }
    }
}