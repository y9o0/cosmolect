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
        if self.pointers.current.token_type == TokenType::Colon {
            self.advance()?;
            dim = Some(self.collect_dimension()?);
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
        })
    }

    fn collect_dimension(&mut self) -> CosmoResult<Dimensions> {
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

        Ok(dim)
    }
}
