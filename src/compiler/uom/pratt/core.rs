use super::*;

impl Parser {
    pub fn parse_units(&mut self, min_pb: u8) -> CosmoResult<Units> {
        self.advance()?;

        let mut lhs = match self.pointers.current.token_type {
            TokenType::Identifier => (
                to_unit(
                    self.pointers.current.line as usize,
                    &self.pointers.current.lexeme,
                )?,
                None,
            ),

            TokenType::Numbers => (
                (NONE_UNI, 1.0),
                Some(
                    self.pointers
                        .current
                        .lexeme
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .ok_or_else(|| {
                            CosmoErr::Parse(ParseErr::Unexpected {
                                at: self.pointers.line,
                                message: format!(
                                    "Couldn't parse the lexeme into a number -> '{}' ",
                                    self.pointers.current.lexeme
                                ),
                            })
                        })?,
                ),
            ),

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: self.pointers.current.token_type,
                }));
            }
        };

        loop {
            let op = self.peek()?.token_type;

            if op == TokenType::RightBracket {
                break;
            }

            let (l_pb, r_bp) = self.infix_binding_power(op)?;

            if l_pb < min_pb {
                break;
            }

            self.advance()?;
            let rhs = self.parse_units(r_bp)?;

            lhs = self.operate_infix(Units::from(lhs.0.0, lhs.0.1, lhs.1), &op, rhs)?;

            if let Some(v) = lhs.1 {
                lhs = self.value_unit(v, Units::from(lhs.0.0, lhs.0.1, lhs.1), &op)?;
            }
        }

        Ok(Units::from(lhs.0.0, lhs.0.1, lhs.1))
    }

    pub fn operate_infix(
        &self,
        u1: Units,
        op: &TokenType,
        u2: Units,
    ) -> CosmoResult<((Unit, f64), Option<f64>)> {
        let result = match op {
            TokenType::Slash => u1 / u2,
            TokenType::Asterisk => u1 * u2,
            TokenType::Plus | TokenType::Minus => u1,
            TokenType::Caret => {
                if !u2.is_unitless() {
                    return Err(Parse(ParseErr::Unexpected {
                        at: self.pointers.current.line as usize,
                        message: "the exponent can not be united!".to_string(),
                    }));
                }

                let ((unit, scale), value) =
                    self.value_unit(u2.value.expect("Expected a value but found none!"), u1, op)?;

                Units::from(unit, scale, value)
            }

            _ if u1.is_unitless() && u2.is_unitless() => {
                Units::from(NONE_UNI, 1.0, self.normal_ops(u1.value, op, u2.value)?)
            }

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: *op,
                }));
            }
        };

        Ok(((result.unit, result.scale), result.value))
    }

    fn normal_ops(
        &self,
        n1: Option<f64>,
        op: &TokenType,
        n2: Option<f64>,
    ) -> CosmoResult<Option<f64>> {
        let mut results = None;

        if let (Some(n1), Some(n2)) = (n1, n2) {
            let result = match op {
                TokenType::Plus => n1 + n2,
                TokenType::Minus => n1 - n2,
                TokenType::Slash => n1 / n2,
                TokenType::Asterisk => n1 * n2,
                TokenType::Caret => n1.powf(n2),

                _ => {
                    return Err(Parse(ParseErr::BadToken {
                        at: self.pointers.current.line as usize,
                        token: *op,
                    }));
                }
            };

            results = Some(result)
        }

        Ok(results)
    }
}
