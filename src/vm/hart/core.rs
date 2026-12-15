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
                OpCodes::EqualEqual => self.binary("==")?,
                OpCodes::NotEqual => self.binary("!=")?,
                OpCodes::Factorial => self.postfix("!")?,
                OpCodes::Abs => {
                    let v = self
                        .pop_checked()?
                        .to_num()
                        .expect("Expected a number, but found none!");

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
                    let index = self
                        .pop_checked()?
                        .to_num()
                        .expect("Expected an index, but found none!");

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

                OpCodes::As => {
                    let target = self.pop_checked()?;
                    let v = self.pop_checked()?;

                    if let (Some(v), Some(target)) = (v.to_num(), target.to_str()) {
                        self.convert(v, &target)?;
                    }
                }
            }
        }
    }

    fn read_byte(&mut self) -> CosmoResult<u8> {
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
