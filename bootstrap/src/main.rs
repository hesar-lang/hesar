mod ast;
mod cli;
mod codegen;
mod frontend;

use cli::*;
use std::fs;
#[allow(unused)]
use std::process::{self, Command as ProcCommand};
use std::time;

use codegen::compile_to_obj;
use frontend::lexer::Lexer;
use frontend::parser::Parser;

fn main() {
    let start = time::Instant::now();
    let cmd = match cli::parse_args() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: {err}\n");
            cli::print_help();
            process::exit(1);
        }
    };

    match cmd {
        Command::Help => cli::print_help(),
        Command::Version => cli::print_version(),
        Command::Build {
            input,
            output,
            emit_obj,
        } => {
            compile(&input, &output, emit_obj);
        }
        Command::Run { input } => {
            // Same compile+link into a temp binary path, then:
            // let status = ProcCommand::new(&bin_path).status().unwrap();
            // process::exit(status.code().unwrap_or(1));
            let _ = input;
        }
    }
    let compile_time = start.elapsed();
    println!("Compiled in {:?}", compile_time);
}

fn compile(input: &str, output: &str, emit_obj: bool) {
            let src = fs::read_to_string(&input).unwrap_or_else(|e| {
                eprintln!("failed to read '{input}': {e}");
                process::exit(1);
            });

            let lexer = Lexer::new(&src);
            let mut parser = Parser::new(lexer);

            let program = parser.parse_program();

            if !parser.errors.is_empty() {
                eprintln!("Error: ");
                for err in &parser.errors {
                    println!("  -> {}", err);
                }
            } else {
                let obj = compile_to_obj(&program).expect("codegen failed");
                if emit_obj {
                    codegen::linker::write_and_link(&obj, &format!("{:?}.o", output), &output).expect("link failed");
                } else {
                    codegen::linker::write_and_link(&obj, "out.o", "out").expect("link failed");
                }
                println!("Built ./out successfully!");
            }
}
