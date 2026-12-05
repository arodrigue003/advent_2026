use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Bksp,
}

impl Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(a) => write!(f, "[{a}]"),
            Button::Multiply(a) => write!(f, "[*{a}]"),
            Button::Divide(a) => write!(f, "[/{a}]"),
            Button::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Button::Octal => write!(f, "[oct]"),
            Button::Bksp => write!(f, "[bksp]"),
        }
    }
}

impl Button {
    pub fn apply_button(&self, value: u32) -> u32 {
        match self {
            Button::Append(a) => apply_append(value, *a),
            Button::Multiply(a) => apply_multiply(value, *a),
            Button::Divide(a) => apply_divide(value, *a),
            Button::Replace(a, b) => apply_replace(value, *a, *b),
            Button::Octal => apply_octal(value),
            Button::Bksp => apply_bksp(value),
        }
    }
}

#[inline(always)]
fn apply_append(value: u32, op: u32) -> u32 {
    value * 10 + op
}

#[inline(always)]
fn apply_multiply(value: u32, op: u32) -> u32 {
    value * op
}

#[inline(always)]
pub fn apply_divide(value: u32, op: u32) -> u32 {
    // If you are reading this you should check the llvm generated assembly and have fun
    // https://godbolt.org/z/f6eTzK46E
    match op {
        1 => value,
        2 => value / 2,
        3 => value / 3,
        4 => value / 4,
        5 => value / 5,
        6 => value / 6,
        7 => value / 7,
        8 => value / 8,
        9 => value / 9,
        _ => unsafe { std::hint::unreachable_unchecked() },
    }
}

#[inline(always)]
fn apply_replace(mut value: u32, a: u32, b: u32) -> u32 {
    if value == 0 {
        return if a == 0 { b } else { value };
    }

    let mut result = 0;
    let mut place = 1;

    while value > 0 {
        let digit = value % 10;
        result += (if digit == a { b } else { digit }) * place;
        value /= 10;
        place *= 10;
    }

    result
}

#[inline(always)]
fn apply_octal(mut value: u32) -> u32 {
    let mut result = 0;
    let mut place = 1;

    while value > 0 {
        result += (value % 8) * place;
        value /= 8;
        place *= 10;
    }

    result
}

#[inline(always)]
fn apply_bksp(value: u32) -> u32 {
    value / 10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_append() {
        assert_eq!(apply_append(0, 4), 4);
        assert_eq!(apply_append(2, 4), 24);
    }

    #[test]
    fn test_apply_multiply() {
        assert_eq!(apply_multiply(0, 11), 0);
        assert_eq!(apply_multiply(123, 11), 1353);
    }

    #[test]
    fn test_apply_divide() {
        assert_eq!(apply_divide(118, 7), 16);
        assert_eq!(apply_divide(16, 7), 2);
        assert_eq!(apply_divide(6, 7), 0);
    }

    #[test]
    fn test_apply_replace() {
        assert_eq!(apply_replace(101, 1, 8), 808);
        assert_eq!(apply_replace(234, 3, 4), 244);
        assert_eq!(apply_replace(1, 1, 9), 9);
        assert_eq!(apply_replace(0, 1, 9), 0);
        assert_eq!(apply_replace(128, 3, 9), 128);
    }

    #[test]
    fn test_apply_octal() {
        assert_eq!(apply_octal(123), 173);
        assert_eq!(apply_octal(173), 255);
        assert_eq!(apply_octal(255), 377);
        assert_eq!(apply_octal(9999), 23_417);
    }

    #[test]
    fn test_apply_bksp() {
        assert_eq!(apply_bksp(26), 2);
        assert_eq!(apply_bksp(2), 0);
        assert_eq!(apply_bksp(0), 0);
    }
}
