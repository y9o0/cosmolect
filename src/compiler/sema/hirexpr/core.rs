use super::*;

use crate::warning::Value as Wvalue;

#[derive(Debug)]
pub enum HirExpr {
    Number {
        value: f64,
        unit: Option<Units>,
    },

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
    pub fn to_lower_expr(&mut self, hir: HirExpr) -> CosmoResult<Lower> {
        match hir {
            HirExpr::Binary { lhs, op, rhs } => {
                let mut unit: Option<Units> = None;
                if let (Some(n1), Some(n2)) =
                    (Self::get_nu_from_expr(&lhs), Self::get_nu_from_expr(&rhs))
                {
                    unit = Some(operations(self.pointers.current.line as usize, n1, op, n2)?);
                }

                let l_lhs = self.to_lower_expr(*lhs)?;
                let l_rhs = self.to_lower_expr(*rhs)?;

                if let (Some(v1), Some(v2)) = (
                    Self::get_index_from_var(&l_lhs.expr),
                    Self::get_index_from_var(&l_rhs.expr),
                ) {
                    if let ((Some(lhs_dim), Some(rhs_dim)), (Some(lhs_name), Some(rhs_name))) = (
                        (
                            self.tracker.var.dimensions.get(v1),
                            self.tracker.var.dimensions.get(v2),
                        ),
                        (
                            self.tracker.var.gv_table.iter().find(|s| *s.1 == v1),
                            self.tracker.var.gv_table.iter().find(|s| *s.1 == v2),
                        ),
                    ) {
                        let v1 = Wvalue::from((lhs_name.0.to_string(), *lhs_dim));
                        let v2 = Wvalue::from((rhs_name.0.to_string(), *rhs_dim));

                        if let Some(x) = rules(v1, op, v2) {
                            self.warnings.push(x);
                        }
                    }
                }

                let mut dim: Option<Dimensions> = None;
                if let (Some(v1), Some(v2)) = (l_lhs.dim, l_rhs.dim) {
                    dim = combine(v1, op, v2)
                }

                let lexpr = LowExpr::Binary {
                    lhs: Box::new(l_lhs.expr),
                    op,
                    rhs: Box::new(l_rhs.expr),
                };

                Ok(Lower::from(lexpr, dim, unit))
            }

            HirExpr::Number { value, unit } => {
                let mut dim: Option<Dimensions> = None;
                let mut uni: Option<Units> = None;

                if let Some(unit) = unit {
                    dim = Some(unit.to_dim(&self.pointers.current)?);
                    uni = Some(unit)
                }

                Ok(Lower {
                    expr: LowExpr::Number { value },
                    dim,
                    uni,
                })
            }

            HirExpr::Groping(x) => {
                let le = self.to_lower_expr(*x)?;

                let lexpr = LowExpr::Groping(Box::new(le.expr));

                Ok(Lower::from(lexpr, le.dim, le.uni))
            }

            HirExpr::Unary { op, rhs } => {
                let le = self.to_lower_expr(*rhs)?;

                let lexpr = LowExpr::Unary {
                    op,
                    rhs: Box::new(le.expr),
                };

                Ok(Lower::from(lexpr, le.dim, le.uni))
            }

            HirExpr::Abs(x) => {
                let le = self.to_lower_expr(*x)?;

                let lexpr = LowExpr::Abs(Box::new(le.expr));

                Ok(Lower::from(lexpr, le.dim, le.uni))
            }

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

                let dim = self.tracker.var.dimensions.get(*index);

                Ok(Lower::from(LowExpr::Ggv(*index), dim.map(|x| *x), None))
            }

            HirExpr::PostFix { expr, op } => {
                let le = self.to_lower_expr(*expr)?;

                Ok(Lower {
                    expr: LowExpr::PostFix {
                        expr: Box::new(le.expr),
                        op,
                    },
                    dim: le.dim,
                    uni: le.uni,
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

    fn get_nu_from_expr(hir: &HirExpr) -> Option<NumberUnit> {
        let HirExpr::Number { value, unit } = hir else {
            return None;
        };

        let Some(unit) = *unit else {
            return None;
        };

        Some(NumberUnit::from((*value, unit)))
    }
}
