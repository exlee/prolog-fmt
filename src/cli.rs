use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use crate::clause::{
    CHRPredicate, Clause, Comment, Document, Entry, ExploreOptions, Group, Predicate,
    explore_document, explore_document_with_options,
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
    let clauses: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Clause(clause) => Some(clause),
            _ => None,
        })
        .collect();
    let groups: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Group(group) => Some(group),
            _ => None,
        })
        .collect();
    let comments: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Comment(comment) => Some(comment),
            _ => None,
        })
        .collect();

    writeln!(output, "clauses: {}", clauses.len()).map_err(|error| error.to_string())?;
    for (index, clause) in clauses.into_iter().enumerate() {
        print_clause(output, index, clause)?;
    }

    writeln!(output, "\ngroups: {}", groups.len()).map_err(|error| error.to_string())?;
    for (index, group) in groups.into_iter().enumerate() {
        print_group(output, index, group)?;
    }

    writeln!(output, "\ncomments: {}", comments.len()).map_err(|error| error.to_string())?;
    for (index, comment) in comments.into_iter().enumerate() {
        print_comment(output, index, comment)?;
    }
    Ok(())
}

fn print_group(output: &mut impl Write, index: usize, group: &Group<'_>) -> Result<(), String> {
    match group {
        Group::Continuous(group) => {
            writeln!(
                output,
                "\n=== group {}: continuous group ({} clauses) ===",
                index + 1,
                group.clauses.len()
            )
            .map_err(|error| error.to_string())?;
            for clause in &group.clauses {
                writeln!(output, "  references {}", clause_reference(clause))
                    .map_err(|error| error.to_string())?;
                print_referenced_source(output, clause.source())?;
            }
        }
        Group::Split(group) => {
            writeln!(
                output,
                "\n=== group {}: split group ({} continuous groups) ===",
                index + 1,
                group.groups.len()
            )
            .map_err(|error| error.to_string())?;
            for continuous in &group.groups {
                let first = continuous.clauses.first().expect("continuous group member");
                let last = continuous.clauses.last().expect("continuous group member");
                writeln!(
                    output,
                    "  references continuous-group@{}..{} ({} clauses)",
                    first.span().start,
                    last.span().end,
                    continuous.clauses.len()
                )
                .map_err(|error| error.to_string())?;
                for clause in &continuous.clauses {
                    writeln!(output, "    references {}", clause_reference(clause))
                        .map_err(|error| error.to_string())?;
                    print_referenced_source(output, clause.source())?;
                }
            }
        }
    }
    Ok(())
}

fn print_clause(output: &mut impl Write, index: usize, clause: &Clause<'_>) -> Result<(), String> {
    let span = clause.span();
    writeln!(
        output,
        "\n--- clause {}: {} (lines {}-{}) ---\n{}",
        index + 1,
        clause.label(),
        span.start_line,
        span.end_line,
        clause.source().trim()
    )
    .map_err(|error| error.to_string())?;
    match clause {
        Clause::Fact(fact) => {
            writeln!(
                output,
                "  fact.name={:?}\n  fact.arity={}",
                fact.name, fact.arity
            )
        }
        Clause::Predicate(predicate) => {
            writeln!(output, "  predicate.kind={}", predicate_label(predicate))
        }
        Clause::Query(_) => writeln!(output, "  query"),
        Clause::Initialization(_) => writeln!(output, "  initialization"),
        Clause::Macro(_) => writeln!(output, "  macro-clause"),
    }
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
        "\n--- comment {}: {} comment (lines {}-{}) ---{}",
        index + 1,
        comment.label(),
        span.start_line,
        span.end_line,
        comment
            .source()
            .map_or_else(String::new, |source| format!("\n{source}"))
    )
    .map_err(|error| error.to_string())?;
    match comment {
        Comment::Inline(_) | Comment::Line(_) => Ok(()),
        Comment::Vertical(comment) => {
            for member in &comment.comments {
                writeln!(
                    output,
                    "  references inline-comment@{}..{}",
                    member.span.start, member.span.end
                )
                .map_err(|error| error.to_string())?;
                print_referenced_source(output, member.source)?;
            }
            Ok(())
        }
        Comment::Block(comment) => {
            for member in &comment.comments {
                writeln!(
                    output,
                    "  references line-comment@{}..{}",
                    member.span.start, member.span.end
                )
                .map_err(|error| error.to_string())?;
                print_referenced_source(output, member.source)?;
            }
            Ok(())
        }
    }
}

fn clause_reference(clause: &Clause<'_>) -> String {
    let span = clause.span();
    format!("{}@{}..{}", clause.label(), span.start, span.end)
}

fn print_referenced_source(output: &mut impl Write, source: &str) -> Result<(), String> {
    for line in source.trim().lines() {
        writeln!(output, "    | {line}").map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn predicate_label(predicate: &Predicate<'_>) -> &'static str {
    match predicate {
        Predicate::Regular(_) => "regular",
        Predicate::DCG(_) => "dcg",
        Predicate::Macro(_) => "macro",
        Predicate::CHR(CHRPredicate::OneSided(_)) => "chr.one-sided",
        Predicate::CHR(CHRPredicate::Simplification(_)) => "chr.simplification",
        Predicate::CHR(CHRPredicate::Simpagation(_)) => "chr.simpagation",
    }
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

    #[test]
    fn debug_renders_entities_and_references() {
        let source = "person(a).\nperson(b).\n% one\n% two\n";
        let debug = render_debug(source, ExploreOptions::default()).unwrap();

        assert!(debug.contains("fact.name=\"person\""));
        assert!(debug.contains("continuous group"));
        assert!(debug.contains("references fact@"));
        assert!(debug.contains("| person(a)."));
        assert!(debug.contains("block comment"));
        assert!(debug.contains("references line-comment@"));
        assert!(debug.contains("| % one"));
        assert!(debug.starts_with("clauses: 2\n"));
        assert!(!debug.contains("entry "));
        assert!(debug.contains("\ncomments: 3\n"));
    }
}
