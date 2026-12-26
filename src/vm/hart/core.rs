use super::*;

pub struct Vm {
    pub chunk: Chunk,
    pub stack: Vec<Values>,
    pub globals: Vec<Values>,
    pub ip: usize,
}

impl Vm {
    pub fn new() -> Self {
        Self {
            chunk: Chunk::new(),
            ip: 0,
            stack: Vec::new(),
            globals: Vec::new(),
        }
    }

    pub fn interpret(&mut self, chunk: Chunk) -> CosmoResult<()> {
        self.chunk = chunk;
        self.ip = 0;

        self.run()
    }

    fn run(&mut self) -> CosmoResult<()> {
        loop {
            let instruction = self.read_byte()?;

            match instruction.to_opcode()? {
                OpCodes::Return => {
                    return Ok(());
                }

                OpCodes::Constant => {
                    let byte: usize = self.read_byte()? as usize;

                    let Some(constant) = self.chunk.constants.pool.get(byte) else {
                        return Err(CosmoErr::Vm(VmErr::Unexpected {
                            message: format!("expected a constant, but found none!"),
                        }));
                    };

                    self.stack.push(constant.clone());
                }

                OpCodes::Add => self.binary("+")?,
                OpCodes::Subtract => self.binary("-")?,
                OpCodes::Multiply => self.binary("*")?,
                OpCodes::Divide => self.binary("/")?,
                OpCodes::Negate => self.unary("-")?,
                OpCodes::Pow => self.binary("^")?,
                OpCodes::LessThan => self.binary("<")?,
                OpCodes::LessThanEq => self.binary("<=")?,
                OpCodes::GreaterThan => self.binary(">")?,
                OpCodes::GreaterThanEq => self.binary(">=")?,
                OpCodes::EqualEqual => self.equality("==")?,
                OpCodes::NotEqual => self.equality("!=")?,
                OpCodes::Factorial => self.postfix("!")?,
                OpCodes::Abs => {
                    let Some(v) = self.pop_checked()?.to_num() else {
                        return Err(CosmoErr::Vm(VmErr::Expected {
                            exp: "number".to_string(),
                            found: "none".to_string(),
                        }));
                    };

                    self.stack.push(Values::Number(v.abs()));
                }
                OpCodes::Print => {
                    let v = self.pop_checked()?;
                    println!("{}", v)
                }

                OpCodes::DefGlobal => {
                    let v = self.pop_checked()?;
                    self.globals.push(v);
                }

                OpCodes::GetGlobal => {
                    let index = self.read_byte()?;

                    let Some(x) = self.globals.get(index as usize) else {
                        return Err(CosmoErr::Vm(VmErr::NotFound {
                            message: format!(
                                "the variable at the index '{}' does not exist",
                                index
                            ),
                        }));
                    };

                    self.stack.push(x.clone());
                }

                OpCodes::Not => {
                    let Some(v) = self.pop_checked()?.to_bool() else {
                        return Err(CosmoErr::Vm(VmErr::Unexpected {
                            message: "expeced a value type bool, but found none".to_string(),
                        }));
                    };

                    self.stack.push(Values::Bool(!v));
                }
            }
        }
    }

    fn read_byte(&mut self) -> CosmoResult<u16> {
        let b = self.chunk.code.get(self.ip);

        let Some(b) = b else {
            return Err(CosmoErr::Vm(VmErr::NotFound {
                message: format!("nothing was found at the index '{}'", self.ip),
            }));
        };

        self.ip += 1;

        Ok(*b)
    }

    pub fn pop_checked(&mut self) -> CosmoResult<Values> {
        let Some(v) = self.stack.pop() else {
            return Err(CosmoErr::Vm(VmErr::NotFound {
                message: "value was not found on the stack!".to_string(),
            }));
        };

        Ok(v)
    }
}
