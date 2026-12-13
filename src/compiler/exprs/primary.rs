use std::f64::consts::{E, PI};

use super::*;

impl Parser {
    pub fn numbers(&mut self) -> CosmoResult<HirExpr> {
        let num = &self.pointers.current.lexeme;

        let Ok(num) = num.parse::<f64>() else {
            return Err(CosmoErr::Parse(ParseErr::Unexpected {
                at: self.pointers.line,
                message: format!("Couldn't parse the lexeme into a number -> '{}' ", num),
            }));
        };

        let mut unit: Option<Units> = None;
        if self.peek()?.token_type.is_unit() {
            self.advance()?;
            let unit_token = self.parse_unit()?;

            self.pointers.current.token_type = unit_token;

            unit = Some(self.pointers.current.to_unit()?);
        }

        Ok(HirExpr::Number { value: num, unit })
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
                unit: None,
            },
            TokenType::Euler => HirExpr::Number {
                value: E,
                unit: None,
            },

            _ => {
                return Err(CosmoErr::Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: tok,
                }));
            }
        })
    }

    pub fn parse_unit(&mut self) -> CosmoResult<TokenType> {
        let cur_unit = self.pointers.current.token_type;

        let mut unit: Option<TokenType> = None;
        if self.peek()?.token_type == TokenType::Slash {
            self.advance()?;
            let op = self.pointers.current.token_type;

            if self.peek()?.token_type.is_unit() {
                self.advance()?;

                let sec_unit = self.pointers.current.token_type;

                unit = Some(combine_units(
                    self.pointers.current.line as usize,
                    cur_unit,
                    op,
                    sec_unit,
                )?);
            }
        } else {
            unit = Some(cur_unit)
        }

        Ok(unit.expect("Expected a unit found, but found none!"))
    }
}
