use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Default)]
struct Args {
    input: Option<PathBuf>,
    write: bool,
    debug: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct Clause<'a> {
    text: &'a str,
    start_line: usize,
    end_line: usize,
    kind: ClauseKind,
}

#[derive(Debug, PartialEq, Eq)]
struct Comment<'a> {
    text: &'a str,
    line: usize,
    kind: CommentKind,
}

#[derive(Debug, PartialEq, Eq)]
enum ClauseKind {
    Fact,
    Predicate,
    Query,
    Initialization,
}

#[derive(Debug, PartialEq, Eq)]
enum CommentKind {
    Line,
    Block,
}

impl ClauseKind {
    fn label(&self) -> &'static str {
        match self {
            Self::Fact => "fact",
            Self::Predicate => "predicate",
            Self::Query => "query",
            Self::Initialization => "init",
        }
    }
}

impl CommentKind {
    fn label(&self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Block => "block",
        }
    }
}

fn main() -> ExitCode {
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

fn split_clauses(source: &str) -> Vec<Clause<'_>> {
    let bytes = source.as_bytes();
    let mut clauses = Vec::new();
    let mut start = None;
    let mut index = 0;
    let mut line = 1;
    let mut nesting = Vec::new();
    let mut quote = None;

    while index < bytes.len() {
        let byte = bytes[index];

        if let Some(delimiter) = quote {
            if byte == b'\\' {
                index += usize::min(2, bytes.len() - index);
                continue;
            }
            if byte == delimiter {
                if bytes.get(index + 1) == Some(&delimiter) {
                    index += 2;
                    continue;
                }
                quote = None;
            }
        } else {
            if start.is_none() && !byte.is_ascii_whitespace() && byte != b'%' {
                start = Some((index, line));
            }
            match byte {
                b'\'' | b'"' | b'`' => quote = Some(byte),
                b'%' => {
                    while index < bytes.len() && bytes[index] != b'\n' {
                        index += 1;
                    }
                    continue;
                }
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    let comment_is_before_clause = start == Some((index, line));
                    if comment_is_before_clause {
                        start = None;
                    }
                    index += 2;
                    while index < bytes.len() {
                        if bytes[index] == b'\n' {
                            line += 1;
                        }
                        if bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/') {
                            index += 2;
                            break;
                        }
                        index += 1;
                    }
                    continue;
                }
                b'(' | b'[' | b'{' => nesting.push(byte),
                b')' | b']' | b'}' => {
                    nesting.pop();
                }
                b'.' if nesting.is_empty() && is_clause_terminator(bytes, index) => {
                    let end = index + 1;
                    if let Some((start, start_line)) = start {
                        clauses.push(Clause {
                            text: &source[start..end],
                            start_line,
                            end_line: line,
                            kind: classify_clause(&source[start..end]),
                        });
                    }
                    start = None;
                    index = end;
                    continue;
                }
                _ => {}
            }
        }

        if byte == b'\n' {
            line += 1;
        }
        index += 1;
    }

    if let Some((start, start_line)) = start {
        clauses.push(Clause {
            text: &source[start..],
            start_line,
            end_line: line,
            kind: classify_clause(&source[start..]),
        });
    }

    clauses
}

fn find_comments(source: &str) -> Vec<Comment<'_>> {
    let bytes = source.as_bytes();
    let mut comments = Vec::new();
    let mut index = 0;
    let mut line = 1;
    let mut quote = None;

    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(delimiter) = quote {
            if byte == b'\\' {
                index += usize::min(2, bytes.len() - index);
                continue;
            }
            if byte == delimiter {
                if bytes.get(index + 1) == Some(&delimiter) {
                    index += 2;
                    continue;
                }
                quote = None;
            }
        } else {
            match byte {
                b'\'' | b'"' | b'`' => quote = Some(byte),
                b'%' => {
                    let start = index;
                    while index < bytes.len() && bytes[index] != b'\n' {
                        index += 1;
                    }
                    comments.push(Comment {
                        text: &source[start..index],
                        line,
                        kind: CommentKind::Line,
                    });
                    continue;
                }
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    let start = index;
                    let start_line = line;
                    index += 2;
                    while index < bytes.len() {
                        if bytes[index] == b'\n' {
                            line += 1;
                        }
                        if bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/') {
                            index += 2;
                            break;
                        }
                        index += 1;
                    }
                    comments.push(Comment {
                        text: &source[start..index],
                        line: start_line,
                        kind: CommentKind::Block,
                    });
                    continue;
                }
                _ => {}
            }
        }

        if byte == b'\n' {
            line += 1;
        }
        index += 1;
    }

    comments
}

fn classify_clause(source: &str) -> ClauseKind {
    let significant = significant_top_level(source);
    if significant.starts_with(b"?-") {
        ClauseKind::Query
    } else if significant.starts_with(b":-") {
        ClauseKind::Initialization
    } else if contains_rule_operator(&significant) {
        ClauseKind::Predicate
    } else {
        ClauseKind::Fact
    }
}

