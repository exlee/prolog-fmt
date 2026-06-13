use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use crate::clause::{AnalyzedItem, Clause, Comment, group_clauses};

#[derive(Debug, Default)]
struct Args {
    input: Option<PathBuf>,
    write: bool,
    debug: bool,
}

pub async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("prolog-fmt: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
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

    if args.debug {
        let debug = tokio::task::spawn_blocking(move || render_debug(&source))
            .await
            .map_err(|error| format!("analysis task failed: {error}"))??;
        return io::stderr()
            .write_all(debug.as_bytes())
            .map_err(|error| format!("cannot write debug output: {error}"));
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

fn render_debug(source: &str) -> Result<String, String> {
    let items = group_clauses(source);
    let mut output = Vec::new();

    writeln!(&mut output, "items: {}", items.len()).map_err(|error| error.to_string())?;
    for (index, item) in items.iter().enumerate() {
        match item {
            AnalyzedItem::Clause(clause) => print_clause(&mut output, index, clause)?,
            AnalyzedItem::Group(group) => {
                writeln!(
                    output,
                    "\n=== item {}: facts {}/{} group, continuation={} ===",
                    index + 1,
                    group.signature.name,
                    group.signature.arity,
                    group.continuation
                )
                .map_err(|error| error.to_string())?;
                for item in &group.items {
                    match item {
                        crate::clause::ClauseGroupItem::Clause(clause) => {
                            print_clause(&mut output, index, clause)?;
                        }
                        crate::clause::ClauseGroupItem::Comment(comment) => {
                            print_comment(&mut output, comment)?;
                        }
                    }
                }
            }
            AnalyzedItem::Comments(group) => {
                writeln!(output, "\n=== item {}: comments ===", index + 1)
                    .map_err(|error| error.to_string())?;
                for comment in &group.comments {
                    print_comment(&mut output, comment)?;
                }
            }
        }
    }

    String::from_utf8(output).map_err(|error| error.to_string())
}

fn print_clause(output: &mut impl Write, index: usize, clause: &Clause<'_>) -> Result<(), String> {
    writeln!(
        output,
        "\n--- item {}: {} clause, continuation={} (lines {}-{}) ---\n{}",
        index + 1,
        clause.kind.label(),
        clause.continuation,
        clause.start_line,
        clause.end_line,
        clause.text.trim()
    )
    .map_err(|error| error.to_string())
}

fn print_comment(output: &mut impl Write, comment: &Comment<'_>) -> Result<(), String> {
    writeln!(
        output,
        "\n--- {} comment (lines {}-{}) ---\n{}",
        comment.kind.label(),
        comment.line,
        comment.end_line,
        comment.text
    )
    .map_err(|error| error.to_string())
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
