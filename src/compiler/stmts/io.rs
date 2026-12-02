use super::*;

impl Parser {
    pub fn print_stmt(&mut self) -> CosmoResult<HirStmt> {
        self.expect(TokenType::LeftParenthesis)?;
        let expr = self.parse(0)?;
        self.expect(TokenType::RightParenthesis)?;

        Ok(HirStmt::Print(expr))
    }
}
