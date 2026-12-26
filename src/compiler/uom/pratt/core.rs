use crate::error::CosmoErr::Hir;

use super::*;

impl Parser {
    pub fn parse_units(&mut self, min_pb: u8) -> CosmoResult<Units> {
        self.advance()?;

        let op = self.pointers.current.token_type;
        let mut lhs: Units = self.units_prefix_looker(&op)?;

        loop {
            let op = self.peek()?.token_type;

            if matches!(op, TokenType::RightBracket | TokenType::RightParenthesis) {
                break;
            }

            let (l_pb, r_bp) = self.infix_binding_power(op)?;

            if l_pb < min_pb {
                break;
            }

            self.advance()?;
            let rhs = self.parse_units(r_bp)?;

            lhs = self.operate_infix(lhs, &op, rhs)?;
        }

        Ok(lhs)
    }

    fn prefix_binding_power_units(&mut self, op: &TokenType) -> CosmoResult<((), u8)> {
        Ok(match op {
            TokenType::LeftParenthesis | TokenType::Pipe => ((), 0),
            TokenType::Minus => ((), 5),

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: *op,
                }));
            }
        })
    }

    fn units_prefix_looker(&mut self, on: &TokenType) -> CosmoResult<Units> {
        let result = match on {
            TokenType::Numbers => self.unit_number()?,

            TokenType::Identifier => {
                if let Some((name, index)) = self
                    .tracker
                    .consts
                    .consts_table
                    .iter()
                    .find(|x| x.0 == &self.pointers.current.lexeme)
                {
                    let Some(constant) = self.tracker.consts.const_contant.get(*index) else {
                        return Err(Parse(ParseErr::Unexpected {
                            at: self.pointers.current.line as usize,
                            message: format!(
                                "Couldn't find the contant of the constant '{}' where it should be found! ",
                                name
                            ),
                        }));
                    };

                    if !constant.0.si.is_unitless() {
                        return Err(Parse(ParseErr::Unexpected {
                            at: self.pointers.current.line as usize,
                            message: format!(
                                "The constant '{}' must be unitless to be used in this order!",
                                name
                            ),
                        }));
                    }

                    return Ok(constant.0);
                }

                let (unit, scale) = to_unit(
                    self.pointers.current.line as usize,
                    &self.pointers.current.lexeme,
                )?;

                Units::from(unit, scale, None)
            }

            TokenType::LeftParenthesis => self.pb_prefix_units(on)?,
            TokenType::Minus => self.pb_prefix_units(on)?,

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: *on,
                }));
            }
        };

        Ok(result)
    }

    fn pb_prefix_units(&mut self, op: &TokenType) -> CosmoResult<Units> {
        let ((), l_pb) = self.prefix_binding_power_units(op)?;
        let rhs = self.parse_units(l_pb)?;

        let rhs = match op {
            TokenType::LeftParenthesis => {
                self.expect(TokenType::RightParenthesis)?;

                rhs
            }
            TokenType::Minus => -rhs,

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: *op,
                }));
            }
        };

        Ok(rhs)
    }

    pub fn operate_infix(&self, u1: Units, op: &TokenType, u2: Units) -> CosmoResult<Units> {
        self.check_op(u1, *op, u2)?;

        let result = match op {
            _ if u1.si.is_unitless() && u2.si.is_unitless() => {
                Units::from(Si::default(), 1.0, self.normal_ops(u1.value, op, u2.value)?)
            }

            TokenType::Slash => u1 / u2,
            TokenType::Asterisk => u1 * u2,
            TokenType::Plus => u1 + u2,
            TokenType::Minus => u1 - u2,
            TokenType::Caret => {
                if !u2.si.is_unitless() {
                    return Err(Parse(ParseErr::Unexpected {
                        at: self.pointers.current.line as usize,
                        message: "the exponent can not be united!".to_string(),
                    }));
                }

                let Some(v) = u2.value else {
                    return Err(Parse(ParseErr::Unexpected {
                        at: self.pointers.current.line as usize,
                        message: format!("the exponent must be known, but found none instead!"),
                    }));
                };

                self.value_unit(v, u1, op)?
            }

            x if x.is_comp() => {
                if (u1.si, u1.scale) != (u2.si, u2.scale) {
                    return Err(Hir(HirErr::Incompatible {
                        v1: from_unit(u1),
                        v2: from_unit(u2),
                    }));
                }

                u1
            }

            _ => {
                return Err(Parse(ParseErr::BadToken {
                    at: self.pointers.current.line as usize,
                    token: *op,
                }));
            }
        };

        Ok(result)
    }
}
