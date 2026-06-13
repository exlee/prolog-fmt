#[derive(Debug, PartialEq, Eq)]
pub struct Clause<'a> {
    pub text: &'a str,
    pub start_line: usize,
    pub end_line: usize,
    pub kind: ClauseKind,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Comment<'a> {
    pub text: &'a str,
    pub line: usize,
    pub kind: CommentKind,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ClauseKind {
    Fact,
    Predicate,
    Query,
    Initialization,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CommentKind {
    Line,
    Block,
}

impl ClauseKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Fact => "fact",
            Self::Predicate => "predicate",
            Self::Query => "query",
            Self::Initialization => "init",
        }
    }
}

impl CommentKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Block => "block",
        }
    }
}

pub fn split_clauses(source: &str) -> Vec<Clause<'_>> {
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

pub fn find_comments(source: &str) -> Vec<Comment<'_>> {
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

pub fn classify_clause(source: &str) -> ClauseKind {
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
