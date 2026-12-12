use super::*;

pub fn mul_comb(v1: Dimensions, v2: Dimensions) -> Option<Dimensions> {
    match (v1, v2) {
        (Dimensions::Mass, Dimensions::Speed) | (Dimensions::Speed, Dimensions::Mass) => {
            Some(Dimensions::Momentum)
        }

        _ => None,
    }
}
