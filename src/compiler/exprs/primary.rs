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

        let mut units = Units::none();
        if self.peek()?.token_type == TokenType::Identifier {
            self.advance()?;

            let identifier = &self.pointers.current.lexeme;

            let (unit, scale) = to_unit(self.pointers.current.line as usize, identifier)?;
            units = Units::from(unit, scale);

            if self.peek()?.token_type.is_unit_op() {
                self.advance()?;

                let (unit, scale) = self.parse_unit_op(unit, scale)?;
                units = Units::from(unit, scale);
            }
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

        let target = self.pointers.current.lexeme.to_string();

        let (mut unit, mut scale) = to_unit(self.pointers.current.line as usize, &target)?;

        if self.peek()?.token_type.is_unit_op() {
            self.advance()?;

            (unit, scale) = self.parse_unit_op(unit, scale)?;
        }

        let units = Units::from(unit, scale);

        Ok(HirExpr::As {
            lhs: Box::new(lhs),
            units: units,
        })
    }
}
