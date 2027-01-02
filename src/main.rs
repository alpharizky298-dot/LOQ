use std::{env, fs, process::ExitCode};

use loq::{analyze, Interpreter, Lexer, Parser};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else { usage(); return ExitCode::from(2); };
    let Some(path) = args.next() else { usage(); return ExitCode::from(2); };
    if args.next().is_some() { usage(); return ExitCode::from(2); }

    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("loq: cannot read {path}: {error}");
            return ExitCode::from(2);
        }
    };

    let (tokens, lexical_errors) = Lexer::new(&source).tokenize();
    if !lexical_errors.is_empty() {
        for error in lexical_errors { eprintln!("lex error: {error}"); }
        return ExitCode::from(1);
    }

    match command.as_str() {
        "tokenize" => {
            for token in tokens { println!("{token}"); }
            ExitCode::SUCCESS
        }
        "parse" | "check" | "run" => {
            let (program, errors) = Parser::new(tokens).parse();
            if !errors.is_empty() {
                for error in errors { eprintln!("parse error: {error}"); }
                return ExitCode::from(1);
            }
            if command == "parse" {
                println!("{program:#?}");
                return ExitCode::SUCCESS;
            }
            let semantic_errors = analyze(&program);
            if !semantic_errors.is_empty() {
                for error in semantic_errors { eprintln!("{error}"); }
                return ExitCode::from(1);
            }
            if command == "check" {
                println!("LOQ: no semantic errors found");
                return ExitCode::SUCCESS;
            }
            match Interpreter::new().execute(&program) {
                Ok(values) => {
                    for value in values { println!("{value}"); }
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(1)
                }
            }
        }
        _ => { usage(); ExitCode::from(2) }
    }
}

fn usage() {
    eprintln!("LOQ — modern general-purpose language\nUsage: loq tokenize <file.loq> | loq parse <file.loq> | loq check <file.loq> | loq run <file.loq>");
}
