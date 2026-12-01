use super::*;

impl Vm {
    pub fn binary(&mut self, op: char) -> CosmoResult<()> {
        let rhs = self.pop_checked()?.to_num();
        let lhs = self.pop_checked()?.to_num();

        match op {
            '+' => self.stack.push(Values::Number(lhs + rhs)),
            '-' => self.stack.push(Values::Number(lhs - rhs)),
            '*' => self.stack.push(Values::Number(lhs * rhs)),
            '/' => self.stack.push(Values::Number(lhs / rhs)),
            _ => {
                return Err(CosmoErr::Vm(VmErr::Unrecognized {
                    message: format!("{}", op),
                }));
            }
        }

        Ok(())
    }

    pub fn unary(&mut self, op: char) -> CosmoResult<()> {
        let rhs = self.pop_checked()?.to_num();

        match op {
            '-' => self.stack.push(Values::Number(-rhs)),

            _ => {
                return Err(CosmoErr::Vm(VmErr::Unrecognized {
                    message: format!("{}", op),
                }));
            }
        }

        Ok(())
    }
}
