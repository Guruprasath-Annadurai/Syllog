mod ast;
mod environment;
mod interpreter;
mod lexer;
mod parser;
mod span;
mod token;
mod value;

use interpreter::Interpreter;
use lexer::Lexer;
use parser::Parser;
use std::env;
use std::fs;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let Some(path) = args.get(1) else {
        eprintln!("usage: syllog <file.syl> [--tokens|--ast]");
        return ExitCode::FAILURE;
    };

    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: could not read '{path}': {e}");
            return ExitCode::FAILURE;
        }
    };

    let (tokens, errors) = Lexer::new(&source).tokenize();

    if !errors.is_empty() {
        for err in &errors {
            eprintln!(
                "error: {} at line {}, col {}",
                err.message, err.span.line, err.span.col
            );
        }
        return ExitCode::FAILURE;
    }

    let show_tokens = args.iter().any(|a| a == "--tokens");
    if show_tokens {
        for token in &tokens {
            println!("{:>4}:{:<4} {:?}", token.span.line, token.span.col, token.kind);
        }
        return ExitCode::SUCCESS;
    }

    let (program, parse_errors) = Parser::new(tokens).parse_program();

    if !parse_errors.is_empty() {
        for err in &parse_errors {
            eprintln!(
                "error: {} (line {}, col {})",
                err.message, err.span.line, err.span.col
            );
        }
        return ExitCode::FAILURE;
    }

    let show_ast = args.iter().any(|a| a == "--ast");
    if show_ast {
        for item in &program.items {
            println!("{item:#?}");
        }
        return ExitCode::SUCCESS;
    }

    let mut interp = Interpreter::new(Box::new(std::io::stdout()));
    match interp.run(&program) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("runtime error: {} (line {}, col {})", e.message, e.span.line, e.span.col);
            ExitCode::FAILURE
        }
    }
}
