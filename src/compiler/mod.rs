mod codegen;
mod core;
mod emit;
mod exprs;
mod pratt;
mod sema;

use crate::error::{CodegenErr, CosmoErr, CosmoResult, ParseErr};
use crate::scanner::{Token, core::Scanner};
use codegen::core::Codgen;
pub use core::{Parser, compile};

use crate::vm::{Chunk, OpCodes, Values, Vm};
use crate::{error::CosmoErr::Parse, scanner::TokenType};
use sema::{HirExpr, LowExpr};
