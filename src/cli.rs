use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use crate::clause::{
    Clause, Comment, Document, Entry, ExploreOptions, Group, explore_document_with_options,
    explore_document,
};

#[derive(Debug, Default)]
struct Args {
    input: Option<PathBuf>,
    write: bool,
    debug: bool,
    swi: bool,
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
        let options = ExploreOptions { swi: args.swi };
        let debug = tokio::task::spawn_blocking(move || render_debug(&source, options))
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
            "--swi" => parsed.swi = true,
            "-h" | "--help" => {
                println!(
                    "Usage: prolog-fmt [OPTIONS] [FILE]\n\nOptions:\n  -w, --write  Write result to FILE\n  -d, --debug  Show detected clauses\n      --swi    Enable SWI-Prolog extensions\n  -h, --help   Print help"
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

fn render_debug(source: &str, options: ExploreOptions) -> Result<String, String> {
    let document = if options == ExploreOptions::default() {
        explore_document(source)
    } else {
        explore_document_with_options(source, options)
    };
    let mut output = Vec::new();

    print_document(&mut output, &document)?;
    String::from_utf8(output).map_err(|error| error.to_string())
}

fn print_document(output: &mut impl Write, document: &Document<'_>) -> Result<(), String> {
    writeln!(output, "entries: {}", document.entries.len()).map_err(|error| error.to_string())?;
    for (index, entry) in document.entries.iter().enumerate() {
        match entry {
            Entry::Clause(clause) => print_clause(output, index, clause)?,
            Entry::Group(group) => match group {
                Group::Continuous(group) => {
                    writeln!(
                        output,
                        "\n=== entry {}: continuous group ({} clauses) ===",
                        index + 1,
                        group.clauses.len()
                    )
                    .map_err(|error| error.to_string())?;
                    for clause in &group.clauses {
                        print_clause(output, index, clause)?;
                    }
                }
                Group::Split(group) => {
                    writeln!(
                        output,
                        "\n=== entry {}: split group ({} continuous groups) ===",
                        index + 1,
                        group.groups.len()
                    )
                    .map_err(|error| error.to_string())?;
                }
            },
            Entry::Comment(comment) => print_comment(output, index, comment)?,
        }
    }
    Ok(())
}

fn print_clause(output: &mut impl Write, index: usize, clause: &Clause<'_>) -> Result<(), String> {
    let span = clause.span();
    writeln!(
        output,
        "\n--- entry {}: {} clause (lines {}-{}) ---\n{}",
        index + 1,
        clause.label(),
        span.start_line,
        span.end_line,
        clause.source().trim()
    )
    .map_err(|error| error.to_string())
}

fn print_comment(
    output: &mut impl Write,
    index: usize,
    comment: &Comment<'_>,
) -> Result<(), String> {
    let span = comment.span();
    writeln!(
        output,
        "\n--- entry {}: {} comment (lines {}-{}) ---{}",
        index + 1,
        comment.label(),
        span.start_line,
        span.end_line,
        comment
            .source()
            .map_or_else(String::new, |source| format!("\n{source}"))
    )
    .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_flags_and_file() {
        let args = parse_args([
            "-d".into(),
            "input.pl".into(),
            "--write".into(),
            "--swi".into(),
        ])
        .unwrap();

        assert!(args.debug);
        assert!(args.write);
        assert!(args.swi);
        assert_eq!(args.input, Some(PathBuf::from("input.pl")));
    }
}
