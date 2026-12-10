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

    PostFix {
        expr: Box<HirExpr>,
        op: TokenType,
    },

    Ggv(String),
}

impl Parser {
    pub fn to_lower_expr(&mut self, hir: HirExpr) -> CosmoResult<LowExpr> {
        match hir {
            HirExpr::Binary { lhs, op, rhs } => {
                let lhs = self.to_lower_expr(*lhs)?;
                let rhs = self.to_lower_expr(*rhs)?;

                if let (Some(v1), Some(v2)) = (
                    Self::get_index_from_var(&lhs),
                    Self::get_index_from_var(&rhs),
                ) {
                    if let (Some(lhs_dim), Some(rhs_dim)) = (
                        self.tracker.var.dimensions.get(v1),
                        self.tracker.var.dimensions.get(v2),
                    ) {
                        rules(*lhs_dim, op, *rhs_dim)?;
                    }
                }

                Ok(LowExpr::Binary {
                    lhs: Box::new(lhs),
                    op,
                    rhs: Box::new(rhs),
                })
            }

            HirExpr::Number(n) => Ok(LowExpr::Number(n)),

            HirExpr::Groping(x) => Ok(LowExpr::Groping(Box::new(self.to_lower_expr(*x)?))),

            HirExpr::Unary { op, rhs } => Ok(LowExpr::Unary {
                op,
                rhs: Box::new(self.to_lower_expr(*rhs)?),
            }),

            HirExpr::Abs(x) => Ok(LowExpr::Abs(Box::new(self.to_lower_expr(*x)?))),

            HirExpr::Ggv(name) => {
                if !self.tracker.var.gv_table.contains_key(&name) {
                    return Err(CosmoErr::Hir(HirErr::NotFound {
                        message: format!("the variable name '{}' does not exist", name),
                    }));
                }

                let index = self
                    .tracker
                    .var
                    .gv_table
                    .get(&name)
                    .expect("Expected an index, but found None!");

                Ok(LowExpr::Ggv(*index))
            }

            HirExpr::PostFix { expr, op } => {
                let le = self.to_lower_expr(*expr)?;

                Ok(LowExpr::PostFix {
                    expr: Box::new(le),
                    op,
                })
            }
        }
    }

    fn get_index_from_var(low_expr: &LowExpr) -> Option<usize> {
        match low_expr {
            LowExpr::Ggv(x) => Some(*x),
            _ => None,
        }
    }
}
