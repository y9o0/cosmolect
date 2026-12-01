#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum TokenType {
    Plus,             // +
    Minus,            // -
    Asterisk,         // *
    Slash,            // /
    PlusMinus,        // +- | ±
    Semicolon,        // ;
    LeftParenthesis,  // (
    RightParenthesis, // )
    Pipe,             // |

    Numbers,
    Identifier,

    Print, // Print

    Eof,

    Nai,
}
