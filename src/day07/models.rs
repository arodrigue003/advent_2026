#[derive(Debug, Eq, PartialEq)]
pub enum Instruction {
    At(i32, i32),
    Offset(i32, i32, String),
    Between(String, String),
}
