use super::*;

pub fn binary(lhs: HirExpr, op: TokenType, rhs: HirExpr) -> HirExpr {
    HirExpr::Binary {
        lhs: Box::new(lhs),
        op,
        rhs: Box::new(rhs),
    }
}

pub fn unary(rhs: HirExpr, op: TokenType) -> HirExpr {
    HirExpr::Unary {
        op,
        rhs: Box::new(rhs),
    }
}
