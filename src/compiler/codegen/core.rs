use super::*;

pub trait Codgen {
    fn generate(&mut self, lower_expr: LowExpr) -> CosmoResult<()>;
}
