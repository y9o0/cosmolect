use super::*;

pub enum HirStmt {
    Print(HirExpr),
}

impl HirStmt {
    pub fn to_lower_stmt(self) -> CosmoResult<LowStmt> {
        match self {
            Self::Print(x) => Ok(LowStmt::Print(x.to_lower_expr()?)),
        }
    }
}
