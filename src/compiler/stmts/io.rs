use super::*;

impl Parser {
    pub fn print_stmt(&mut self) -> CosmoResult<HirStmt> {
        let expr = self.parse(0)?;

        self.expect(TokenType::Semicolon)?;

        Ok(HirStmt::Print(expr))
    }
}
