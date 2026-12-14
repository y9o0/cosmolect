use crate::error::CosmoErr::Hir;

use super::*;

pub enum HirStmt {
    Print(HirExpr),

    Def {
        name: String,
        expr: HirExpr,
        dimension: Option<Dimensions>,
        unit: Option<Units>,
    },
}

impl Parser {
    pub fn to_lower_stmt(&mut self, hir: HirStmt) -> CosmoResult<LowStmt> {
        match hir {
            HirStmt::Print(x) => Ok(LowStmt::Print(self.to_lower_expr(x)?.expr)),

            HirStmt::Def {
                name,
                expr,
                dimension,
                unit,
            } => {
                let low_expr = self.to_lower_expr(expr)?;

                if self.tracker.var.gv_table.contains_key(&name) {
                    return Err(Hir(HirErr::AlreadyExists { name }));
                }

                self.tracker
                    .var
                    .gv_table
                    .insert(name.clone(), self.tracker.var.counter);

                if let Some(x) = dimension {
                    self.tracker
                        .var
                        .uom
                        .insert(self.tracker.var.counter, (x, unit));
                } else if let Some(x) = low_expr.dim {
                    self.tracker
                        .var
                        .uom
                        .insert(self.tracker.var.counter, (x, low_expr.uni));
                }

                if let (Some(x), Some(y)) = (dimension, low_expr.dim) {
                    if x != y {
                        return Err(Hir(HirErr::Expected {
                            message: format!(
                                "The variable '{}' expectes '{:?}' but found '{:?}'",
                                name, x, y
                            ),
                        }));
                    }
                }

                if let (Some(x), Some(y)) = (unit, low_expr.uni) {
                    if x != y {
                        return Err(Hir(HirErr::Expected {
                            message: format!(
                                "The variable '{}' expectes '{:?}' but found '{:?}'",
                                name, x, y
                            ),
                        }));
                    }
                }

                self.tracker.var.counter += 1;

                Ok(LowStmt::Def(low_expr.expr))
            }
        }
    }
}
