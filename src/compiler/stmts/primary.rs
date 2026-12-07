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

        if self.pointers.current.token_type == TokenType::Colon {
            self.advance()?;
        }

        self.expect(TokenType::Equal)?;

        let expr = self.parse(0)?;

        Ok(HirStmt::Def { name: name, expr })
    }

    fn collect_dimension(&mut self) -> CosmoResult<HirExpr> {}
}
