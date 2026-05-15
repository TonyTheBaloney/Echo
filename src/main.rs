use std::{env};
use chumsky::{
input::Stream, prelude::*
};
use logos::Logos;

use crate::{lexer::Token, runtime::Runtime};

mod lexer;
mod parser;
mod runtime;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <file>", args[0]);
        return;
    }

    let src: String = std::fs::read_to_string(&args[1]).expect("Failed to read file");

    // ── Lex ──────────────────────────────────────────────────────
    let tokens_iter = Token::lexer(&src).spanned().map( |(token, span)| match token {
        Ok(tok) => (tok, span.into()),
        Err(_) => (Token::Error, span.into()),
    } );


    let tokens_stream = Stream::from_iter(tokens_iter).map((0..src.len()).into(), |(t, s): (_, _)| (t, s));

    // Write out token stream
    match parser::parser().parse(tokens_stream).into_result() {
        Ok(program) => {
            let mut runtime = Runtime::new();
            let result: Result<(), String> = runtime.eval_program(program);
            match result {
                Ok(_) => {
                    for stack in runtime.function_stack {
                        println!("{:?}", stack);
                    }
                }
                Err(err) => println!("{}", err)
            }


            // Now we have an AST for the program, we can then parse all of the expressions by hand in runtime
        },
        Err(err) => eprintln!("Parse error: {:#?}", err),
    }

}