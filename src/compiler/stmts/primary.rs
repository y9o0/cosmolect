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

        let mut unit: Unit = NONE_UNI;
        let mut scale: f64 = 1.0;
        if self.peek()?.token_type == TokenType::Colon {
            self.advance()?;
            self.advance()?;

            let identifier = &self.pointers.current.lexeme;

            (unit, scale) = to_unit(self.pointers.current.line as usize, identifier)?;

            if self.peek()?.token_type.is_unit_op() {
                self.advance()?;

                (unit, scale) = self.parse_unit_op(unit, scale)?;
            }
        }

        self.expect(TokenType::Equal)?;

        let expr = self.parse(0)?;

        Ok(HirStmt::Let {
            name: name,
            expr,
            units: Units::from(unit, scale),
        })
    }
}
