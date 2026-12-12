use crate::compiler::uom::{combinations::mul_comb, rules::compression_rules};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dimensions {
    Mass,
    Speed,
    Momentum,
}

pub fn rules(v1: Value, op: TokenType, v2: Value) -> Option<Warnings> {
    match op {
        TokenType::Plus => add_rules(v1, v2),
        TokenType::Minus => subtract_rules(v1, v2),
        x if x.is_comp() => compression_rules(v1, &op, v2),

        _ => None,
    }
}

pub fn combine(v1: Dimensions, op: TokenType, v2: Dimensions) -> Option<Dimensions> {
    match op {
        TokenType::Asterisk => mul_comb(v1, v2),
        _ => None,
    }
}
