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

    result.to_string()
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

        _ => {
            return Err(CosmoErr::Hir(HirErr::BadToken {
                at: line,
                token: op,
            }));
        }
    };

    Ok(result)
}
