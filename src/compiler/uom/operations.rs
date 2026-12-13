use crate::error::CosmoErr::Hir;

use super::*;

pub fn div_units(line: usize, n1: NumberUnit, n2: NumberUnit) -> CosmoResult<Units> {
    match (n1.1, n2.1) {
        (Units::Length(LengthUnits::Cm), Units::Time(TimeUnits::Sec)) => {
            Ok(Units::Speed(SpeedUnits::CMpS))
        }

        _ => {
            return Err(Hir(HirErr::Unrecognized {
                message: format!(
                    "the operation '{} {:?} {:?} {} {:?}' is unrecognizable",
                    n1.0,
                    n1.1,
                    TokenType::Slash,
                    n2.0,
                    n2.1
                ),
                line,
            }));
        }
    }
}
