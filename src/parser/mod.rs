use crate::lexer::Token;
use chumsky::pratt::*;
use chumsky::{input::ValueInput, prelude::*};

#[derive(Debug, Clone)]
pub struct Program<'src> {
    pub decls: Vec<Decl<'src>>,
}

#[derive(Debug, Clone)]
pub enum Decl<'src> {
    Use {
        path: &'src str,
        alias: &'src str,
    },
    Binding {
        identifier: &'src str,
        type_annotation: Option<&'src str>,
        patterns: Vec<Pattern<'src>>,
        value: Expr<'src>,
    },
}

#[derive(Debug, Clone)]
pub enum Pattern<'src> {
    Number(f64),
    Boolean(bool),
    Variable(&'src str),
    Wildcard,
    Tuple(Vec<Pattern<'src>>),
    Error,
}

#[derive(Debug, Clone)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    NotEq,
    Lt,
    Gt,
    Lte,
    Gte,
}

#[derive(Clone, Debug)]
pub enum Expr<'src> {
    Number(f64),
    Boolean(bool),
    Str(&'src str),
    Identifier(&'src str),
    Record(Vec<(&'src str, Expr<'src>)>),
    List(Vec<Expr<'src>>),
    Binary(Box<Expr<'src>>, BinaryOp, Box<Expr<'src>>),
    FieldAccess(Box<Expr<'src>>, &'src str),
    RecordWith(Box<Expr<'src>>, Vec<(&'src str, Expr<'src>)>),
    Let {
        name: &'src str,
        rhs: Box<Expr<'src>>,
        then: Box<Expr<'src>>,
    },
    If {
        cond: Box<Expr<'src>>,
        then_branch: Box<Expr<'src>>,
        else_branch: Box<Expr<'src>>,
    },
    Lambda {
        params: Vec<&'src str>,
        body: Box<Expr<'src>>,
    },
    Application {
        func: Box<Expr<'src>>,
        args: Vec<Expr<'src>>,
    },
}

pub fn parser<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Program<'src>, extra::Err<Rich<'tokens, Token<'src>>>>
where
    I: ValueInput<'tokens, Token = Token<'src>, Span = SimpleSpan>,
{
    parser_decl()
        .repeated()
        .collect()
        .map(|decls| Program { decls })
        .labelled("program")
}

pub fn parser_decl<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Decl<'src>, extra::Err<Rich<'tokens, Token<'src>>>>
where
    I: ValueInput<'tokens, Token = Token<'src>, Span = SimpleSpan>,
{
    let use_decl = just(Token::Use)
        .ignore_then(select! { Token::String(path) => path })
        .then_ignore(just(Token::As))
        .then(select! { Token::Identifier(alias) => alias })
        .map(|(path, alias)| Decl::Use { path, alias });

    let expr_parser = parser_expr();

    let pattern_parser = parser_pattern()
        .repeated()
        .collect::<Vec<_>>()
        .map(|idents| idents)
        .or_not();

    let binding_decl = select! { Token::Identifier(ident) => {
        ident
    } }
    .then(pattern_parser)
    .then_ignore(just(Token::Assign))
    .then(expr_parser)
    .then_ignore(just(Token::SemiColon))
    .map(|((ident, pattern), expr)| Decl::Binding {
        identifier: ident,
        type_annotation: None,
        patterns: pattern.unwrap_or(vec![]),
        value: expr,
    });

    use_decl.or(binding_decl)
}

pub fn parser_pattern<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Pattern<'src>, extra::Err<Rich<'tokens, Token<'src>>>>
where
    I: ValueInput<'tokens, Token = Token<'src>, Span = SimpleSpan>,
{
    select! {
        Token::Identifier(variable_name) => {
            Pattern::Variable(variable_name)
        },
        Token::Boolean(boolean) => {
            Pattern::Boolean(boolean == "true")
        }
    }
}

pub fn parser_expr<'tokens, 'src: 'tokens, I>()
-> impl Parser<'tokens, I, Expr<'src>, extra::Err<Rich<'tokens, Token<'src>>>>
where
    I: ValueInput<'tokens, Token = Token<'src>, Span = SimpleSpan>,
{
    recursive(|expr| {
        let atom = select! {
            Token::Number(n) => Expr::Number(n.parse().unwrap()),
            Token::Boolean(b) => Expr::Boolean(b == "true"),
            Token::String(s) => Expr::Str(s),
            Token::Identifier(ident) => Expr::Identifier(ident),
        };

        let record_expr = select! {Token::Identifier(ident) => ident}
            .then_ignore(just(Token::Assign))
            .then(expr.clone())
            .separated_by(just(Token::Comma))
            .allow_trailing()
            .collect::<Vec<_>>()
            .map(|records| records)
            .delimited_by(just(Token::CurlyOpen), just(Token::CurlyClose))
            .map(|records| Expr::Record(records));

        let primary = atom.or(record_expr);

        primary.pratt((
            infix(left(1), just(Token::Add), |l, _, r, _| {
                Expr::Binary(Box::new(l), BinaryOp::Add, Box::new(r))
            }),
            infix(left(2), just(Token::Mul), |l, _, r, _| {
                Expr::Binary(Box::new(l), BinaryOp::Mul, Box::new(r))
            }),
        ))
    })
}
