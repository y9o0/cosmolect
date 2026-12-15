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

    pub fn postfix(&mut self, op: &str) -> CosmoResult<()> {
        let rhs = self
            .pop_checked()?
            .to_num()
            .expect("Expected a number, but found none!");

        match op {
            "!" => {
                let mut num = rhs;

                for i in 1..num as i64 {
                    num *= i as f64;
                }

                self.stack.push(Values::Number(num))
            }

            _ => {
                return Err(CosmoErr::Vm(VmErr::Unrecognized {
                    message: format!("{}", op),
                }));
            }
        }

        Ok(())
    }

    pub fn convert(&mut self, v: f64, target: &str) -> CosmoResult<()> {
        let result = match target {
            "kg" => v / 1000.0,
            "g" => v / 1.0,

            _ => {
                return Err(CosmoErr::Vm(VmErr::Unrecognized {
                    message: format!("{}", target),
                }));
            }
        };

        self.stack.push(Values::Number(result));

        Ok(())
    }
}
