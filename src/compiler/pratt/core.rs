use super::*;

impl Parser {
    pub fn parse(&mut self, min_bp: u8) -> CosmoResult<HirExpr> {
        self.advance()?;

        let mut lhs = self.prefix_looker(self.pointers.current.token_type)?;

        loop {
            let op = self.peek()?.token_type;
            if op == TokenType::Semicolon || op == TokenType::Eof {
                break;
            }

            let (l_pb, r_bp) = self.infix_binding_power(op)?;

            if l_pb < min_bp {
                break;
            }

            self.advance()?;
            let rhs = self.parse(r_bp)?;

            lhs = self.infix_looker(op, lhs, rhs)?;
        }

        Ok(lhs)
    }

    fn prefix_looker(&self, on: TokenType) -> CosmoResult<HirExpr> {
        Ok(match on {
            TokenType::Numbers => self.numbers()?,
            n => {
                return Err(CosmoErr::Parse(ParseErr::BadToken {
                    at: self.pointers.line,
                    token: n,
                }));
            }
        })
    }

    fn infix_looker(&self, on: TokenType, lhs: HirExpr, rhs: HirExpr) -> CosmoResult<HirExpr> {
        Ok(match on {
            TokenType::Plus | TokenType::Minus | TokenType::Asterisk | TokenType::Slash => {
                binary(lhs, on, rhs)
            }
            n => {
                return Err(CosmoErr::Parse(ParseErr::BadToken {
                    at: self.pointers.line,
                    token: n,
                }));
            }
        })
    }

    fn infix_binding_power(&self, op: TokenType) -> CosmoResult<(u8, u8)> {
        Ok(match op {
            TokenType::Plus | TokenType::Minus => (1, 2),
            TokenType::Asterisk | TokenType::Slash => (3, 4),
            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.line,
                    token: op,
                }));
            }
        })
    }
}
