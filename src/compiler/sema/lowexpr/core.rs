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

pub struct Lower {
    pub expr: LowExpr,
    pub dim: Option<Dimensions>,
}

impl Lower {
    pub fn from(expr: LowExpr, dim: Option<Dimensions>) -> Lower {
        Lower { expr, dim }
    }
}
