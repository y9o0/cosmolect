use std::fmt;

#[derive(Clone, PartialEq, PartialOrd)]
pub enum Values {
    Number(f64),
    Bool(bool),
}

impl fmt::Display for Values {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => write!(f, "{}", n),
            Self::Bool(b) => write!(f, "{}", b),
        }
    }
}

impl Default for Values {
    fn default() -> Self {
        Self::Number(0.0)
    }
}

impl Values {
    pub fn to_num(&self) -> Option<f64> {
        match self {
            Self::Number(x) => Some(*x),
            _ => None,
        }
    }

    pub fn to_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(x) => Some(*x),
            _ => None,
        }
    }
}

pub struct ValuesPool {
    pub(in crate::vm) pool: Vec<Values>,
}

impl ValuesPool {
    pub fn new() -> Self {
        Self { pool: Vec::new() }
    }

    pub fn add(&mut self, value: Values) -> usize {
        self.pool.push(value);
        let index = self.pool.len() - 1;
        index
    }
}
