use std::f64::consts::{E, PI};

use super::*;

// mass, length, time
pub type Unit = (i8, i8, i8);

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Units {
    pub unit: Unit,
    pub scale: f64,
    pub value: Option<f64>,
}

impl Units {
    pub fn from(unit: Unit, scale: f64, value: Option<f64>) -> Self {
        Self { unit, scale, value }
    }

    pub fn none() -> Self {
        Self {
            unit: NONE_UNI,
            scale: 1.0,
            value: None,
        }
    }

    pub fn is_unitless(&self) -> bool {
        self.unit == NONE_UNI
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

        let mut value = None;
        if let (Some(v1), Some(v2)) = (self.value, rhs.value) {
            value = Some(v1 * v2);
        }

        Units::from(unit, self.scale * rhs.scale, value)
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

        let mut value = None;
        if let (Some(v1), Some(v2)) = (self.value, rhs.value) {
            value = Some(v1 / v2);
        }

        Units::from(unit, self.scale / rhs.scale, value)
    }
}

impl std::ops::Neg for Units {
    type Output = Units;

    fn neg(mut self) -> Self::Output {
        let scale = -self.scale;

        if let Some(v) = self.value {
            self.value = Some(-v)
        }

        Units::from(self.unit, scale, self.value)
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

        (NONE_UNI, 1.0) => "number",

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

impl Parser {
    pub fn value_unit(&self, value: f64, mut units: Units, op: &TokenType) -> CosmoResult<Units> {
        let mut array: [i8; 3] = [units.unit.0, units.unit.1, units.unit.2];

        for i in 0..array.len() {
            let iv = array[i as usize];

            match op {
                TokenType::Caret => {
                    array[i as usize] = iv * value as i8;
                }

                _ => {
                    return Err(Parse(ParseErr::BadToken {
                        at: self.pointers.current.line as usize,
                        token: *op,
                    }));
                }
            }
        }

        units.unit.0 = array[0];
        units.unit.1 = array[1];
        units.unit.2 = array[2];

        units.scale = units.scale.powf(value);

        Ok(units)
    }

    pub fn unit_number(&mut self) -> CosmoResult<Units> {
        let v = self
            .pointers
            .current
            .lexeme
            .trim()
            .parse::<f64>()
            .ok()
            .ok_or_else(|| {
                CosmoErr::Parse(ParseErr::Unexpected {
                    at: self.pointers.current.line as usize,
                    message: format!(
                        "Couldn't parse the lexeme into a number -> '{}' ",
                        self.pointers.current.lexeme
                    ),
                })
            })?;

        let units = Units::from(NONE_UNI, 1.0, Some(v));
        Ok(units)
    }

    pub fn normal_ops(
        &self,
        n1: Option<f64>,
        op: &TokenType,
        n2: Option<f64>,
    ) -> CosmoResult<Option<f64>> {
        let mut results = None;

        if let (Some(n1), Some(n2)) = (n1, n2) {
            let result = match op {
                TokenType::Plus => n1 + n2,
                TokenType::Minus => n1 - n2,
                TokenType::Slash => n1 / n2,
                TokenType::Asterisk => n1 * n2,
                TokenType::Caret => n1.powf(n2),

                _ => {
                    return Err(Parse(ParseErr::BadToken {
                        at: self.pointers.current.line as usize,
                        token: *op,
                    }));
                }
            };

            results = Some(result)
        }

        Ok(results)
    }

    pub fn check_op(&self, u1: Units, op: TokenType, u2: Units) -> CosmoResult<()> {
        if matches!(op, TokenType::Plus | TokenType::Minus) && u1 != u2 {
            return Err(Parse(ParseErr::Illegal {
                message: format!(
                    "the operation '{} {} {}' is physically illegally!",
                    from_unit(u1),
                    op.to_string(),
                    from_unit(u2)
                ),
                line: self.pointers.current.line as usize,
            }));
        }

        Ok(())
    }

    pub fn math_constants_units(&self) -> CosmoResult<Units> {
        let result = match self.pointers.current.token_type {
            TokenType::Pi => PI,
            TokenType::Euler => E,

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: self.pointers.current.token_type,
                }));
            }
        };

        Ok(Units::from(NONE_UNI, 1.0, Some(result)))
    }
}
