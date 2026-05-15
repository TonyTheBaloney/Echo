use std::fmt::{self, Display};

use logos::Logos;

#[derive(Logos, Debug, PartialEq, Clone)]
pub enum Token<'src> {
    Error,

    #[regex(r"[+-]?([0-9]*[.])?[0-9]+")]
    Number(&'src str),

    // Boolean literals
    #[regex(r"true|false")]
    Boolean(&'src str),

    #[regex(r#""([^"\\]|\\.)*""#)]
    String(&'src str),

    // Operators
    #[token("=")]
    Assign,

    #[token("+")]
    Add,
    #[token("-")]
    Sub,
    #[token("*")]
    Mul,
    #[token("/")]
    Div,
    #[token("%")]
    Mod,
    #[token("==")]
    Eq,
    #[token("!=")]
    Neq,
    #[token("<")]
    Lt,
    #[token(">")]
    Gt,
    #[token("<=")]
    Leq,
    #[token(">=")]
    Geq,
    #[token("&&")]
    And,
    #[token("||")]
    Or,
    #[token("!")]
    Not,

    // Control characters
    #[token("(")]
    RoundOpen,
    #[token(")")]
    RoundClose,
    #[token("{")]
    CurlyOpen,
    #[token("}")]
    CurlyClose,
    #[token("[")]
    SquareOpen,
    #[token("]")]
    SquareClose,
    #[token(",")]
    Comma,
    #[token(";")]
    SemiColon,

    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Identifier(&'src str),

    #[token("if")]
    If,

    #[token("let")]
    Let,

    #[token("in")]
    In,

    #[token("then")]
    Then,

    #[token("else")]
    Else,

    #[token("use")]
    Use,

    #[token("as")]
    As,

    #[token("with")]
    With,

    #[token("schema")]
    Schema,

    #[regex(r"[ \t\f\n]+", logos::skip)]
    Whitespace,
    #[regex(r"--[^\n]*", logos::skip, allow_greedy = true)]
    Comments,
}

impl Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Identifier(s) => write!(f, "{s}"),
            Token::Number(n) => write!(f, "{n}"),
            Token::Boolean(b) => write!(f, "{b}"),
            Token::String(s) => write!(f, "\"{s}\""),
            Token::If => write!(f, "if"),
            Token::Let => write!(f, "let"),
            Token::In => write!(f, "in"),
            Token::Then => write!(f, "then"),
            Token::Else => write!(f, "else"),
            Token::Use => write!(f, "use"),
            Token::As => write!(f, "as"),
            Token::With => write!(f, "with"),
            Token::Schema => write!(f, "schema"),
            Token::Error => write!(f, "<error>"),
            Token::Whitespace => write!(f, "<whitespace>"),
            Token::Assign => write!(f, "="),
            Token::Comma => write!(f, ","),
            Token::Add => write!(f, "+"),
            Token::Sub => write!(f, "-"),
            Token::Mul => write!(f, "*"),
            Token::Div => write!(f, "/"),
            Token::Mod => write!(f, "%"),
            Token::Eq => write!(f, "=="),
            Token::Neq => write!(f, "!="),
            Token::Lt => write!(f, "<"),
            Token::Gt => write!(f, ">"),
            Token::Leq => write!(f, "<="),
            Token::Geq => write!(f, ">="),
            Token::And => write!(f, "&&"),
            Token::Or => write!(f, "||"),
            Token::Not => write!(f, "!"),
            Token::RoundOpen => write!(f, "("),
            Token::RoundClose => write!(f, ")"),
            Token::CurlyOpen => write!(f, "{{"),
            Token::CurlyClose => write!(f, "}}"),
            Token::SquareOpen => write!(f, "["),
            Token::SquareClose => write!(f, "]"),
            Token::SemiColon => write!(f, ";"),
            Token::Comments => write!(f, "<comment>")
        }
    }
}
