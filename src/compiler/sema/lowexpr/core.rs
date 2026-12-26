use super::*;

#[derive(Debug, Clone)]
pub enum LowExpr {
    Number {
        value: f64,
    },

    Bool {
        value: bool,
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
    pub unit: Units,
    pub tag: TypeTags,
}

impl Lower {
    pub fn from(expr: LowExpr, unit: Units, tag: TypeTags) -> Lower {
        Lower { expr, unit, tag }
    }
}
