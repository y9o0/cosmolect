use super::*;

impl Vm {
    pub fn binary(&mut self, op: &str) -> CosmoResult<()> {
        let rhs = self
            .pop_checked()?
            .to_num()
            .expect("Expected a number, but found none!");

        let lhs = self
            .pop_checked()?
            .to_num()
            .expect("Expected a number, but found none!");

        match op {
            "+" => self.stack.push(Values::Number(lhs + rhs)),
            "-" => self.stack.push(Values::Number(lhs - rhs)),
            "*" => self.stack.push(Values::Number(lhs * rhs)),
            "/" => self.stack.push(Values::Number(lhs / rhs)),
            "^" => self.stack.push(Values::Number(lhs.powf(rhs))),
            ">" => self.stack.push(Values::Bool(lhs > rhs)),
            "<" => self.stack.push(Values::Bool(lhs < rhs)),
            ">=" => self.stack.push(Values::Bool(lhs >= rhs)),
            "<=" => self.stack.push(Values::Bool(lhs <= rhs)),
            "==" => self.stack.push(Values::Bool(lhs == rhs)),
            "!=" => self.stack.push(Values::Bool(lhs != rhs)),
            _ => {
                return Err(CosmoErr::Vm(VmErr::Unrecognized {
                    message: format!("{}", op),
                }));
            }
        }

        Ok(())
    }

    pub fn unary(&mut self, op: &str) -> CosmoResult<()> {
        let rhs = self
            .pop_checked()?
            .to_num()
            .expect("Expected a number, but found none!");

        match op {
            "-" => self.stack.push(Values::Number(-rhs)),

            _ => {
                return Err(CosmoErr::Vm(VmErr::Unrecognized {
                    message: format!("{}", op),
                }));
            }
        }

        Ok(())
    }
}
