use super::*;

pub enum LowStmt {
    Print(LowExpr),

    Let(LowExpr),

    Noth,
}
