use super::*;

impl Parser {
    pub fn emit_byte(&mut self, byte: OpCodes) {
        self.chunk.write(byte.to_num());
    }

    #[allow(warnings)]
    pub fn emit_bytes(&mut self, byte1: OpCodes, byte2: OpCodes) {
        self.emit_byte(byte1);
        self.emit_byte(byte2);
    }

    fn emit_raw_byte(&mut self, byte: u8) {
        self.chunk.write(byte);
    }

    pub fn emit_constant(&mut self, value: Values) {
        self.emit_byte(OpCodes::Constant);

        let index = self.chunk.constants.add(value);

        self.emit_raw_byte(index as u8);
    }
}
