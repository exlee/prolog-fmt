use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use crate::app_state::AppState;
use crate::item::{
    CHRPredicate, Comment, Document, Entry, ExploreOptions, Group, Item, Predicate,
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
    let state = Arc::new(AppState::default());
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
        let debug = tokio::task::spawn_blocking(move || render_debug(&source, options, &state))
            .await
            .map_err(|error| format!("analysis task failed: {error}"))??;
        return io::stderr()
            .write_all(debug.as_bytes())
            .map_err(|error| format!("cannot write debug output: {error}"));
    }

    let options = ExploreOptions { swi: args.swi };
    let formatted = tokio::task::spawn_blocking(move || format_file(&source, options, &state))
        .await
        .map_err(|error| format!("formatting task failed: {error}"))?;

    if args.write {
        let path = args
            .input
            .as_ref()
            .ok_or_else(|| "--write requires an input file".to_owned())?;
        fs::write(path, &formatted)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    } else {
        io::stdout()
            .write_all(formatted.as_bytes())
            .map_err(|error| format!("cannot write standard output: {error}"))?;
    }

    Ok(())
}

fn format_file(source: &str, options: ExploreOptions, state: &AppState) -> String {
    let document = explore_document_with_options(source, options, state);
    let mut formatted = document.render();
    if !formatted.ends_with('\n') {
        formatted.push('\n');
    }
    formatted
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
                    "Usage: prolog-fmt [OPTIONS] [FILE]\n\nOptions:\n  -w, --write  Write result to FILE\n  -d, --debug  Show detected items\n      --swi    Enable SWI-Prolog extensions\n  -h, --help   Print help"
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

fn render_debug(source: &str, options: ExploreOptions, state: &AppState) -> Result<String, String> {
    let document = if options == ExploreOptions::default() {
        explore_document(source, state)
    } else {
        explore_document_with_options(source, options, state)
    };
    let mut output = Vec::new();

    print_document(&mut output, &document)?;
    String::from_utf8(output).map_err(|error| error.to_string())
}

fn print_document(output: &mut impl Write, document: &Document<'_>) -> Result<(), String> {
    let items: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Item(item) => Some(item),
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

    writeln!(output, "items: {}", items.len()).map_err(|error| error.to_string())?;
    for (index, item) in items.into_iter().enumerate() {
        print_item(output, index, item)?;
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
                "\n=== group {}: continuous group ({} items) ===",
                index + 1,
                group.items.len()
            )
            .map_err(|error| error.to_string())?;
            for item in &group.items {
                writeln!(output, "  references {}", item_reference(item))
                    .map_err(|error| error.to_string())?;
                print_referenced_source(output, item.source())?;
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
                let first = continuous.items.first().expect("continuous group member");
                let last = continuous.items.last().expect("continuous group member");
                writeln!(
                    output,
                    "  references continuous-group@{}..{} ({} items)",
                    first.span().start,
                    last.span().end,
                    continuous.items.len()
                )
                .map_err(|error| error.to_string())?;
                for item in &continuous.items {
                    writeln!(output, "    references {}", item_reference(item))
                        .map_err(|error| error.to_string())?;
                    print_referenced_source(output, item.source())?;
                }
            }
        }
    }
    Ok(())
}

fn print_item(output: &mut impl Write, index: usize, item: &Item<'_>) -> Result<(), String> {
    let span = item.span();
    writeln!(
        output,
        "\n--- item {}: {} (lines {}-{}) ---\n{}",
        index + 1,
        item.label(),
        span.start_line,
        span.end_line,
        item.source().trim()
    )
    .map_err(|error| error.to_string())?;
    match item {
        Item::Hashbang(_) => writeln!(output, "  hashbang"),
        Item::Fact(fact) => {
            writeln!(
                output,
                "  fact.name={:?}\n  fact.arity={}",
                fact.name, fact.arity
            )
        }
        Item::Predicate(Predicate::Regular(predicate)) => {
            writeln!(
                output,
                "  predicate.kind=regular\n  predicate.tainted={}\n  predicate.clauses={}",
                predicate.tainted,
                predicate.clauses.len()
            )
            .map_err(|error| error.to_string())?;
            for (index, clause) in predicate.clauses.iter().enumerate() {
                writeln!(
                    output,
                    "    clause {}@{}..{}: {}",
                    index + 1,
                    clause.span.start,
                    clause.span.end,
                    clause.source
                )
                .map_err(|error| error.to_string())?;
            }
            Ok(())
        }
        Item::Predicate(Predicate::DCG(predicate)) => {
            writeln!(
                output,
                "  predicate.kind=dcg\n  predicate.tainted={}\n  predicate.clauses={}",
                predicate.tainted,
                predicate.clauses.len()
            )
            .map_err(|error| error.to_string())?;
            for (index, clause) in predicate.clauses.iter().enumerate() {
                writeln!(
                    output,
                    "    clause {}@{}..{}: {}",
                    index + 1,
                    clause.span.start,
                    clause.span.end,
                    clause.source
                )
                .map_err(|error| error.to_string())?;
            }
            Ok(())
        }
        Item::Predicate(Predicate::CHR(predicate)) => {
            let (kind, tainted, clauses) = match predicate {
                CHRPredicate::OneSided(rule) => ("one-sided CHR", rule.tainted, &rule.clauses),
                CHRPredicate::Simplification(rule) => {
                    ("simplification CHR", rule.tainted, &rule.clauses)
                }
                CHRPredicate::Simpagation(rule) => ("simpagation CHR", rule.tainted, &rule.clauses),
            };
            writeln!(
                output,
                "  predicate.kind={kind}\n  predicate.tainted={tainted}\n  predicate.clauses={}",
                clauses.len()
            )
            .map_err(|error| error.to_string())?;
            for (index, clause) in clauses.iter().enumerate() {
                writeln!(
                    output,
                    "    clause {}@{}..{}: {}",
                    index + 1,
                    clause.span.start,
                    clause.span.end,
                    clause.source
                )
                .map_err(|error| error.to_string())?;
            }
            Ok(())
        }
        Item::Predicate(predicate) => {
            writeln!(output, "  predicate.kind={}", predicate_label(predicate))
        }
        Item::Query(_) => writeln!(output, "  query"),
        Item::Initialization(_) => writeln!(output, "  initialization"),
        Item::Macro(_) => writeln!(output, "  macro-item"),
        Item::Whitespace(_) => writeln!(output, "  whitespace.kind=void-space"),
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

fn item_reference(item: &Item<'_>) -> String {
    let span = item.span();
    format!("{}@{}..{}", item.label(), span.start, span.end)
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
        let debug = render_debug(source, ExploreOptions::default(), &AppState::default()).unwrap();

        assert!(debug.contains("fact.name=\"person\""));
        assert!(debug.contains("continuous group"));
        assert!(debug.contains("references fact@"));
        assert!(debug.contains("| person(a)."));
        assert!(debug.contains("block comment"));
        assert!(debug.contains("references line-comment@"));
        assert!(debug.contains("| % one"));
        assert!(debug.starts_with("items: 2\n"));
        assert!(!debug.contains("entry "));
        assert!(debug.contains("\ncomments: 3\n"));
    }

    #[test]
    fn formatted_file_ends_with_newline() {
        let formatted = format_file(
            "test2 :- a ;\n         b ; c ; d ; e, f, g.",
            ExploreOptions::default(),
            &AppState::default(),
        );

        assert!(formatted.ends_with(".\n"));
        assert!(!formatted.ends_with(".\n\n"));
    }
}
