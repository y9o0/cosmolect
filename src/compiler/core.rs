use super::*;

pub struct Parser {
    tokens: Vec<Token>,
    pub pointers: Pointers,
    pub chunk: Chunk,
    pub tracker: Tracker,
}

pub struct Tracker {
    pub var: Var,
    pub consts: Const,
}

pub struct Var {
    pub gv_table: HashMap<String, usize>,
    pub counter: usize,
    pub units: Vec<Units>,
    pub tags: Vec<TypeTags>,
}

pub struct Const {
    pub consts_table: HashMap<String, usize>,
    pub const_contant: Vec<(Units, TypeTags, LowExpr)>,
    pub counter: usize,
}

impl Var {
    pub fn new() -> Self {
        Self {
            gv_table: HashMap::new(),
            counter: 0,
            units: Vec::new(),
            tags: Vec::new(),
        }
    }
}

impl Const {
    pub fn new() -> Self {
        Self {
            consts_table: HashMap::new(),
            const_contant: Vec::new(),
            counter: 0,
        }
    }
}

impl Tracker {
    pub fn new() -> Self {
        Self {
            var: Var::new(),
            consts: Const::new(),
        }
    }
}

pub struct Pointers {
    pub current: Token,
    pub previous: Token,
    pub line: usize,
}

impl Pointers {
    pub fn new() -> Self {
        Self {
            current: Token::none(),
            previous: Token::none(),
            line: 0,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TypeTags {
    Number,
    Bool,
}

impl TypeTags {
    pub fn is_bool(&self) -> bool {
        match self {
            Self::Bool => true,
            _ => false,
        }
    }
}

impl ToString for TypeTags {
    fn to_string(&self) -> String {
        let result = match self {
            Self::Bool => "Bool",
            Self::Number => "Number",
        };

        result.to_string()
    }
}

pub fn compile(source: &str) -> CosmoResult<()> {
    let scanner = Scanner::new(source.to_string()).scan()?;
    let mut parser = Parser::new(scanner);
    let chunk = Chunk::new();

    parser.chunk = chunk;

    let mut lowered_stmt = Vec::new();
    while parser.peek()?.token_type != TokenType::Eof {
        let hir = parser.parse_stmt()?;
        let lowered = parser.to_lower_stmt(hir)?;
        lowered_stmt.push(lowered);
    }

    for le in lowered_stmt {
        parser.generate_stmt(le)?;
    }

    parser.emit_byte(OpCodes::Return);

    let chunk = parser.chunk;
    Vm::new().interpret(chunk)?;

    Ok(())
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens: tokens,
            pointers: Pointers::new(),
            chunk: Chunk::new(),
            tracker: Tracker::new(),
        }
    }

    pub fn advance(&mut self) -> CosmoResult<()> {
        let Some(index) = self.tokens.get_mut(self.pointers.line as usize) else {
            return Err(CosmoErr::Parse(ParseErr::Unexpected {
                at: self.pointers.line,
                message: "Couldn't advance the pointer".to_string(),
            }));
        };

        self.pointers.previous = std::mem::take(&mut self.pointers.current);
        self.pointers.current = std::mem::take(index);

        self.pointers.line += 1;

        Ok(())
    }

    pub fn peek(&self) -> CosmoResult<&Token> {
        let index = self.pointers.line;

        let Some(tok) = self.tokens.get(index) else {
            return Err(Parse(ParseErr::Unexpected {
                at: self.pointers.line,
                message: format!("Couldn't peek at {}", index),
            }));
        };

        Ok(tok)
    }

    pub fn expect(&mut self, expected: TokenType) -> CosmoResult<()> {
        let found = self.peek()?.token_type;

        if found != expected {
            return Err(Parse(ParseErr::Expected {
                exp: expected,
                found: found,
            }));
        }

        self.advance()
    }
}
