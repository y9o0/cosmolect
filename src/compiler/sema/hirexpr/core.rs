use super::*;

#[derive(Debug, Clone, PartialEq)]
pub enum HirExpr {
    Number {
        value: f64,
        units: Units,
        tag: TypeTags,
    },

    Binary {
        lhs: Box<HirExpr>,
        op: TokenType,
        rhs: Box<HirExpr>,
        tag: TypeTags,
    },

    Unary {
        op: TokenType,
        rhs: Box<HirExpr>,
        tag: TypeTags,
    },

    Groping {
        expr: Box<HirExpr>,
    },

    Abs {
        expr: Box<HirExpr>,
    },

    PostFix {
        expr: Box<HirExpr>,
        op: TokenType,
        tag: TypeTags,
    },

    Ggv {
        name: String,
    },

    As {
        lhs: Box<HirExpr>,
        units: Units,
        tag: TypeTags,
    },
}

impl Parser {
    pub fn to_lower_expr(&mut self, hir: HirExpr) -> CosmoResult<Lower> {
        match hir {
            HirExpr::Binary { lhs, op, rhs, tag } => {
                let l_lhs = self.to_lower_expr(*lhs)?;
                let l_rhs = self.to_lower_expr(*rhs.clone())?;

                let mut units = Units::none();
                units.value = Self::compute_bop(l_lhs.unit.value, op, l_rhs.unit.value);
                if !l_lhs.unit.unit.is_unitless() || !l_rhs.unit.unit.is_unitless() {
                    units = self.operate_infix(l_lhs.unit, &op, l_rhs.unit)?;
                }

                let lexpr = LowExpr::Binary {
                    lhs: Box::new(l_lhs.expr),
                    op,
                    rhs: Box::new(l_rhs.expr),
                };

                if l_lhs.tag != l_rhs.tag {
                    return Err(CosmoErr::Hir(HirErr::Incompatible {
                        v1: l_lhs.tag.to_string(),
                        v2: l_rhs.tag.to_string(),
                    }));
                }

                Ok(Lower::from(lexpr, units, tag))
            }

            HirExpr::Number {
                mut value,
                units,
                tag,
            } => {
                let mut unit = Units::none();

                if !units.unit.is_unitless() {
                    unit = Units::from(units.unit, units.scale, Some(value));
                }

                unit.value = Some(value);
                value = value * units.scale;

                Ok(Lower {
                    expr: LowExpr::Number { value },
                    unit,
                    tag,
                })
            }

            HirExpr::Groping { expr } => {
                let le = self.to_lower_expr(*expr)?;

                let lexpr = LowExpr::Groping(Box::new(le.expr));

                Ok(Lower::from(lexpr, le.unit, le.tag))
            }

            HirExpr::Unary { op, rhs, tag } => {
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

                Ok(Lower::from(lexpr, le.unit, tag))
            }

            HirExpr::Abs { expr } => {
                let le = self.to_lower_expr(*expr)?;

                let lexpr = LowExpr::Abs(Box::new(le.expr));

                Ok(Lower::from(lexpr, le.unit, le.tag))
            }

            HirExpr::Ggv { name } => {
                if self.tracker.consts.consts_table.contains_key(&name) {
                    let Some((_, index)) = self
                        .tracker
                        .consts
                        .consts_table
                        .iter()
                        .find(|x| *x.0 == name)
                    else {
                        return Err(CosmoErr::Hir(HirErr::NotFound {
                            message: "Couldn't find the index of the constant!".to_string(),
                        }));
                    };

                    let Some((units, tag, expr)) = self.tracker.consts.const_contant.get(*index)
                    else {
                        return Err(CosmoErr::Hir(HirErr::NotFound {
                            message: "Couldn't find the contant of the constant".to_string(),
                        }));
                    };

                    return Ok(Lower::from(expr.clone(), *units, *tag));
                }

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

                let Some(tag) = self.tracker.var.tags.get(*index) else {
                    return Err(CosmoErr::Hir(HirErr::NotFound {
                        message: "expected a tag, but found none!".to_string(),
                    }));
                };

                Ok(Lower::from(LowExpr::Ggv(*index), units, *tag))
            }

            HirExpr::PostFix { expr, op, tag } => {
                let le = self.to_lower_expr(*expr)?;

                let lexpr = LowExpr::PostFix {
                    expr: Box::new(le.expr),
                    op,
                };

                Ok(Lower {
                    expr: lexpr,
                    unit: le.unit,
                    tag,
                })
            }

            HirExpr::As { lhs, units, tag } => {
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
                    tag,
                })
            }
        }
    }

    pub fn compute_bop(lhs: Option<f64>, op: TokenType, rhs: Option<f64>) -> Option<f64> {
        if let (Some(v1), Some(v2)) = (lhs, rhs) {
            let result = match op {
                TokenType::Plus => v1 + v2,
                TokenType::Minus => v1 - v2,
                TokenType::Slash => v1 / v2,
                TokenType::Asterisk => v1 * v2,
                TokenType::Caret => v1.powf(v2),
                _ => return None,
            };

            return Some(result);
        }

        None
    }
}
