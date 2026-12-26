use super::*;

impl ExprGen for Parser {
    fn generate_expr(&mut self, lower_expr: LowExpr) -> CosmoResult<()> {
        match lower_expr {
            LowExpr::Number { value } => {
                self.emit_constant(Values::Number(value));
            }

            LowExpr::Bool { value } => {
                self.emit_constant(Values::Bool(value));
            }

            LowExpr::Binary { lhs, op, rhs } => {
                self.generate_expr(*lhs)?;
                self.generate_expr(*rhs)?;

                match op {
                    TokenType::Plus => self.emit_byte(OpCodes::Add),
                    TokenType::Minus => self.emit_byte(OpCodes::Subtract),
                    TokenType::Asterisk => self.emit_byte(OpCodes::Multiply),
                    TokenType::Slash => self.emit_byte(OpCodes::Divide),
                    TokenType::Caret => self.emit_byte(OpCodes::Pow),
                    TokenType::LessThan => self.emit_byte(OpCodes::LessThan),
                    TokenType::LessThanEq => self.emit_byte(OpCodes::LessThanEq),
                    TokenType::GreaterThan => self.emit_byte(OpCodes::GreaterThan),
                    TokenType::GreaterThanEq => self.emit_byte(OpCodes::GreaterThanEq),
                    TokenType::EqualEqual => self.emit_byte(OpCodes::EqualEqual),
                    TokenType::NotEqual => self.emit_byte(OpCodes::NotEqual),
                    _ => return Err(CosmoErr::CodeGen(CodegenErr::BadToken { token: op })),
                }
            }

            LowExpr::Groping(x) => self.generate_expr(*x)?,

            LowExpr::Unary { op, rhs } => {
                self.generate_expr(*rhs)?;

                match op {
                    TokenType::Minus => self.emit_byte(OpCodes::Negate),
                    TokenType::Bang => self.emit_byte(OpCodes::Not),

                    _ => return Err(CosmoErr::CodeGen(CodegenErr::BadToken { token: op })),
                }
            }

            LowExpr::Abs(x) => {
                self.generate_expr(*x)?;
                self.emit_byte(OpCodes::Abs);
            }

            LowExpr::Ggv(index) => {
                self.emit_byte(OpCodes::GetGlobal);
                self.emit_raw_byte(index as u16);
            }

            LowExpr::PostFix { expr, op } => {
                self.generate_expr(*expr)?;

                match op {
                    TokenType::Bang => self.emit_byte(OpCodes::Factorial),
                    _ => return Err(CosmoErr::CodeGen(CodegenErr::BadToken { token: op })),
                }
            }
        }

        Ok(())
    }
}
