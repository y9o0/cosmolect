use std::{fs::read_to_string, path::Path};

use compiler::compile;

use crate::error::CosmoResult;

mod compiler;
mod error;
mod scanner;
mod vm;
mod warning;

fn main() -> CosmoResult<()> {
    let path = std::env::args().nth(1);
    let mut code = String::new();

    if let Some(x) = path {
        let x = Path::new(&x);
        code = read_to_string(x).unwrap();
    }

    compile(&code)?;

    Ok(())
}
