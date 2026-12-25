use crate::error::CosmoErr::Hir;

use super::*;

pub enum HirStmt {
    Print(HirExpr),

    Let {
        name: String,
        expr: HirExpr,
        units: Units,
    },

    Const {
        name: String,
        expr: HirExpr,
        units: Units,
    },
}

impl Parser {
    pub fn to_lower_stmt(&mut self, hir: HirStmt) -> CosmoResult<LowStmt> {
        match hir {
            HirStmt::Print(x) => Ok(LowStmt::Print(self.to_lower_expr(x)?.expr)),

            HirStmt::Let { name, expr, units } => {
                let low_expr = self.to_lower_expr(expr)?;

                if self.tracker.var.gv_table.contains_key(&name) {
                    return Err(Hir(HirErr::AlreadyExists { name }));
                }

                self.tracker
                    .var
                    .gv_table
                    .insert(name, self.tracker.var.counter);

                let unit: Units;
                if !units.unit.is_unitless() {
                    unit = units;

                    if units.unit != low_expr.unit.unit || units.scale != low_expr.unit.scale {
                        return Err(Parse(ParseErr::Unexpected {
                            at: self.pointers.current.line as usize,
                            message: format!(
                                "Expected '{}' but found '{}'",
                                from_unit(units),
                                from_unit(low_expr.unit)
                            ),
                        }));
                    }
                } else {
                    unit = low_expr.unit;
                }

                self.tracker
                    .var
                    .units
                    .insert(self.tracker.var.counter, unit);

                self.tracker
                    .var
                    .tags
                    .insert(self.tracker.var.counter, low_expr.tag);

                self.tracker.var.counter += 1;

                Ok(LowStmt::Let(low_expr.expr))
            }

            HirStmt::Const { name, expr, units } => {
                let low_expr = self.to_lower_expr(expr)?;

                if self.tracker.consts.consts_table.contains_key(&name) {
                    return Err(Hir(HirErr::AlreadyExists { name }));
                }

                let unit: Units;
                if !units.unit.is_unitless() {
                    unit = units;

                    if units.unit != low_expr.unit.unit || units.scale != low_expr.unit.scale {
                        return Err(Parse(ParseErr::Unexpected {
                            at: self.pointers.current.line as usize,
                            message: format!(
                                "Expected '{}' but found '{}'",
                                from_unit(units),
                                from_unit(low_expr.unit)
                            ),
                        }));
                    }
                } else {
                    unit = low_expr.unit;
                }

                self.tracker
                    .consts
                    .consts_table
                    .insert(name, self.tracker.consts.counter);

                self.tracker.consts.const_contant.insert(
                    self.tracker.consts.counter,
                    (unit, low_expr.tag, low_expr.expr),
                );

                self.tracker.consts.counter += 1;

                return Ok(LowStmt::Noth);
            }
        }
    }
}
