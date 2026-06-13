#[derive(Debug, PartialEq, Eq)]
pub struct Clause<'a> {
    pub text: &'a str,
    pub start: usize,
    pub end: usize,
    pub start_line: usize,
    pub end_line: usize,
    pub kind: ClauseKind,
    pub continuation: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Comment<'a> {
    pub text: &'a str,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub end_line: usize,
    pub kind: CommentKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactSignature<'a> {
    pub name: &'a str,
    pub arity: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ClauseGroup<'a> {
    pub signature: FactSignature<'a>,
    pub items: Vec<ClauseGroupItem<'a>>,
    pub continuation: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ClauseGroupItem<'a> {
    Clause(Clause<'a>),
    Comment(Comment<'a>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct CommentGroup<'a> {
    pub comments: Vec<Comment<'a>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AnalyzedItem<'a> {
    Clause(Clause<'a>),
    Group(ClauseGroup<'a>),
    Comments(CommentGroup<'a>),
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
                            start,
                            end,
                            start_line,
                            end_line: line,
                            kind: classify_clause(&source[start..end]),
                            continuation: false,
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
            start,
            end: source.len(),
            start_line,
            end_line: line,
            kind: classify_clause(&source[start..]),
            continuation: false,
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
                        start,
                        end: index,
                        line,
                        end_line: line,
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
                        start,
                        end: index,
                        line: start_line,
                        end_line: line,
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

pub fn group_clauses(source: &str) -> Vec<AnalyzedItem<'_>> {
    let clauses = split_clauses(source);
    let comments: Vec<_> = find_comments(source)
        .into_iter()
        .filter(|comment| {
            !clauses
                .iter()
                .any(|clause| clause.start < comment.start && comment.end < clause.end)
        })
        .collect();
    let mut items: Vec<_> = clauses
        .into_iter()
        .map(SourceItem::Clause)
        .chain(comments.into_iter().map(SourceItem::Comment))
        .collect();
    items.sort_by_key(SourceItem::start);

    let mut analyzed = Vec::new();
    while !items.is_empty() {
        if let Some(signature) = next_fact_signature(&items) {
            let candidate = take_fact_candidate(&mut items, signature);
            if candidate.clause_count > 1 {
                let continuation = candidate.items.iter().any(
                    |item| matches!(item, ClauseGroupItem::Clause(clause) if clause.continuation),
                );
                analyzed.push(AnalyzedItem::Group(ClauseGroup {
                    signature,
                    items: candidate.items,
                    continuation,
                }));
            } else {
                emit_individual_items(&mut analyzed, candidate.items);
            }
        } else {
            match items.remove(0) {
                SourceItem::Clause(clause) => analyzed.push(AnalyzedItem::Clause(clause)),
                SourceItem::Comment(comment) => {
                    push_comment(&mut analyzed, comment);
                }
            }
        }
    }
    analyzed
}

struct FactCandidate<'a> {
    items: Vec<ClauseGroupItem<'a>>,
    clause_count: usize,
}

fn next_fact_signature<'a>(items: &[SourceItem<'a>]) -> Option<FactSignature<'a>> {
    for item in items {
        match item {
            SourceItem::Comment(_) => {}
            SourceItem::Clause(clause) if clause.kind == ClauseKind::Fact => {
                return fact_signature(clause.text);
            }
            SourceItem::Clause(_) => return None,
        }
    }
    None
}

fn take_fact_candidate<'a>(
    items: &mut Vec<SourceItem<'a>>,
    signature: FactSignature<'a>,
) -> FactCandidate<'a> {
    let mut grouped = Vec::new();
    let mut clause_count = 0;
    let mut comments_before_next_clause = false;
    let mut last_clause_end_line = 0;

    while !items.is_empty() {
        match &items[0] {
            SourceItem::Comment(_) => {
                let next_clause_matches = next_fact_signature(items).as_ref() == Some(&signature);
                let SourceItem::Comment(comment) = &items[0] else {
                    unreachable!()
                };
                if clause_count > 0 && !next_clause_matches && comment.line != last_clause_end_line
                {
                    break;
                }
                let SourceItem::Comment(comment) = items.remove(0) else {
                    unreachable!()
                };
                comments_before_next_clause = clause_count > 0;
                grouped.push(ClauseGroupItem::Comment(comment));
            }
            SourceItem::Clause(clause)
                if clause.kind == ClauseKind::Fact
                    && fact_signature(clause.text).as_ref() == Some(&signature) =>
            {
                let SourceItem::Clause(mut clause) = items.remove(0) else {
                    unreachable!()
                };
                clause.continuation = comments_before_next_clause;
                comments_before_next_clause = false;
                last_clause_end_line = clause.end_line;
                clause_count += 1;
                grouped.push(ClauseGroupItem::Clause(clause));
            }
            _ => break,
        }
    }

    FactCandidate {
        items: grouped,
        clause_count,
    }
}

