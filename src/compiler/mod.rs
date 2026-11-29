mod codegen;
mod core;
mod exprs;
mod pratt;

use crate::error::{CodegenErr, CosmoErr, CosmoResult, ParseErr};
use crate::scanner::{Token, core::Scanner};
use codegen::core::{Codgen, Gen};
pub use core::{Parser, compile};

use crate::{
    error::CosmoErr::Parse,
    scanner::TokenType,
    sema::{HirExpr, LowExpr},
};
