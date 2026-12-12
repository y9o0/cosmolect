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
    LessThanEq,       // >=
    GreaterThanEq,    // <=
    EqualEqual,       // ==
    NotEqual,         // !=
    Colon,            // :

    Numbers,
    Identifier,

    Print, // Print
    Def,   // def

    Pi,    // π | pi
    Euler, // e
    Bang,  // !

    Mass,     // mass
    Speed,    // speed
    Momentum, // Momentum

    Eof,

    Nai,
}
