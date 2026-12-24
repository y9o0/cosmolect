use super::*;

pub fn binary(lhs: HirExpr, op: TokenType, rhs: HirExpr) -> HirExpr {
    let mut tag = TypeTags::Number;
    if op.is_comp() {
        tag = TypeTags::Bool;
    }

    HirExpr::Binary {
        lhs: Box::new(lhs),
        op,
        rhs: Box::new(rhs),
        tag,
    }
}

pub fn unary(rhs: HirExpr, op: TokenType) -> HirExpr {
    HirExpr::Unary {
        op,
        rhs: Box::new(rhs),
        tag: TypeTags::Number,
    }
}

pub fn postfix(lhs: HirExpr, op: TokenType) -> HirExpr {
    HirExpr::PostFix {
        expr: Box::new(lhs),
        op,
        tag: TypeTags::Number,
    }
}
