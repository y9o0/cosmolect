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

        Ok(HirExpr::Number(num))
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
            TokenType::Pi => HirExpr::Number(PI),
            TokenType::Euler => HirExpr::Number(E),

            _ => {
                return Err(CosmoErr::Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: tok,
                }));
            }
        })
    }
}
