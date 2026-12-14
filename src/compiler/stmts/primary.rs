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

        let mut dim: Option<Dimensions> = None;
        let mut unit: Option<Units> = None;
        if self.pointers.current.token_type == TokenType::Colon {
            self.advance()?;
            let collected = self.collect_dimension()?;

            dim = Some(collected.0);
            unit = collected.1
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
            dimension: dim,
            unit,
        })
    }

    fn collect_dimension(&mut self) -> CosmoResult<(Dimensions, Option<Units>)> {
        let dim = match self.pointers.current.token_type {
            TokenType::Speed => Dimensions::Speed,
            TokenType::Mass => Dimensions::Mass,
            TokenType::Momentum => Dimensions::Momentum,
            TokenType::Length => Dimensions::Length,
            TokenType::Time => Dimensions::Time,

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: self.pointers.current.token_type,
                }));
            }
        };

        self.advance()?;

        let mut uni: Option<Units> = None;
        if self.pointers.current.token_type == TokenType::LeftParenthesis {
            self.advance()?;

            let unit_token = self.parse_unit()?;

            self.pointers.current.token_type = unit_token;

            uni = Some(self.pointers.current.to_unit()?);

            self.expect(TokenType::RightParenthesis)?;

            self.advance()?;
        }

        Ok((dim, uni))
    }
}
