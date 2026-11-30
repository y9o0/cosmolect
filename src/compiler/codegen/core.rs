use super::*;

pub trait ExprGen {
    fn generate_expr(&mut self, lower_expr: LowExpr) -> CosmoResult<()>;
}

pub trait StmtGen {
    fn generate_stmt(&mut self, lower_stmt: LowStmt) -> CosmoResult<()>;
}
