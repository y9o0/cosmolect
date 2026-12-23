use super::*;

#[derive(Debug, Clone, PartialEq)]
pub enum HirExpr {
    Number {
        value: f64,
        units: Units,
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

    As {
        lhs: Box<HirExpr>,
        units: Units,
    },
}

impl Parser {
    pub fn to_lower_expr(&mut self, hir: HirExpr) -> CosmoResult<Lower> {
        match hir {
            HirExpr::Binary { lhs, op, rhs } => {
                let l_lhs = self.to_lower_expr(*lhs)?;
                let l_rhs = self.to_lower_expr(*rhs.clone())?;

                let mut units = Units::none();
                if !l_lhs.unit.unit.is_unitless() || !l_rhs.unit.unit.is_unitless() {
                    units = self.operate_infix(l_lhs.unit, &op, l_rhs.unit)?;
                }

                let lexpr = LowExpr::Binary {
                    lhs: Box::new(l_lhs.expr),
                    op,
                    rhs: Box::new(l_rhs.expr),
                };

                Ok(Lower::from(lexpr, units))
            }

            HirExpr::Number { mut value, units } => {
                let mut unit = Units::none();

                if !units.unit.is_unitless() {
                    unit = Units::from(units.unit, units.scale, Some(value));
                }

                unit.value = Some(value);

                value = value * units.scale;

                Ok(Lower {
                    expr: LowExpr::Number { value },
                    unit,
                })
            }

            HirExpr::Groping(x) => {
                let le = self.to_lower_expr(*x)?;

                let lexpr = LowExpr::Groping(Box::new(le.expr));

                Ok(Lower::from(lexpr, le.unit))
            }

            HirExpr::Unary { op, rhs } => {
                let mut le = self.to_lower_expr(*rhs)?;

                let lexpr = LowExpr::Unary {
                    op,
                    rhs: Box::new(le.expr),
                };

                match op {
                    TokenType::Minus => le.unit = -le.unit,

                    _ => {
                        return Err(CosmoErr::Hir(HirErr::BadToken {
                            at: self.pointers.current.line as usize,
                            token: op,
                        }));
                    }
                }

                Ok(Lower::from(lexpr, le.unit))
            }

            HirExpr::Abs(x) => {
                let le = self.to_lower_expr(*x)?;

                let lexpr = LowExpr::Abs(Box::new(le.expr));

                Ok(Lower::from(lexpr, le.unit))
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

                let uni = self.tracker.var.units.get(*index);

                let mut units = Units::none();
                if let Some(uni) = uni.map(|u| *u) {
                    units = uni
                }

                Ok(Lower::from(LowExpr::Ggv(*index), units))
            }

            HirExpr::PostFix { expr, op } => {
                let le = self.to_lower_expr(*expr)?;

                let lexpr = LowExpr::PostFix {
                    expr: Box::new(le.expr),
                    op,
                };

                Ok(Lower {
                    expr: lexpr,
                    unit: le.unit,
                })
            }

            HirExpr::As { lhs, units } => {
                let lhs = self.to_lower_expr(*lhs)?;

                let lexpr = LowExpr::Binary {
                    lhs: Box::new(lhs.expr),
                    op: TokenType::Slash,
                    rhs: Box::new(LowExpr::Number { value: units.scale }),
                };

                if lhs.unit.unit != units.unit {
                    return Err(CosmoErr::Hir(HirErr::Illegal {
                        message: format!(
                            "can not convert '{}' to '{}'",
                            from_unit(lhs.unit),
                            from_unit(units),
                        ),
                        line: self.pointers.current.line as usize,
                    }));
                }

                Ok(Lower {
                    expr: lexpr,
                    unit: units,
                })
            }
        }
    }
}
