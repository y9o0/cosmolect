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
            HirStmt::Print(x) => Ok(LowStmt::Print(self.to_lower_expr(x)?)),

            HirStmt::Def {
                name,
                expr,
                dimension,
            } => {
                let low_expr = self.to_lower_expr(expr)?;

                if self.tracker.var.gv_table.contains_key(&name) {
                    return Err(Hir(HirExprErr::AlreadyExists { name }));
                }

                self.tracker
                    .var
                    .gv_table
                    .insert(name, self.tracker.var.counter);

                if let Some(uom) = dimension {
                    self.tracker.var.uom.insert(self.tracker.var.counter, uom);
                }

                self.tracker.var.counter += 1;

                Ok(LowStmt::Def(low_expr))
            }
        }
    }
}
