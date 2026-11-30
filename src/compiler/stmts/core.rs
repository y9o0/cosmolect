use super::*;

impl Parser {
    pub fn parse_stmt(&mut self) -> CosmoResult<HirStmt> {
        self.advance()?;

        let stmt = match self.pointers.current.token_type {
            TokenType::Print => self.print_stmt()?,

            n => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: n,
                }));
            }
        };

        Ok(stmt)
    }
}
