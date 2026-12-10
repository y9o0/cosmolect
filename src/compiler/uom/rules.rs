use super::*;

pub(in crate::compiler::uom) fn add_rules(v1: &Dimensions, v2: &Dimensions) -> CosmoResult<()> {
    match (v1, v2) {
        (Dimensions::Mass, Dimensions::Speed) | (Dimensions::Speed, Dimensions::Mass) => {
            Err(CosmoErr::Hir(HirErr::Incompatible {
                v1: *v1,
                op: TokenType::Plus,
                v2: *v2,
            }))
        }

        _ => Ok(()),
    }
}

pub(in crate::compiler::uom) fn subtract_rules(
    v1: &Dimensions,
    v2: &Dimensions,
) -> CosmoResult<()> {
    match (v1, v2) {
        (Dimensions::Mass, Dimensions::Speed) | (Dimensions::Speed, Dimensions::Mass) => {
            Err(CosmoErr::Hir(HirErr::Incompatible {
                v1: *v1,
                op: TokenType::Plus,
                v2: *v2,
            }))
        }

        _ => Ok(()),
    }
}

pub(in crate::compiler::uom) fn compression_rules(
    v1: &Dimensions,
    op: &TokenType,
    v2: &Dimensions,
) -> CosmoResult<()> {
    if v1 != v2 {
        return Err(CosmoErr::Hir(HirErr::Incompatible {
            v1: *v1,
            op: *op,
            v2: *v2,
        }));
    }

    Ok(())
}