fn emit_individual_items<'a>(
    analyzed: &mut Vec<AnalyzedItem<'a>>,
    items: Vec<ClauseGroupItem<'a>>,
) {
    for item in items {
        match item {
            ClauseGroupItem::Clause(clause) => analyzed.push(AnalyzedItem::Clause(clause)),
            ClauseGroupItem::Comment(comment) => push_comment(analyzed, comment),
        }
    }
}

fn push_comment<'a>(analyzed: &mut Vec<AnalyzedItem<'a>>, comment: Comment<'a>) {
    if let Some(AnalyzedItem::Comments(group)) = analyzed.last_mut() {
        group.comments.push(comment);
    } else {
        analyzed.push(AnalyzedItem::Comments(CommentGroup {
            comments: vec![comment],
        }));
    }
}

enum SourceItem<'a> {
    Clause(Clause<'a>),
    Comment(Comment<'a>),
}

impl SourceItem<'_> {
    fn start(&self) -> usize {
        match self {
            Self::Clause(clause) => clause.start,
            Self::Comment(comment) => comment.start,
        }
    }
}

pub fn fact_signature(source: &str) -> Option<FactSignature<'_>> {
    let source = source.trim().strip_suffix('.')?.trim();
    let bytes = source.as_bytes();
    let mut index = 0;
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
                b'(' => {
                    let name = source[..index].trim();
                    let arguments = source[index + 1..].strip_suffix(')')?;
                    return Some(FactSignature {
                        name,
                        arity: count_arguments(arguments),
                    });
                }
                _ => {}
            }
        }
        index += 1;
    }

    Some(FactSignature {
        name: source,
        arity: 0,
    })
}

