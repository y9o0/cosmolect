use std::fmt;

use crate::compiler::Dimensions;

pub type Value = (String, Dimensions);

pub enum Warnings {
    Unmeaningful { v1: Value, op: String, v2: Value },
}

impl fmt::Display for Warnings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unmeaningful { v1, op, v2 } => write!(
                f,
                "Warning: the result of the operation '{}' was unmeaningful",
                format!("{}:{:?} {} {}:{:?}", v1.0, v1.1, op, v2.0, v2.1)
            ),
        }
    }
}
