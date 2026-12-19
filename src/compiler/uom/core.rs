use crate::error::CosmoErr::Hir;

use super::*;

// mass, length, time
pub type Unit = (i8, i8, i8);

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Units {
    pub unit: Unit,
    pub scale: f64,
}

impl Units {
    pub fn from(unit: Unit, scale: f64) -> Self {
        Self { unit, scale }
    }

    pub fn none() -> Self {
        Self {
            unit: NONE_UNI,
            scale: 1.0,
        }
    }
}

pub const MASS_UNI: Unit = (1, 0, 0);
pub const LENGTH_UNI: Unit = (0, 1, 0);
pub const TIME_UNI: Unit = (0, 0, 1);
pub const NONE_UNI: Unit = (0, 0, 0);

impl std::ops::Mul for Units {
    type Output = Units;

    fn mul(self, rhs: Self) -> Self::Output {
        let unit = (
            self.unit.0 + rhs.unit.0,
            self.unit.1 + rhs.unit.1,
            self.unit.2 + rhs.unit.2,
        );

        Units::from(unit, self.scale * rhs.scale)
    }
}

impl std::ops::Div for Units {
    type Output = Units;

    fn div(self, rhs: Self) -> Self::Output {
        let unit = (
            self.unit.0 - rhs.unit.0,
            self.unit.1 - rhs.unit.1,
            self.unit.2 - rhs.unit.2,
        );

        Units::from(unit, self.scale / rhs.scale)
    }
}

pub fn to_unit(line: usize, identifier: &str) -> CosmoResult<(Unit, f64)> {
    let result = match identifier {
        // base unit for mass
        "g" | "grams" => (MASS_UNI, 1.0),
        "kg" | "Kilograms" => (MASS_UNI, 1000.0),

        // base unit for time
        "s" | "seconds" => (TIME_UNI, 1.0),
        "min" | "minutes" => (TIME_UNI, 60.0),
        "h" | "hours" => (TIME_UNI, 3600.0),

        "cm" | "centimeters" => (LENGTH_UNI, 0.01),
        // base unit for length
        "m" | "meters" => (LENGTH_UNI, 1.0),
        "km" | "kilometers" => (LENGTH_UNI, 1000.0),

        _ => {
            return Err(CosmoErr::Hir(HirErr::Unrecognized {
                message: format!("the identifier '{}' is unrecognized as a unit!", identifier),
                line,
            }));
        }
    };

    Ok(result)
}

pub fn from_unit(unit: Units) -> String {
    let result = match (unit.unit, unit.scale) {
        (MASS_UNI, 1.0) => "grams",
        (MASS_UNI, 1000.0) => "kilograms",

        (TIME_UNI, 1.0) => "seconds",
        (TIME_UNI, 60.0) => "minutes",
        (TIME_UNI, 3600.0) => "hours",

        (LENGTH_UNI, 1.0) => "meters",
        (LENGTH_UNI, 0.01) => "centimeters",
        (LENGTH_UNI, 1000.0) => "Kilometers",

        _ => &format!("{:?} {}", unit.unit, unit.scale),
    };

    if let Some(result) = to_pow_of(unit) {
        return result;
    }

    result.to_string()
}

fn to_pow_of(unit: Units) -> Option<String> {
    let mut new_unit;
    new_unit = unit;

    let result = match unit.unit {
        (x, _, _) if x > 1 => {
            let nx = x.min(1);

            new_unit.unit.0 = nx;
            new_unit.scale = unit.scale.powf(1.0 / x as f64);

            format!("{}^{}", from_unit(new_unit), x)
        }
        (_, y, _) if y > 1 => {
            let ny = y.min(1);

            new_unit.unit.1 = ny;

            format!("{}^{}", from_unit(new_unit), y)
        }
        (_, _, z) if z > 1 => {
            let nz = z.min(1);

            new_unit.unit.2 = nz;

            format!("{}^{}", from_unit(new_unit), z)
        }
        _ => return None,
    };

    Some(result)
}

fn check_op(
    line: usize,
    v1: &Units,
    op: &TokenType,
    v2: (&Units, Option<&HirExpr>),
) -> CosmoResult<()> {
    if (op.is_comp() || op.is_term()) && v1.unit != v2.0.unit {
        return Err(CosmoErr::Hir(HirErr::Illegal {
            message: format!(
                "the operation '{} {:?} {}' is physically illegal",
                from_unit(*v1),
                op,
                from_unit(*v2.0),
            ),
            line,
        }));
    }

    if *op == TokenType::Caret && (v2.0.unit != NONE_UNI || v2.1.is_some_and(|e| e.is_ggv())) {
        return Err(CosmoErr::Hir(HirErr::Illegal {
            message: format!(
                "
                    the operation '{} {:?} {}' is illegal,
                    because they are not known at compile time, and they are only runtime facts!
                ",
                from_unit(*v1),
                op,
                from_unit(*v2.0),
            ),
            line,
        }));
    }

    Ok(())
}

