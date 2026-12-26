use super::*;

#[derive(Debug)]
#[allow(warnings)]
pub struct Token {
    pub lexeme: String,
    pub token_type: TokenType,
    pub line: u32,
}

pub type TokenContent = (String, TokenType, u32);

impl Token {
    pub fn new(content: TokenContent) -> Self {
        Self {
            lexeme: content.0,
            token_type: content.1,
            line: content.2,
        }
    }

    pub fn none() -> Self {
        Self {
            lexeme: String::new(),
            token_type: TokenType::Nai,
            line: 0,
        }
    }
}

impl Default for Token {
    fn default() -> Self {
        Token::none()
    }
}

impl TokenType {
    pub fn is_comp(&self) -> bool {
        matches!(
            self,
            TokenType::LessThan
                | TokenType::LessThanEq
                | TokenType::GreaterThan
                | TokenType::GreaterThanEq
                | TokenType::EqualEqual
                | TokenType::NotEqual
        )
    }

    pub fn is_mconstants(&self) -> bool {
        matches!(self, TokenType::Pi | TokenType::Euler)
    }

    pub fn is_postfix(&self) -> bool {
        matches!(self, TokenType::Bang | TokenType::As)
    }

    pub fn is<T>(&self, expr: T) -> bool
    where
        T: FnOnce(&TokenType) -> bool,
    {
        expr(self)
    }
}

impl TokenType {
    pub fn to_string(&self) -> String {
        let result = match self {
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Caret => "^",
            Self::Slash => "/",
            Self::Asterisk => "*",
            Self::Bang => "!",

            _ => unimplemented!(
                "the token '{:?}' is unimplemented for the to_string methode!",
                self
            ),
        };

        result.to_string()
    }
}
