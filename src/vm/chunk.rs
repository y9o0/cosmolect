use super::*;

pub struct Chunk {
    pub code: Vec<u8>,
    pub constants: ValuesPool,
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            code: Vec::new(),
            constants: ValuesPool::new(),
        }
    }

    pub fn write(&mut self, byte: u8) {
        self.code.push(byte);
    }
}
