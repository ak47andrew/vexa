pub mod steps;
pub mod visualizations;

use std::env::args;
use std::fs::{read_to_string, write};
use std::process::{Command, ExitCode};
use crate::steps::parser;
use crate::visualizations::ast_tree::ast_to_dot;

fn main() -> ExitCode {
    // Step 0. Parsing args and getting source code
    let args = args().collect::<Vec<_>>();
    if args.len() < 2 {
        println!("Usage: {} <file.vxn>", args[0]);
        return ExitCode::FAILURE;
    }
    let source = read_to_string(args[1].clone()).unwrap();

    // Step 1. Parsing and lexing
    let asts = match parser::parser::Program(source.as_str()) {
        Ok(asts) => {
            asts
        },
        Err(e) => {
            println!("Error: {}", e);
            return ExitCode::FAILURE
        },
    };

    write("output.dot", ast_to_dot(&asts)).unwrap();
    Command::new("dot")
        .args(["-Tsvg", "output.dot", "-o", "ast.svg"])
        .output()
        .expect("Failed to execute dot. Is Graphviz installed?");
    for ast in asts {
        parser::print_ast(&ast, 0);
    }

    // Step 2. Typed AST

    ExitCode::SUCCESS
}
