use crate::error::CosmoErr::Hir;

use super::*;

pub enum HirStmt {
    Print(HirExpr),

    Def {
        name: String,
        expr: HirExpr,
        dimension: Option<Dimensions>,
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
                        .dimensions
                        .insert(self.tracker.var.counter, x);
                } else if let Some(x) = low_expr.dim {
                    self.tracker
                        .var
                        .dimensions
                        .insert(self.tracker.var.counter, x);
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

                self.tracker.var.counter += 1;

                Ok(LowStmt::Def(low_expr.expr))
            }
        }
    }
}
