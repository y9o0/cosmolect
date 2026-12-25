use super::*;

impl Parser {
    pub fn define_gv(&mut self) -> CosmoResult<HirStmt> {
        self.advance()?;

        let name = self.pointers.current.lexeme.to_string();

        if self.pointers.current.token_type != TokenType::Identifier {
            return Err(Parse(ParseErr::BadToken {
                at: self.pointers.current.line as usize,
                token: self.pointers.current.token_type,
            }));
        }

        let mut units = Units::none();
        if self.peek()?.token_type == TokenType::Colon {
            self.advance()?;

            if self.peek()?.token_type == TokenType::LeftBracket {
                self.advance()?;

                units = self
                    .parse_units(0)?
                    .err_unitless(self.pointers.current.line)?;

                self.expect(TokenType::RightBracket)?;
            }
        }

        self.expect(TokenType::Equal)?;

        let expr = self.parse(0)?;

        Ok(HirStmt::Let {
            name: name,
            expr,
            units,
        })
    }

    pub fn const_stmt(&mut self) -> CosmoResult<HirStmt> {
        self.advance()?;

        let name = self.pointers.current.lexeme.to_string();
        if name.chars().any(|c| c.is_ascii_lowercase()) {
            return Err(Parse(ParseErr::Unexpected {
                at: self.pointers.current.line as usize,
                message: "The name of a constant must be all uppercase".to_string(),
            }));
        }

        let mut units = Units::none();
        if self.peek()?.token_type == TokenType::Colon {
            self.advance()?;

            if self.peek()?.token_type == TokenType::LeftBracket {
                self.advance()?;

                units = self
                    .parse_units(0)?
                    .err_unitless(self.pointers.current.line)?;

                self.expect(TokenType::RightBracket)?;
            }
        }

        self.expect(TokenType::Equal)?;

        let expr = self.parse(0)?;

        Ok(HirStmt::Const { name, expr, units })
    }
}
