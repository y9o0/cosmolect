use super::*;

impl ExprGen for Parser {
    fn generate_expr(&mut self, lower_expr: LowExpr) -> CosmoResult<()> {
        match lower_expr {
            LowExpr::Number(n) => self.emit_constant(Values::Number(n)),

            LowExpr::Binary { lhs, op, rhs } => {
                self.generate_expr(*lhs)?;
                self.generate_expr(*rhs)?;

                match op {
                    TokenType::Plus => self.emit_byte(OpCodes::Add),
                    TokenType::Minus => self.emit_byte(OpCodes::Subtract),
                    TokenType::Asterisk => self.emit_byte(OpCodes::Multiply),
                    TokenType::Slash => self.emit_byte(OpCodes::Divide),
                    _ => return Err(CosmoErr::CodeGen(CodegenErr::BadToken { token: op })),
                }
            }

            LowExpr::Groping(x) => self.generate_expr(*x)?,

            LowExpr::Unary { op, rhs } => {
                self.generate_expr(*rhs)?;

                match op {
                    TokenType::Minus => self.emit_byte(OpCodes::Negate),
                    _ => return Err(CosmoErr::CodeGen(CodegenErr::BadToken { token: op })),
                }
            }

            LowExpr::Abs(x) => {
                self.generate_expr(*x)?;
                self.emit_byte(OpCodes::Abs);
            }

            LowExpr::Ggv(index) => {
                self.emit_constant(Values::Number(index as f64));

                self.emit_byte(OpCodes::GetGlobal);
            }
        }

        Ok(())
    }
}
