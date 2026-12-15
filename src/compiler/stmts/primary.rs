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
        self.advance()?;

        let mut unit: Unit = NONE_UNI;
        let mut scale: f64 = 0.0;
        if self.pointers.current.token_type == TokenType::Colon {
            self.advance()?;

            let identifier = &self.pointers.current.lexeme;

            (unit, scale) = to_unit(self.pointers.current.line as usize, identifier)?;

            self.advance()?;
        }

        if self.pointers.current.token_type != TokenType::Equal {
            return Err(Parse(ParseErr::Expected {
                exp: TokenType::Equal,
                found: self.pointers.current.token_type,
            }));
        }

        let expr = self.parse(0)?;

        Ok(HirStmt::Def {
            name: name,
            expr,
            units: Units::from(unit, scale),
        })
    }
}
