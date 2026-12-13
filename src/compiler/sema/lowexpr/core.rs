use super::*;

pub enum LowExpr {
    Number {
        value: f64,
    },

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
    pub uni: Option<Units>,
}

impl Lower {
    pub fn from(expr: LowExpr, dim: Option<Dimensions>, uni: Option<Units>) -> Lower {
        Lower { expr, dim, uni }
    }
}
