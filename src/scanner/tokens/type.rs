#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum TokenType {
    Plus,             // +
    Minus,            // -
    Asterisk,         // *
    Slash,            // /
    Semicolon,        // ;
    LeftParenthesis,  // (
    RightParenthesis, // )
    Pipe,             // |
    Equal,            // =
    Caret,            // ^
    LessThan,         // <
    GreaterThan,      // >
    LessThanEq,       // <=
    GreaterThanEq,    // >=
    EqualEqual,       // ==
    NotEqual,         // !=
    Colon,            // :
    LeftBracket,      // [
    RightBracket,     // ]

    Numbers,
    Identifier,

    Print, // Print
    Let,   // let
    Const, // const

    Pi,    // π | pi
    Euler, // e
    Bang,  // !
    As,    // as

    True,  // true
    False, // false

    Eof,

    Nai,
}