fn significant_top_level(source: &str) -> Vec<u8> {
    let bytes = source.as_bytes();
    let mut significant = Vec::new();
    let mut index = 0;
    let mut nesting = 0;
    let mut quote = None;

    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(delimiter) = quote {
            if byte == b'\\' {
                index += usize::min(2, bytes.len() - index);
                continue;
            }
            if byte == delimiter {
                if bytes.get(index + 1) == Some(&delimiter) {
                    index += 2;
                    continue;
                }
                quote = None;
            }
        } else {
            match byte {
                b'\'' | b'"' | b'`' => quote = Some(byte),
                b'%' => {
                    while index < bytes.len() && bytes[index] != b'\n' {
                        index += 1;
                    }
                    continue;
                }
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    index += 2;
                    while index < bytes.len()
                        && !(bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/'))
                    {
                        index += 1;
                    }
                    index += usize::min(2, bytes.len() - index);
                    continue;
                }
                b'(' | b'[' | b'{' => nesting += 1,
                b')' | b']' | b'}' => nesting = usize::max(nesting, 1) - 1,
                _ if nesting == 0 && !byte.is_ascii_whitespace() => significant.push(byte),
                _ => {}
            }
        }
        index += 1;
    }

    significant
}

fn contains_rule_operator(bytes: &[u8]) -> bool {
    bytes.windows(2).any(|window| window == b":-")
        || bytes
            .windows(3)
            .any(|window| window == b"<=>" || window == b"==>" || window == b"-->")
}

fn is_clause_terminator(bytes: &[u8], index: usize) -> bool {
    if index > 0 && is_graphic_token_char(bytes[index - 1]) {
        return false;
    }

    match bytes.get(index + 1) {
        None => true,
        Some(next) => next.is_ascii_whitespace() || *next == b'%',
    }
}

fn is_graphic_token_char(byte: u8) -> bool {
    matches!(
        byte,
        b'#' | b'$'
            | b'&'
            | b'*'
            | b'+'
            | b'-'
            | b'.'
            | b'/'
            | b':'
            | b'<'
            | b'='
            | b'>'
            | b'?'
            | b'@'
            | b'\\'
            | b'^'
            | b'~'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_top_level_clauses() {
        let clauses =
            split_clauses("one.\ntwo(X) :- nested(a.b), X = 1.5.\nuniv(T, L) :- T =.. L.\nthree.");
        let texts: Vec<_> = clauses.iter().map(|clause| clause.text.trim()).collect();

        assert_eq!(
            texts,
            [
                "one.",
                "two(X) :- nested(a.b), X = 1.5.",
                "univ(T, L) :- T =.. L.",
                "three."
            ]
        );
    }

    #[test]
    fn ignores_periods_in_quotes_and_comments() {
        let clauses = split_clauses("quoted('a. b'). % not.a.clause\n/* nor.this */ next.");
        let texts: Vec<_> = clauses.iter().map(|clause| clause.text.trim()).collect();

        assert_eq!(texts, ["quoted('a. b').", "next."]);
    }

    #[test]
    fn tracks_line_numbers() {
        let clauses = split_clauses("\nfirst.\n\nsecond(\n  value\n).\n");

        assert_eq!((clauses[0].start_line, clauses[0].end_line), (2, 2));
        assert_eq!((clauses[1].start_line, clauses[1].end_line), (4, 6));
    }

    #[test]
    fn keeps_trailing_line_comment_outside_clause() {
        let clauses = split_clauses("first. % first comment\nsecond.");
        let texts: Vec<_> = clauses.iter().map(|clause| clause.text.trim()).collect();

        assert_eq!(texts, ["first.", "second."]);
    }

    #[test]
    fn parses_cli_flags_and_file() {
        let args = parse_args(["-d".into(), "input.pl".into(), "--write".into()]).unwrap();

        assert!(args.debug);
        assert!(args.write);
        assert_eq!(args.input, Some(PathBuf::from("input.pl")));
    }

    #[test]
    fn recognizes_comments_outside_quotes() {
        let comments =
            find_comments("value('% not comment', \"/* no */\"). % line\n/* block\ncomment */");

        assert_eq!(
            comments,
            [
                Comment {
                    text: "% line",
                    line: 1,
                    kind: CommentKind::Line,
                },
                Comment {
                    text: "/* block\ncomment */",
                    line: 2,
                    kind: CommentKind::Block,
                }
            ]
        );
    }

    #[test]
    fn classifies_clauses() {
        assert_eq!(classify_clause("person(alice)."), ClauseKind::Fact);
        assert_eq!(
            classify_clause("person(X) :- human(X)."),
            ClauseKind::Predicate
        );
        assert_eq!(
            classify_clause("transition(X) ==> state(X)."),
            ClauseKind::Predicate
        );
        assert_eq!(
            classify_clause("sentence --> noun, verb."),
            ClauseKind::Predicate
        );
        assert_eq!(classify_clause("?- person(X)."), ClauseKind::Query);
        assert_eq!(
            classify_clause("/* setup */ :- initialization(main)."),
            ClauseKind::Initialization
        );
    }

    #[test]
    fn splits_comments_from_classified_clauses() {
        let clauses = split_clauses(
            "% heading\nperson(alice). % fact\nperson(X) :- human(X).\n?- person(X).\n:- main.",
        );
        let kinds: Vec<_> = clauses.iter().map(|clause| &clause.kind).collect();
        let texts: Vec<_> = clauses.iter().map(|clause| clause.text).collect();

        assert_eq!(
            kinds,
            [
                &ClauseKind::Fact,
                &ClauseKind::Predicate,
                &ClauseKind::Query,
                &ClauseKind::Initialization
            ]
        );
        assert_eq!(
            texts,
            [
                "person(alice).",
                "person(X) :- human(X).",
                "?- person(X).",
                ":- main."
            ]
        );
    }

    #[test]
    fn ignores_rule_operators_in_nested_terms_quotes_and_comments() {
        assert_eq!(
            classify_clause("operator(':-', nested(a :- b))."),
            ClauseKind::Fact
        );
        assert_eq!(
            classify_clause("value. % the text :- is only a comment"),
            ClauseKind::Fact
        );
    }
}
