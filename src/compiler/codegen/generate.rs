use super::*;

impl Codgen for Parser {
    fn generate(&mut self, lower_expr: LowExpr) -> CosmoResult<()> {
        match lower_expr {
            LowExpr::Number(n) => self.emit_constant(Values::Number(n)),

            LowExpr::Binary { lhs, op, rhs } => {
                self.generate(*lhs)?;
                self.generate(*rhs)?;

                match op {
                    TokenType::Plus => self.emit_byte(OpCodes::Add),
                    _ => return Err(CosmoErr::CodeGen(CodegenErr::BadToken { token: op })),
                }
            }
        }

        Ok(())
    }
}
