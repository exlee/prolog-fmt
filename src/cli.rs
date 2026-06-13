use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use crate::clause::{Clause, Comment, find_comments, split_clauses};

#[derive(Debug, Default)]
struct Args {
    input: Option<PathBuf>,
    write: bool,
    debug: bool,
}

pub fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("prolog-fmt: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args = parse_args(env::args().skip(1))?;
    let source = match &args.input {
        Some(path) => fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?,
        None => {
            let mut source = String::new();
            io::stdin()
                .read_to_string(&mut source)
                .map_err(|error| format!("cannot read standard input: {error}"))?;
            source
        }
    };

    let clauses = split_clauses(&source);
    if args.debug {
        return print_debug(&clauses, &find_comments(&source));
    }

    if args.write {
        let path = args
            .input
            .as_ref()
            .ok_or_else(|| "--write requires an input file".to_owned())?;
        fs::write(path, &source)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    } else {
        io::stdout()
            .write_all(source.as_bytes())
            .map_err(|error| format!("cannot write standard output: {error}"))?;
    }

    Ok(())
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args::default();

    for arg in args {
        match arg.as_str() {
            "-w" | "--write" => parsed.write = true,
            "-d" | "--debug" => parsed.debug = true,
            "-h" | "--help" => {
                println!(
                    "Usage: prolog-fmt [OPTIONS] [FILE]\n\nOptions:\n  -w, --write  Write result to FILE\n  -d, --debug  Show detected clauses\n  -h, --help   Print help"
                );
                std::process::exit(0);
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option: {arg}")),
            _ if parsed.input.is_some() => {
                return Err("only one input file is supported".to_owned());
            }
            _ => parsed.input = Some(PathBuf::from(arg)),
        }
    }

    if parsed.write && parsed.input.is_none() {
        return Err("--write requires an input file".to_owned());
    }

    Ok(parsed)
}

fn print_debug(clauses: &[Clause<'_>], comments: &[Comment<'_>]) -> Result<(), String> {
    let stderr = io::stderr();
    let mut output = stderr.lock();

    writeln!(
        output,
        "clauses: {}, comments: {}",
        clauses.len(),
        comments.len()
    )
    .map_err(|error| error.to_string())?;
    for comment in comments {
        writeln!(
            output,
            "\n--- {} comment (line {}) ---\n{}",
            comment.kind.label(),
            comment.line,
            comment.text
        )
        .map_err(|error| error.to_string())?;
    }
    for (index, clause) in clauses.iter().enumerate() {
        writeln!(
            output,
            "\n--- clause {}: {} (lines {}-{}) ---\n{}",
            index + 1,
            clause.kind.label(),
            clause.start_line,
            clause.end_line,
            clause.text.trim()
        )
        .map_err(|error| error.to_string())?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_flags_and_file() {
        let args = parse_args(["-d".into(), "input.pl".into(), "--write".into()]).unwrap();

        assert!(args.debug);
        assert!(args.write);
        assert_eq!(args.input, Some(PathBuf::from("input.pl")));
    }
}
