use std::fmt;

use crate::scanner::TokenType;
pub type CosmoResult<T> = std::result::Result<T, CosmoErr>;

#[derive(Debug, thiserror::Error)]
pub enum CosmoErr {
    Scan(ScanErr),
    Parse(ParseErr),
    CodeGen(CodegenErr),
    Vm(VmErr),
    Hir(HirErr),
}

impl fmt::Display for CosmoErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scan(x) => write!(f, "{}", x),
            Self::Parse(x) => write!(f, "{}", x),
            Self::CodeGen(x) => write!(f, "{}", x),
            Self::Vm(x) => write!(f, "{}", x),
            Self::Hir(x) => write!(f, "{}", x),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ScanErr {
    #[error("at : '{}',and due to '{}'", at, message)]
    NotFound { at: u32, message: String },
    #[error("at : '{}', and due to '{}' is unrecognized token!", at, token)]
    Unrecognized { at: u32, token: String },
    #[error(
        "at : '{}', and due to '{}' couldn't be parsed by the scanner!",
        at,
        txt
    )]
    Unconsumable { at: u32, txt: String },
}

#[derive(Debug, thiserror::Error)]
pub enum ParseErr {
    #[error("Unexpected : at -> '{}' due to -> '{}'", at, message)]
    Unexpected { at: usize, message: String },
    #[error("BadToken : found at -> '{}' and was -> '{:?}'", at, token)]
    BadToken { at: usize, token: TokenType },
    #[error("Expected '{:?}' but found '{:?}' instead!", exp, found)]
    Expected { exp: TokenType, found: TokenType },

    #[error("Illegal : {} at {}", message, line)]
    Illegal { message: String, line: usize },
}

#[derive(Debug, thiserror::Error)]
pub enum CodegenErr {
    #[error("BadToken : '{:?}'", token)]
    BadToken { token: TokenType },
}

#[derive(Debug, thiserror::Error)]
pub enum VmErr {
    #[error("Unrecognized : {}", message)]
    Unrecognized { message: String },
    #[error("NotFound : {}", message)]
    NotFound { message: String },
    #[error("Unexpected : {}", message)]
    Unexpected { message: String },
    #[error("Expected '{}' but found '{}' instead!", exp, found)]
    Expected { exp: String, found: String },
}

#[allow(warnings)]
#[derive(Debug, thiserror::Error)]
pub enum HirErr {
    #[error("NotFound : {}", message)]
    NotFound { message: String },
    #[error("the value '{}' already exist!", name)]
    AlreadyExists { name: String },
    #[error("BadToken : found at -> '{}' and was -> '{:?}'", at, token)]
    BadToken { at: usize, token: TokenType },
    #[error("Unrecognized : {} at line '{}'", message, line)]
    Unrecognized { message: String, line: usize },
    #[error("Illegal : {} at {}", message, line)]
    Illegal { message: String, line: usize },
    #[error("Unexpected : {}", message)]
    Unexpected { message: String },
    #[error("Expected '{}' but found '{}' instead!", exp, found)]
    Expected { exp: String, found: String },
    #[error("Incompatible: the value '{}' and '{}' are incompatible", v1, v2)]
    Incompatible { v1: String, v2: String },
}
