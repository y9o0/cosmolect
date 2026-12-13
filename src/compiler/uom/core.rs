use crate::{
    compiler::uom::{combinations::mul_comb, operations::div_units, rules::compression_rules},
    error::CosmoErr::Hir,
};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dimensions {
    Mass,
    Speed,
    Momentum,
    Time,
    Length,
}

#[derive(Debug, Clone, Copy)]
pub enum Units {
    Speed(SpeedUnits),
    Time(TimeUnits),
    Length(LengthUnits),
}

#[derive(Debug, Clone, Copy)]
pub enum SpeedUnits {
    CMpS,
}

#[derive(Debug, Clone, Copy)]
pub enum TimeUnits {
    Sec,
}

#[derive(Debug, Clone, Copy)]
pub enum LengthUnits {
    Cm,
}

impl Units {
    pub fn to_dim(&self, token: &Token) -> CosmoResult<Dimensions> {
        match self {
            Self::Speed(_) => Ok(Dimensions::Speed),
            Self::Time(_) => Ok(Dimensions::Time),
            Self::Length(_) => Ok(Dimensions::Length),

            #[allow(warnings)]
            _ => {
                return Err(CosmoErr::Hir(HirErr::BadToken {
                    at: token.line as usize,
                    token: token.token_type,
                }));
            }
        }
    }
}

impl Token {
    pub fn to_unit(&self) -> CosmoResult<Units> {
        match self.token_type {
            TokenType::CMpS => Ok(Units::Speed(SpeedUnits::CMpS)),
            TokenType::Cm => Ok(Units::Length(LengthUnits::Cm)),
            TokenType::Sec => Ok(Units::Time(TimeUnits::Sec)),

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.line as usize,
                    token: self.token_type,
                }));
            }
        }
    }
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

pub fn combine_units(
    line: usize,
    uni1: TokenType,
    op: TokenType,
    uni2: TokenType,
) -> CosmoResult<TokenType> {
    match (uni1, op, uni2) {
        (TokenType::Cm, TokenType::Slash, TokenType::Sec) => Ok(TokenType::CMpS),
        _ => Err(Parse(ParseErr::Unexpected {
            at: line,

            message: format!(
                "the combination '{:?} {:?} {:?}' is unrecognizable",
                uni1, op, uni2
            ),
        })),
    }
}

pub type NumberUnit = (f64, Units);

pub fn operations(
    line: usize,
    n1: NumberUnit,
    op: TokenType,
    n2: NumberUnit,
) -> CosmoResult<Units> {
    match op {
        TokenType::Slash => div_units(line, n1, n2),

        _ => Err(Hir(HirErr::BadToken {
            at: line,
            token: op,
        })),
    }
}
