use std::f64::consts::{E, PI};

use super::*;

impl Parser {
    pub fn numbers(&mut self) -> CosmoResult<HirExpr> {
        let num = self.pointers.current.lexeme.trim();

        let Ok(num) = num.parse::<f64>() else {
            return Err(CosmoErr::Parse(ParseErr::Unexpected {
                at: self.pointers.current.line as usize,
                message: format!("Couldn't parse the lexeme into a number -> '{}' ", num),
            }));
        };

        let mut units = Units::none();
        if self.peek()?.token_type == TokenType::LeftBracket {
            self.advance()?;

            units = self
                .parse_units(0)?
                .err_unitless(self.pointers.current.line)?;

            self.expect(TokenType::RightBracket)?;
        }

        Ok(HirExpr::Number { value: num, units })
    }

    pub fn groping(&mut self, expr: HirExpr) -> CosmoResult<HirExpr> {
        self.expect(TokenType::RightParenthesis)?;

        Ok(HirExpr::Groping(Box::new(expr)))
    }

    pub fn abs(&mut self, expr: HirExpr) -> CosmoResult<HirExpr> {
        self.expect(TokenType::Pipe)?;

        Ok(HirExpr::Abs(Box::new(expr)))
    }

    pub fn get_gv(&mut self) -> CosmoResult<HirExpr> {
        let name = self.pointers.current.lexeme.to_string();
        Ok(HirExpr::Ggv(name))
    }

    pub fn math_constants(&mut self, tok: TokenType) -> CosmoResult<HirExpr> {
        Ok(match tok {
            TokenType::Pi => HirExpr::Number {
                value: PI,

                units: Units::none(),
            },
            TokenType::Euler => HirExpr::Number {
                value: E,

                units: Units::none(),
            },

            _ => {
                return Err(CosmoErr::Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: tok,
                }));
            }
        })
    }

    pub fn as_expr(&mut self, lhs: HirExpr) -> CosmoResult<HirExpr> {
        self.advance()?;

        if self.peek()?.token_type != TokenType::LeftBracket {
            return Err(Parse(ParseErr::Expected {
                exp: TokenType::LeftBracket,
                found: self.peek()?.token_type,
            }));
        }

        let units = self
            .parse_units(0)?
            .err_unitless(self.pointers.current.line)?;

        self.expect(TokenType::RightBracket)?;

        Ok(HirExpr::As {
            lhs: Box::new(lhs),
            units: units,
        })
    }
}
