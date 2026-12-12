use super::*;

pub(in crate::compiler::uom) fn add_rules(v1: Value, v2: Value) -> Option<Warnings> {
    match (v1.1, v2.1) {
        (Dimensions::Mass, Dimensions::Speed) | (Dimensions::Speed, Dimensions::Mass) => {
            Some(Warnings::Unmeaningful {
                v1,
                op: "+".to_string(),
                v2,
            })
        }

        _ => None,
    }
}

pub(in crate::compiler::uom) fn subtract_rules(v1: Value, v2: Value) -> Option<Warnings> {
    match (v1.1, v2.1) {
        (Dimensions::Mass, Dimensions::Speed) | (Dimensions::Speed, Dimensions::Mass) => {
            Some(Warnings::Unmeaningful {
                v1,
                op: "-".to_string(),
                v2,
            })
        }

        _ => None,
    }
}

pub(in crate::compiler::uom) fn compression_rules(
    v1: Value,
    op: &TokenType,
    v2: Value,
) -> Option<Warnings> {
    if v1.1 != v2.1 {
        return Some(Warnings::Unmeaningful {
            v1,
            op: op.to_symbol()?,
            v2,
        });
    }

    None
}
