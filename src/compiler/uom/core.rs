use crate::compiler::uom::rules::compression_rules;

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dimensions {
    Mass,
    Speed,
}

pub fn rules(v1: Dimensions, op: TokenType, v2: Dimensions) -> CosmoResult<()> {
    match op {
        TokenType::Plus => add_rules(&v1, &v2)?,
        TokenType::Minus => subtract_rules(&v1, &v2)?,
        x if x.is_comp() => compression_rules(&v1, &op, &v2)?,

        _ => return Err(CosmoErr::Hir(HirErr::BadToken { token: op })),
    }

    Ok(())
}