impl Parser {
    pub fn operations(
        &mut self,
        line: usize,
        v1: Units,
        op: TokenType,
        v2: (Units, Option<&HirExpr>),
    ) -> CosmoResult<Units> {
        check_op(line, &v1, &op, (&v2.0, v2.1))?;

        let result = match op {
            TokenType::Asterisk => v1 * v2.0,
            TokenType::Slash => v1 / v2.0,
            TokenType::Plus | TokenType::Minus => v1,
            TokenType::Caret => {
                let Some(expr) = v2.1 else {
                    return Err(Hir(HirErr::Expected {
                        exp: "expr".to_string(),
                        found: "None".to_string(),
                    }));
                };

                if v1.unit == NONE_UNI {
                    return Err(Hir(HirErr::Unexpected {
                        message: format!(
                            "the base can not be unitless while the exponent carries an unit,or the other way around! "
                        ),
                    }));
                }

                let (unit, scale, _) = self.op_on_unit(expr, v1)?;

                Units::from(unit, scale)
            }

            _ => {
                return Err(CosmoErr::Hir(HirErr::BadToken {
                    at: line,
                    token: op,
                }));
            }
        };

        Ok(result)
    }

    pub fn parse_unit_op(&mut self, unit: Unit, scale: f64) -> CosmoResult<(Unit, f64)> {
        let op = self.pointers.current.token_type;

        let mut othop: Option<TokenType> = None;
        if self.peek()?.token_type.is_unary() {
            self.advance()?;
            othop = Some(self.pointers.current.token_type);
        }

        self.advance()?;

        let mut values: Option<f64> = None;
        let units;
        if self.pointers.current.token_type == TokenType::Identifier {
            let (unit, scale) = to_unit(
                self.pointers.current.line as usize,
                &self.pointers.current.lexeme,
            )?;

            units = Units::from(unit, scale);
        } else {
            let HirExpr::Number { value, units: unit } = self.numbers()? else {
                return Err(Parse(ParseErr::Expected {
                    exp: TokenType::Numbers,
                    found: self.pointers.current.token_type,
                }));
            };

            units = unit;
            values = Some(value);
        }

        if let Some(othop) = othop {
            match othop {
                TokenType::Minus => {
                    if let Some(v) = values {
                        values = Some(-v)
                    }
                }
                _ => {
                    return Err(Parse(ParseErr::BadToken {
                        at: self.pointers.current.line as usize,
                        token: op,
                    }));
                }
            }
        }

        let unitt;
        if let Some(v) = values {
            unitt = Self::value_unit(
                self.pointers.current.line as usize,
                v,
                Units::from(unit, scale),
                &op,
            )?;
        } else {
            let units1 = Units::from(unit, scale);

            unitt = self.operations(
                self.pointers.current.line as usize,
                units1,
                op,
                (units, None),
            )?;
        }

        Ok((unitt.unit, unitt.scale))
    }

    fn value_unit(line: usize, value: f64, mut units: Units, op: &TokenType) -> CosmoResult<Units> {
        let mut array: [i8; 3] = [units.unit.0, units.unit.1, units.unit.2];

        for i in 0..array.len() {
            let iv = array[i as usize];

            match op {
                TokenType::Caret => {
                    array[i as usize] = iv * value as i8;
                }

                _ => {
                    return Err(Parse(ParseErr::BadToken {
                        at: line,
                        token: *op,
                    }));
                }
            }
        }

        units.unit.0 = array[0];
        units.unit.1 = array[1];
        units.unit.2 = array[2];

        units.scale = units.scale.powf(value);

        let units = Units::from(units.unit, units.scale);

        Ok(units)
    }

    fn op_on_unit(&mut self, expr: &HirExpr, v1: Units) -> CosmoResult<(Unit, f64, f64)> {
        let lexpr = self.to_lower_expr(expr.clone())?;

        let unit: Unit;
        let scale: f64;
        let values: f64;

        match lexpr.expr {
            LowExpr::Number { value } => {
                values = value;
            }

            LowExpr::Unary { op: _, rhs: _ } => {
                let HirExpr::Unary { op, rhs } = expr else {
                    return Err(Hir(HirErr::Expected {
                        exp: "hir rhs".to_string(),
                        found: format!("{:?}", expr),
                    }));
                };

                let v = self.op_on_unit(*&rhs, v1)?.2;

                match op {
                    TokenType::Minus => {
                        values = -v;
                    }

                    _ => {
                        return Err(CosmoErr::Hir(HirErr::BadToken {
                            at: self.pointers.current.line as usize,
                            token: *op,
                        }));
                    }
                }
            }

            _ => {
                return Err(Hir(HirErr::Unexpected {
                    message: format!("the expr '{:?}' was not expected!", expr),
                }));
            }
        }

        unit = (
            v1.unit.0 * values as i8,
            v1.unit.1 * values as i8,
            v1.unit.2 * values as i8,
        );

        scale = v1.scale.powf(values);

        Ok((unit, scale, values))
    }
}