fn count_arguments(arguments: &str) -> usize {
    if arguments.trim().is_empty() {
        return 0;
    }

    let bytes = arguments.as_bytes();
    let mut commas = 0;
    let mut nesting = 0;
    let mut quote = None;
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(delimiter) = quote {
            if byte == b'\\' {
                index += usize::min(2, bytes.len() - index);
                continue;
            }
            if byte == delimiter {
                quote = None;
            }
        } else {
            match byte {
                b'\'' | b'"' | b'`' => quote = Some(byte),
                b'(' | b'[' | b'{' => nesting += 1,
                b')' | b']' | b'}' => nesting = usize::max(nesting, 1) - 1,
                b',' if nesting == 0 => commas += 1,
                _ => {}
            }
        }
        index += 1;
    }
    commas + 1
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
                    start: 36,
                    end: 42,
                    line: 1,
                    end_line: 1,
                    kind: CommentKind::Line,
                },
                Comment {
                    text: "/* block\ncomment */",
                    start: 43,
                    end: 62,
                    line: 2,
                    end_line: 3,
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

    #[test]
    fn extracts_fact_signatures() {
        assert_eq!(
            fact_signature("person(alice, address(city, street))."),
            Some(FactSignature {
                name: "person",
                arity: 2,
            })
        );
        assert_eq!(
            fact_signature("ready."),
            Some(FactSignature {
                name: "ready",
                arity: 0,
            })
        );
    }

    #[test]
    fn groups_only_multiple_matching_facts() {
        let items = group_clauses("person(alice).\nperson(bob).\nother(value).");

        assert_eq!(items.len(), 2);
        let AnalyzedItem::Group(group) = &items[0] else {
            panic!("matching facts should form a group")
        };
        assert_eq!(
            group.signature,
            FactSignature {
                name: "person",
                arity: 1,
            }
        );
        assert_eq!(
            group
                .items
                .iter()
                .filter(|item| matches!(item, ClauseGroupItem::Clause(_)))
                .count(),
            2
        );
        assert!(!group.continuation);
        assert!(matches!(items[1], AnalyzedItem::Clause(_)));
    }

    #[test]
    fn separates_facts_with_different_arities() {
        let items = group_clauses("value(one).\nvalue(one, two).");

        assert_eq!(items.len(), 2);
        assert!(
            items
                .iter()
                .all(|item| matches!(item, AnalyzedItem::Clause(_)))
        );
    }

    #[test]
    fn keeps_comments_before_non_facts_in_comment_groups() {
        let items = group_clauses("% rule\nperson(X) :- human(X).");

        assert_eq!(items.len(), 2);
        assert!(matches!(items[0], AnalyzedItem::Comments(_)));
        assert!(matches!(items[1], AnalyzedItem::Clause(_)));
    }

    #[test]
    fn marks_fact_continuation_after_comments() {
        let items =
            group_clauses("person(alice).\nperson(bob).\n% break\nperson(carol).\nperson(dan).");

        assert_eq!(items.len(), 1);
        let AnalyzedItem::Group(group) = &items[0] else {
            panic!("facts separated by comments should form one group")
        };
        assert!(group.continuation);
        let clauses: Vec<_> = group
            .items
            .iter()
            .filter_map(|item| match item {
                ClauseGroupItem::Clause(clause) => Some(clause),
                ClauseGroupItem::Comment(_) => None,
            })
            .collect();
        assert!(!clauses[0].continuation);
        assert!(!clauses[1].continuation);
        assert!(clauses[2].continuation);
        assert!(!clauses[3].continuation);
    }

    #[test]
    fn single_fact_with_comments_remains_individual_clause() {
        let items = group_clauses("% heading\nperson(alice). % detail");

        let AnalyzedItem::Clause(clause) = &items[1] else {
            panic!("one fact must remain an individual clause")
        };
        assert!(!clause.continuation);
    }

    #[test]
    fn attaches_heading_to_following_fact_group() {
        let items = group_clauses("first(a).\nfirst(b).\n% second heading\nsecond(a).\nsecond(b).");

        let AnalyzedItem::Group(second) = &items[1] else {
            panic!("second facts should form a group")
        };
        assert!(matches!(
            second.items.first(),
            Some(ClauseGroupItem::Comment(comment)) if comment.text == "% second heading"
        ));
    }

    #[test]
    fn keeps_inline_comment_inside_continued_clause() {
        let items = group_clauses("person(X) :- human(X), % explanation\n  active(X).");

        assert_eq!(items.len(), 1);
        let AnalyzedItem::Clause(clause) = &items[0] else {
            panic!("inline comment must not become a separate item")
        };
        assert_eq!((clause.start_line, clause.end_line), (1, 2));
        assert!(clause.text.contains("% explanation"));
    }

    #[test]
    fn keeps_inline_block_comment_inside_clause() {
        let items = group_clauses("person(X) :- human(X), /* explanation */ active(X).");

        assert_eq!(items.len(), 1);
        assert!(matches!(items[0], AnalyzedItem::Clause(_)));
    }
}
