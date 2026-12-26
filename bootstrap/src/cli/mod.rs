use std::env;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Build {
        input: String,
        output: String,
        emit_obj: bool,
    },
    Run {
        input: String,
    },
    Help,
    Version,
}

pub fn parse_args() -> Result<Command, String> {
    parse_args_from(env::args().skip(1))
}

pub fn parse_args_from<I>(mut args: I) -> Result<Command, String>
where
    I: Iterator<Item = String>,
{
    let Some(cmd) = args.next() else {
        return Ok(Command::Help);
    };

    match cmd.as_str() {
        "-h" | "--help" | "help" => Ok(Command::Help),
        "-v" | "--version" | "version" => Ok(Command::Version),

        "build" => {
            let mut input: Option<String> = None;
            let mut output: Option<String> = None;
            let mut emit_obj = false;

            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "-o" | "--output" => {
                        let out = args
                            .next()
                            .ok_or_else(|| "missing path after '-o'".to_string())?;
                        output = Some(out);
                    }
                    "--emit-obj" => emit_obj = true,
                    flag if flag.starts_with('-') => {
                        return Err(format!("unknown flag '{flag}'"));
                    }
                    path => {
                        if input.is_some() {
                            return Err(format!("unexpected argument '{path}'"));
                        }
                        input = Some(path.to_string());
                    }
                }
            }

            let input = input.ok_or_else(|| "missing input '.hr' file".to_string())?;
            let output = output.unwrap_or_else(|| default_output_name(&input, emit_obj));

            Ok(Command::Build {
                input,
                output,
                emit_obj,
            })
        }

        "run" => {
            let input = args
                .next()
                .ok_or_else(|| "missing input '.hr' file".to_string())?;
            if let Some(extra) = args.next() {
                return Err(format!("unexpected argument '{extra}'"));
            }
            Ok(Command::Run { input })
        }

        other => Err(format!("unknown command '{other}'")),
    }
}

fn default_output_name(input: &str, emit_obj: bool) -> String {
    let stem = Path::new(input)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("out");

    if emit_obj {
        format!("{stem}.o")
    } else {
        stem.to_string()
    }
}

pub fn print_help() {
    println!(
        "\
Hesar Compiler (Bootstrap)

USAGE:
    hesar <COMMAND> [OPTIONS]

COMMANDS:
    build <file.hr> [-o <out>] [--emit-obj]   Compile a .hr file into an executable (or .o)
    run <file.hr>                             Compile and immediately execute a .hr file
    help                                      Show this help message
    version                                   Print compiler version"
    );
}

pub fn print_version() {
    println!("hesarc bootstrap {}", env!("CARGO_PKG_VERSION"));
}
