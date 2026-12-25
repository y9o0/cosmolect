use super::*;

impl StmtGen for Parser {
    fn generate_stmt(&mut self, lower_stmt: LowStmt) -> CosmoResult<()> {
        match lower_stmt {
            LowStmt::Print(x) => {
                self.generate_expr(x)?;
                self.emit_byte(OpCodes::Print);
            }

            LowStmt::Let(expr) => {
                self.generate_expr(expr)?;

                self.emit_byte(OpCodes::DefGlobal);
            }

            LowStmt::Noth => {}
        }

        Ok(())
    }
}
