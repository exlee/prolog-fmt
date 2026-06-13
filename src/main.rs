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
        return print_debug(&clauses);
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

fn print_debug(clauses: &[Clause<'_>]) -> Result<(), String> {
    let stderr = io::stderr();
    let mut output = stderr.lock();

    writeln!(output, "clauses: {}", clauses.len()).map_err(|error| error.to_string())?;
    for (index, clause) in clauses.iter().enumerate() {
        writeln!(
            output,
            "\n--- clause {} (lines {}-{}) ---\n{}",
            index + 1,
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
    let mut start = 0;
    let mut index = 0;
    let mut line = 1;
    let mut start_line = 1;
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
                    let end = clause_end(bytes, index);
                    if !source[start..end].trim().is_empty() {
                        clauses.push(Clause {
                            text: &source[start..end],
                            start_line,
                            end_line: line,
                        });
                    }
                    start = end;
                    start_line = line;
                    index = end;
                    continue;
                }
                _ => {}
            }
        }

        if byte == b'\n' {
            line += 1;
            if source[start..index + 1].trim().is_empty() {
                start_line = line;
            }
        }
        index += 1;
    }

    if !source[start..].trim().is_empty() {
        clauses.push(Clause {
            text: &source[start..],
            start_line,
            end_line: line,
        });
    }

    clauses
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

fn clause_end(bytes: &[u8], period: usize) -> usize {
    let mut end = period + 1;

    while matches!(bytes.get(end), Some(b' ' | b'\t' | b'\r')) {
        end += 1;
    }
    if bytes.get(end) == Some(&b'%') {
        while end < bytes.len() && bytes[end] != b'\n' {
            end += 1;
        }
    }

    end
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

        assert_eq!(
            texts,
            ["quoted('a. b'). % not.a.clause", "/* nor.this */ next."]
        );
    }

    #[test]
    fn tracks_line_numbers() {
        let clauses = split_clauses("\nfirst.\n\nsecond(\n  value\n).\n");

        assert_eq!((clauses[0].start_line, clauses[0].end_line), (2, 2));
        assert_eq!((clauses[1].start_line, clauses[1].end_line), (4, 6));
    }

    #[test]
    fn keeps_trailing_line_comment_with_clause() {
        let clauses = split_clauses("first. % first comment\nsecond.");
        let texts: Vec<_> = clauses.iter().map(|clause| clause.text.trim()).collect();

        assert_eq!(texts, ["first. % first comment", "second."]);
    }

    #[test]
    fn parses_cli_flags_and_file() {
        let args = parse_args(["-d".into(), "input.pl".into(), "--write".into()]).unwrap();

        assert!(args.debug);
        assert!(args.write);
        assert_eq!(args.input, Some(PathBuf::from("input.pl")));
    }
}
