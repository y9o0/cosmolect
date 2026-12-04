use super::*;

pub enum LowExpr {
    Number(f64),

    Binary {
        lhs: Box<LowExpr>,
        op: TokenType,
        rhs: Box<LowExpr>,
    },

    Groping(Box<LowExpr>),

    Unary {
        op: TokenType,
        rhs: Box<LowExpr>,
    },

    Abs(Box<LowExpr>),

    Ggv(usize),

    PostFix {
        expr: Box<LowExpr>,
        op: TokenType,
    },
}
