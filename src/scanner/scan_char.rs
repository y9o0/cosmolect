use crate::error::CosmoErr::Scan;

use super::*;

impl Scanner {
    pub fn scan_char(&mut self) -> CosmoResult<()> {
        let c = self.advance()?;

        match c {
            '+' => {
                if self.match_next('-') {
                    self.add_token(TokenType::PlusMinus);
                } else {
                    self.add_token(TokenType::Plus)
                }
            }
            '-' => self.add_token(TokenType::Minus),
            '*' => self.add_token(TokenType::Asterisk),
            '/' => self.add_token(TokenType::Slash),
            '±' => self.add_token(TokenType::PlusMinus),
            '#' => {
                while self.peek(0)? != '\n' && !self.is_at_end() {
                    self.advance()?;
                }
            }
            ';' => self.add_token(TokenType::Semicolon),
            '(' => self.add_token(TokenType::LeftParenthesis),
            ')' => self.add_token(TokenType::RightParenthesis),
            '|' => self.add_token(TokenType::Pipe),
            '=' => self.add_token(TokenType::Equal),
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
