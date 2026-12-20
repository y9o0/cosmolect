use crate::error::CosmoErr::Scan;

use super::*;

impl Scanner {
    pub fn scan_char(&mut self) -> CosmoResult<()> {
        let c = self.advance()?;

        match c {
            '+' => self.add_token(TokenType::Plus),
            '-' => self.add_token(TokenType::Minus),
            '*' => self.add_token(TokenType::Asterisk),
            '/' => self.add_token(TokenType::Slash),
            '#' => {
                while self.peek(0)? != '\n' && !self.is_at_end() {
                    self.advance()?;
                }
            }
            ';' => self.add_token(TokenType::Semicolon),
            '(' => self.add_token(TokenType::LeftParenthesis),
            ')' => self.add_token(TokenType::RightParenthesis),
            '|' => self.add_token(TokenType::Pipe),
            '=' => {
                if self.match_next('=') {
                    self.add_token(TokenType::EqualEqual);
                } else {
                    self.add_token(TokenType::Equal)
                }
            }
            '[' => self.add_token(TokenType::LeftBracket),
            ']' => self.add_token(TokenType::RightBracket),
            ':' => self.add_token(TokenType::Colon),
            '^' => self.add_token(TokenType::Caret),
            '>' => {
                if self.match_next('=') {
                    self.add_token(TokenType::GreaterThan);
                } else {
                    self.add_token(TokenType::GreaterThanEq);
                }
            }
            '<' => {
                if self.match_next('=') {
                    self.add_token(TokenType::LessThan);
                } else {
                    self.add_token(TokenType::LessThanEq);
                }
            }
            '!' => {
                if self.match_next('=') {
                    self.add_token(TokenType::NotEqual);
                } else {
                    self.add_token(TokenType::Bang);
                }
            }
            x if x.is_numeric() => self.numbers()?,
            x if x.is_alphabetic() => self.keyword()?,
            ' ' | '\r' | '\t' | '\n' => {
                if c == '\n' {
                    self.pointers.line += 1
                }
            }
            _ => {
                return Err(Scan(ScanErr::Unrecognized {
                    at: self.pointers.line,
                    token: c.to_string(),
                }));
            }
        }

        Ok(())
    }
}
