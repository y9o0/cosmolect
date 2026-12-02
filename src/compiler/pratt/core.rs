use super::*;

impl Parser {
    pub fn parse(&mut self, min_bp: u8) -> CosmoResult<HirExpr> {
        self.advance()?;

        let mut lhs = self.prefix_looker(self.pointers.current.token_type)?;

        loop {
            let op = self.peek()?.token_type;

            if Self::is_break(op) {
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

    fn is_break(op: TokenType) -> bool {
        matches!(
            op,
            TokenType::Semicolon | TokenType::Eof | TokenType::RightParenthesis | TokenType::Pipe
        )
    }

    fn prefix_looker(&mut self, on: TokenType) -> CosmoResult<HirExpr> {
        Ok(match on {
            TokenType::Numbers => self.numbers()?,
            TokenType::Identifier => self.get_gv()?,
            TokenType::LeftParenthesis => self.pb_prefix(on)?,
            TokenType::Minus => self.pb_prefix(on)?,
            TokenType::Pipe => self.pb_prefix(on)?,
            _ => {
                return Err(CosmoErr::Parse(ParseErr::BadToken {
                    at: self.pointers.line,
                    token: on,
                }));
            }
        })
    }

    fn pb_prefix(&mut self, token: TokenType) -> CosmoResult<HirExpr> {
        let ((), l_bp) = self.prefix_binding_power(token)?;
        let rhs = self.parse(l_bp)?;

        let rhs = match token {
            TokenType::LeftParenthesis => self.groping(rhs)?,
            TokenType::Minus => unary(rhs, token),
            TokenType::Pipe => self.abs(rhs)?,

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.line,
                    token,
                }));
            }
        };

        Ok(rhs)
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

    fn prefix_binding_power(&self, op: TokenType) -> CosmoResult<((), u8)> {
        Ok(match op {
            TokenType::LeftParenthesis | TokenType::Pipe => ((), 0),
            TokenType::Minus => ((), 5),
            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.line,
                    token: op,
                }));
            }
        })
    }
}
