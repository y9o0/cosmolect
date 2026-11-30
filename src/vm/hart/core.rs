use super::*;

pub struct Vm {
    chunk: Chunk,
    stack: Vec<Values>,
    ip: usize,
}

impl Vm {
    pub fn new() -> Self {
        Self {
            chunk: Chunk::new(),
            ip: 0,
            stack: Vec::new(),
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

                    self.stack.push(Values::Number(constant.to_num()));
                }

                OpCodes::Add => {
                    let rhs = self.pop_checked()?.to_num();
                    let lhs = self.pop_checked()?.to_num();

                    self.stack.push(Values::Number(rhs + lhs));
                }
                OpCodes::Subtract => {
                    let rhs = self.pop_checked()?.to_num();
                    let lhs = self.pop_checked()?.to_num();

                    self.stack.push(Values::Number(rhs - lhs));
                }
                OpCodes::Multiply => {
                    let rhs = self.pop_checked()?.to_num();
                    let lhs = self.pop_checked()?.to_num();

                    self.stack.push(Values::Number(rhs * lhs));
                }
                OpCodes::Divide => {
                    let rhs = self.pop_checked()?.to_num();
                    let lhs = self.pop_checked()?.to_num();

                    self.stack.push(Values::Number(rhs / lhs));
                }
                OpCodes::Print => {
                    let v = self.pop_checked()?.to_num();

                    println!("{}", v)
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

    fn pop_checked(&mut self) -> CosmoResult<Values> {
        let Some(v) = self.stack.pop() else {
            return Err(CosmoErr::Vm(VmErr::NotFound {
                message: "value was not found on the stack!".to_string(),
            }));
        };

        Ok(v)
    }
}
