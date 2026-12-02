use super::*;

pub enum OpCodes {
    Return,
    Constant,

    Add,
    Subtract,
    Multiply,
    Divide,
    Negate,
    Abs,

    DefGlobal,
    GetGlobal,

    Print,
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
            3 => OpCodes::Subtract,
            4 => OpCodes::Multiply,
            5 => OpCodes::Divide,
            6 => OpCodes::Print,
            7 => OpCodes::Negate,
            8 => OpCodes::Abs,
            9 => OpCodes::DefGlobal,
            10 => OpCodes::GetGlobal,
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
            OpCodes::Subtract => 3,
            OpCodes::Multiply => 4,
            OpCodes::Divide => 5,
            OpCodes::Print => 6,
            OpCodes::Negate => 7,
            OpCodes::Abs => 8,
            OpCodes::DefGlobal => 9,
            OpCodes::GetGlobal => 10,
        }
    }
}
