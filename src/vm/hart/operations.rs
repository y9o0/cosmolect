use super::*;

impl Vm {
    pub fn binary(&mut self, op: &str) -> CosmoResult<()> {
        let Some(rhs) = self.pop_checked()?.to_num() else {
            return Err(CosmoErr::Vm(VmErr::Expected {
                exp: "number".to_string(),
                found: "none".to_string(),
            }));
        };

        let Some(lhs) = self.pop_checked()?.to_num() else {
            return Err(CosmoErr::Vm(VmErr::Expected {
                exp: "number".to_string(),
                found: "none".to_string(),
            }));
        };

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

            _ => {
                return Err(CosmoErr::Vm(VmErr::Unrecognized {
                    message: format!("{}", op),
                }));
            }
        }

        Ok(())
    }

    pub fn unary(&mut self, op: &str) -> CosmoResult<()> {
        let Some(rhs) = self.pop_checked()?.to_num() else {
            return Err(CosmoErr::Vm(VmErr::Expected {
                exp: "number".to_string(),
                found: "none".to_string(),
            }));
        };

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
        let Some(rhs) = self.pop_checked()?.to_num() else {
            return Err(CosmoErr::Vm(VmErr::Expected {
                exp: "number".to_string(),
                found: "none".to_string(),
            }));
        };

        match op {
            "!" => {
                let mut num = rhs;

                for i in 1..num as i64 {
                    num *= i as f64;
                }

                if num == 0.0 {
                    num = 1.0;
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

    pub fn equality(&mut self, op: &str) -> CosmoResult<()> {
        let rhs = self.pop_checked()?;
        let lhs = self.pop_checked()?;

        let result = match op {
            "==" => lhs == rhs,
            "!=" => lhs != rhs,
            _ => {
                return Err(CosmoErr::Vm(VmErr::Unexpected {
                    message: format!("the token '{}' was not expected!", op),
                }));
            }
        };

        self.stack.push(Values::Bool(result));

        Ok(())
    }
}
