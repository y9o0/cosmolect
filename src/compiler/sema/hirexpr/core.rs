use super::*;

#[derive(Debug)]
pub enum HirExpr {
    Number(f64),

    Binary {
        lhs: Box<HirExpr>,
        op: TokenType,
        rhs: Box<HirExpr>,
    },

    Unary {
        op: TokenType,
        rhs: Box<HirExpr>,
    },

    Groping(Box<HirExpr>),

    Abs(Box<HirExpr>),
}

impl HirExpr {
    pub fn to_lower_expr(self) -> CosmoResult<LowExpr> {
        match self {
            Self::Binary { lhs, op, rhs } => {
                let lhs = lhs.to_lower_expr()?;
                let rhs = rhs.to_lower_expr()?;

                Ok(LowExpr::Binary {
                    lhs: Box::new(lhs),
                    op,
                    rhs: Box::new(rhs),
                })
            }

            Self::Number(n) => Ok(LowExpr::Number(n)),

            Self::Groping(x) => Ok(LowExpr::Groping(Box::new(x.to_lower_expr()?))),

            Self::Unary { op, rhs } => Ok(LowExpr::Unary {
                op,
                rhs: Box::new(rhs.to_lower_expr()?),
            }),

            Self::Abs(x) => Ok(LowExpr::Abs(Box::new(x.to_lower_expr()?))),
        }
    }
}
