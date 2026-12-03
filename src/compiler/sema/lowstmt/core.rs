use super::*;

pub enum LowStmt {
    Print(LowExpr),

    Def(LowExpr),
}
