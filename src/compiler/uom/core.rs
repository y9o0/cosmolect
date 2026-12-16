use super::*;

// mass, length, time
pub type Unit = (i8, i8, i8);

#[derive(Debug, Copy, Clone)]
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

impl std::ops::BitXor for Units {
    type Output = Units;

    fn bitxor(self, rhs: Self) -> Self::Output {
        let unit = (
            self.unit.0 * rhs.unit.0,
            self.unit.1 * rhs.unit.1,
            self.unit.2 * rhs.unit.2,
        );

        Units::from(unit, self.scale.powf(rhs.scale))
    }
}

pub fn to_unit(line: usize, identifier: &str) -> CosmoResult<(Unit, f64)> {
    let result = match identifier {
        "g" | "gram" => (MASS_UNI, 1.0),
        "kg" | "Kilogram" => (MASS_UNI, 1000.0),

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
        (MASS_UNI, 1.0) => "gram",
        (MASS_UNI, 1000.0) => "kilogram",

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

fn check_op(line: usize, v1: &Units, op: &TokenType, v2: &Units) -> CosmoResult<()> {
    if v1.unit != v2.unit && op.is_comp() || op.is_term() {
        return Err(CosmoErr::Hir(HirErr::Illegal {
            message: format!(
                "the operation '{} {:?} {}' is physically illegal",
                from_unit(*v1),
                op,
                from_unit(*v2),
            ),
            line,
        }));
    }

    Ok(())
}

pub fn operations(line: usize, v1: Units, op: TokenType, v2: Units) -> CosmoResult<Units> {
    check_op(line, &v1, &op, &v2)?;

    let result = match op {
        TokenType::Asterisk => v1 * v2,
        TokenType::Slash => v1 / v2,
        TokenType::Plus | TokenType::Minus => v1,
        TokenType::Caret => v1 ^ v2,

        _ => {
            return Err(CosmoErr::Hir(HirErr::BadToken {
                at: line,
                token: op,
            }));
        }
    };

    Ok(result)
}

impl Parser {
    pub fn parse_unit_op(&mut self, unit: Unit, scale: f64) -> CosmoResult<(Unit, f64)> {
        let op = self.pointers.current.token_type;

        let mut othop: Option<TokenType> = None;
        if self.peek()?.token_type.is_unary() {
            self.advance()?;
            othop = Some(self.pointers.current.token_type);
        }

        self.advance()?;

        let HirExpr::Number { mut value, units } = self.numbers()? else {
            return Err(Parse(ParseErr::Expected {
                exp: TokenType::Numbers,
                found: self.pointers.current.token_type,
            }));
        };

        if let Some(othop) = othop {
            match othop {
                TokenType::Minus => {
                    value = -value;
                }
                _ => {
                    return Err(Parse(ParseErr::BadToken {
                        at: self.pointers.current.line as usize,
                        token: op,
                    }));
                }
            }
        }

        let mut unitt;
        unitt = Self::value_unit(
            self.pointers.current.line as usize,
            value,
            Units::from(unit, scale),
            &op,
        )?;

        if units.unit != NONE_UNI {
            let units1 = Units::from(unit, scale);

            unitt = operations(self.pointers.current.line as usize, units1, op, units)?;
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
}
