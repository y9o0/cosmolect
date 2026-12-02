use super::*;

impl Parser {
    pub fn parse_stmt(&mut self) -> CosmoResult<HirStmt> {
        self.advance()?;

        let stmt = match self.pointers.current.token_type {
            TokenType::Print => self.print_stmt()?,
            TokenType::Def => self.define_gv()?,

            n => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: n,
                }));
            }
        };

        self.expect(TokenType::Semicolon)?;

        Ok(stmt)
    }
}
