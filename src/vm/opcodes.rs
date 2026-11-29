use super::*;

pub enum OpCodes {
    Return,
    Constant,

    Add,
}

pub trait OpCode {
    fn to_opcode(self) -> CosmoResult<OpCodes>;
}

impl OpCode for u8 {
    fn to_opcode(self) -> CosmoResult<OpCodes> {
        Ok(match self {
            0 => OpCodes::Return,
            1 => OpCodes::Constant,
            2 => OpCodes::Add,
            _ => {
                return Err(CosmoErr::Vm(VmErr::Unrecognized {
                    message: format!(""),
                }));
            }
        })
    }
}

impl OpCodes {
    pub fn to_num(&self) -> u8 {
        match self {
            OpCodes::Return => 0,
            OpCodes::Constant => 1,
            OpCodes::Add => 2,
        }
    }
}
