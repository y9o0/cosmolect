use super::*;

pub enum LowStmt {
    Print(LowExpr),

    Def { index: usize, expr: LowExpr },
}
