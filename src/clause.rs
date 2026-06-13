#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub start_line: usize,
    pub end_line: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Document<'source> {
    pub entries: Vec<Entry<'source>>,
}

pub type ClauseRef<'source> = Arc<Clause<'source>>;
pub type CommentRef<'source> = Arc<Comment<'source>>;

#[derive(Debug, PartialEq, Eq)]
pub enum Entry<'source> {
    Clause(ClauseRef<'source>),
    Group(Group<'source>),
    Comment(CommentRef<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Group<'source> {
    pub clauses: Vec<ClauseRef<'source>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Comment<'source> {
    Vertical(VerticalComment<'source>),
    Inline(InlineComment<'source>),
    Line(LineComment<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct VerticalComment<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InlineComment<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LineComment<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Clause<'source> {
    Fact(Fact<'source>),
    Predicate(Predicate<'source>),
    Query(Query<'source>),
    Initialization(Initialization<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Fact<'source> {
    pub source: &'source str,
    pub span: Span,
    pub name: &'source str,
    pub arity: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Predicate<'source> {
    Regular(RegularPredicate<'source>),
    DCG(DCGPredicate<'source>),
    CHR(CHRPredicate<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct RegularPredicate<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DCGPredicate<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CHRPredicate<'source> {
    OneSided(OneSidedCHRRule<'source>),
    Simplification(SimplificationCHRRule<'source>),
    Simpagation(SimpagationCHRRule<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct OneSidedCHRRule<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SimplificationCHRRule<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SimpagationCHRRule<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Query<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Initialization<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BroadClause {
    Fact,
    Predicate,
    Query,
    Initialization,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RawClause<'source> {
    source: &'source str,
    span: Span,
    broad: BroadClause,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FactSignature<'source> {
    name: &'source str,
    arity: usize,
}

pub fn explore_document(source: &str) -> Document<'_> {
    let raw_clauses = split_raw_clauses(source);
    let mut entries = explore_structural_entries(&raw_clauses);
    entries.extend(
        find_comments(source)
            .into_iter()
            .map(Arc::new)
            .map(Entry::Comment),
    );
    entries.sort_by_key(Entry::start);
    Document { entries }
}

fn explore_structural_entries<'source>(raw: &[RawClause<'source>]) -> Vec<Entry<'source>> {
    let mut entries = Vec::new();
    let mut index = 0;

    while index < raw.len() {
        let current = raw[index];
        if current.broad == BroadClause::Fact {
            let signature = fact_signature(current.source).expect("fact has signature");
            let mut end = index + 1;
            while end < raw.len()
                && raw[end].broad == BroadClause::Fact
                && fact_signature(raw[end].source) == Some(signature)
            {
                end += 1;
            }
            if end - index >= 2 {
                entries.push(Entry::Group(Group {
                    clauses: raw[index..end]
                        .iter()
                        .copied()
                        .map(explore_clause)
                        .map(Arc::new)
                        .collect(),
                }));
                index = end;
                continue;
            }
        }

        entries.push(Entry::Clause(Arc::new(explore_clause(current))));
        index += 1;
    }

    entries
}

fn explore_clause(raw: RawClause<'_>) -> Clause<'_> {
    match raw.broad {
        BroadClause::Fact => {
            let signature = fact_signature(raw.source).expect("fact has signature");
            Clause::Fact(Fact {
                source: raw.source,
                span: raw.span,
                name: signature.name,
                arity: signature.arity,
            })
        }
        BroadClause::Predicate => Clause::Predicate(explore_predicate(raw)),
        BroadClause::Query => Clause::Query(Query {
            source: raw.source,
            span: raw.span,
        }),
        BroadClause::Initialization => Clause::Initialization(Initialization {
            source: raw.source,
            span: raw.span,
        }),
    }
}

fn explore_predicate(raw: RawClause<'_>) -> Predicate<'_> {
    let significant = significant_top_level(raw.source);
    if contains_operator(&significant, b"-->") {
        Predicate::DCG(DCGPredicate {
            source: raw.source,
            span: raw.span,
        })
    } else if contains_operator(&significant, b"==>") {
        Predicate::CHR(CHRPredicate::OneSided(OneSidedCHRRule {
            source: raw.source,
            span: raw.span,
        }))
    } else if contains_operator(&significant, b"<=>") {
        if is_simpagation(&significant) {
            Predicate::CHR(CHRPredicate::Simpagation(SimpagationCHRRule {
                source: raw.source,
                span: raw.span,
            }))
        } else {
            Predicate::CHR(CHRPredicate::Simplification(SimplificationCHRRule {
                source: raw.source,
                span: raw.span,
            }))
        }
    } else {
        Predicate::Regular(RegularPredicate {
            source: raw.source,
            span: raw.span,
        })
    }
}

fn split_raw_clauses(source: &str) -> Vec<RawClause<'_>> {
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
                    if start == Some((index, line)) {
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
                    if let Some((start, start_line)) = start {
                        let end = index + 1;
                        let clause_source = &source[start..end];
                        clauses.push(RawClause {
                            source: clause_source,
                            span: Span {
                                start,
                                end,
                                start_line,
                                end_line: line,
                            },
                            broad: classify_broad(clause_source),
                        });
                    }
                    start = None;
                    index += 1;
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
        let clause_source = &source[start..];
        clauses.push(RawClause {
            source: clause_source,
            span: Span {
                start,
                end: source.len(),
                start_line,
                end_line: line,
            },
            broad: classify_broad(clause_source),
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
                    let inline = source[..start]
                        .rsplit_once('\n')
                        .map_or(&source[..start], |(_, line)| line)
                        .chars()
                        .any(|character| !character.is_whitespace());
                    while index < bytes.len() && bytes[index] != b'\n' {
                        index += 1;
                    }
                    let comment_source = &source[start..index];
                    let span = Span {
                        start,
                        end: index,
                        start_line: line,
                        end_line: line,
                    };
                    comments.push(if inline {
                        let comment = Comment::Inline(InlineComment {
                            source: comment_source,
                            span,
                        });
                        comment
                    } else {
                        let comment = Comment::Line(LineComment {
                            source: comment_source,
                            span,
                        });
                        comment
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
                    comments.push(Comment::Vertical(VerticalComment {
                        source: &source[start..index],
                        span: Span {
                            start,
                            end: index,
                            start_line,
                            end_line: line,
                        },
                    }));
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

fn classify_broad(source: &str) -> BroadClause {
    let significant = significant_top_level(source);
    if significant.starts_with(b"?-") {
        BroadClause::Query
    } else if significant.starts_with(b":-") {
        BroadClause::Initialization
    } else if [b":-".as_slice(), b"<=>", b"==>", b"-->"]
        .iter()
        .any(|operator| contains_operator(&significant, operator))
    {
        BroadClause::Predicate
    } else {
        BroadClause::Fact
    }
}

fn fact_signature(source: &str) -> Option<FactSignature<'_>> {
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
                quote = None;
            }
        } else {
            match byte {
                b'\'' | b'"' | b'`' => quote = Some(byte),
                b'(' => {
                    return Some(FactSignature {
                        name: source[..index].trim(),
                        arity: count_arguments(source[index + 1..].strip_suffix(')')?),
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
    let significant = significant_top_level(arguments);
    significant.iter().filter(|byte| **byte == b',').count() + 1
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

fn is_simpagation(significant: &[u8]) -> bool {
    significant
        .windows(3)
        .position(|window| window == b"<=>")
        .is_some_and(|operator| significant[..operator].contains(&b'\\'))
}

fn contains_operator(bytes: &[u8], operator: &[u8]) -> bool {
    bytes
        .windows(operator.len())
        .any(|window| window == operator)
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

impl Entry<'_> {
    pub fn start(&self) -> usize {
        match self {
            Self::Clause(clause) => clause.span().start,
            Self::Group(group) => group.clauses[0].span().start,
            Self::Comment(comment) => comment.span().start,
        }
    }
}

impl Clause<'_> {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Fact(_) => "fact",
            Self::Predicate(Predicate::Regular(_)) => "regular predicate",
            Self::Predicate(Predicate::DCG(_)) => "DCG predicate",
            Self::Predicate(Predicate::CHR(CHRPredicate::OneSided(_))) => "one-sided CHR rule",
            Self::Predicate(Predicate::CHR(CHRPredicate::Simplification(_))) => {
                "simplification CHR rule"
            }
            Self::Predicate(Predicate::CHR(CHRPredicate::Simpagation(_))) => "simpagation CHR rule",
            Self::Query(_) => "query",
            Self::Initialization(_) => "initialization",
        }
    }

    pub fn source(&self) -> &str {
        match self {
            Self::Fact(value) => value.source,
            Self::Predicate(Predicate::Regular(value)) => value.source,
            Self::Predicate(Predicate::DCG(value)) => value.source,
            Self::Predicate(Predicate::CHR(CHRPredicate::OneSided(value))) => value.source,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simplification(value))) => value.source,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simpagation(value))) => value.source,
            Self::Query(value) => value.source,
            Self::Initialization(value) => value.source,
        }
    }

    pub fn span(&self) -> Span {
        match self {
            Self::Fact(value) => value.span,
            Self::Predicate(Predicate::Regular(value)) => value.span,
            Self::Predicate(Predicate::DCG(value)) => value.span,
            Self::Predicate(Predicate::CHR(CHRPredicate::OneSided(value))) => value.span,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simplification(value))) => value.span,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simpagation(value))) => value.span,
            Self::Query(value) => value.span,
            Self::Initialization(value) => value.span,
        }
    }
}

impl Comment<'_> {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Vertical(_) => "vertical",
            Self::Inline(_) => "inline",
            Self::Line(_) => "line",
        }
    }

    pub fn source(&self) -> &str {
        match self {
            Self::Vertical(value) => value.source,
            Self::Inline(value) => value.source,
            Self::Line(value) => value.source,
        }
    }

    pub fn span(&self) -> Span {
        match self {
            Self::Vertical(value) => value.span,
            Self::Inline(value) => value.span,
            Self::Line(value) => value.span,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_document_entries_and_groups_without_comments_affecting_structure() {
        let document = explore_document("person(alice). % one\n% break\nperson(bob).\nother(x).");

        assert_eq!(
            document
                .entries
                .iter()
                .filter(|entry| matches!(entry, Entry::Group(_)))
                .count(),
            1
        );
        let Entry::Group(group) = &document.entries[0] else {
            panic!("matching facts should form the first entry")
        };
        assert_eq!(group.clauses.len(), 2);
    }

    #[test]
    fn group_always_contains_at_least_two_clauses() {
        let document = explore_document("person(alice).\nother(bob).");

        assert!(
            document
                .entries
                .iter()
                .all(|entry| !matches!(entry, Entry::Group(_)))
        );
    }

    #[test]
    fn refines_predicates_recursively() {
        let document = explore_document(
            "regular(X) :- value(X).\nsentence --> noun.\nkept(X) ==> body(X).\nremove(X) <=> body(X).\nnegated(X) <=> \\+ body(X).\nkeep(X) \\ remove(X) <=> body(X).",
        );
        let clauses: Vec<_> = document
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Clause(clause) => Some(clause.label()),
                _ => None,
            })
            .collect();

        assert_eq!(
            clauses,
            [
                "regular predicate",
                "DCG predicate",
                "one-sided CHR rule",
                "simplification CHR rule",
                "simplification CHR rule",
                "simpagation CHR rule"
            ]
        );
    }

    #[test]
    fn discovers_comments_in_later_pass() {
        let document = explore_document("% line\nvalue. % inline\n/* vertical */");
        let labels: Vec<_> = document
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Comment(comment) => Some(comment.label()),
                _ => None,
            })
            .collect();

        assert_eq!(labels, ["line", "inline", "vertical"]);
    }

    #[test]
    fn inline_comment_does_not_split_clause() {
        let document = explore_document("person(X) :- human(X), % explanation\n active(X).");
        let clauses: Vec<_> = document
            .entries
            .iter()
            .filter(|entry| matches!(entry, Entry::Clause(_)))
            .collect();

        assert_eq!(clauses.len(), 1);
    }

    #[test]
    fn counts_nested_fact_arguments() {
        let document = explore_document("person(alice, address(city, street)).");
        let Entry::Clause(clause) = &document.entries[0] else {
            panic!("expected clause")
        };
        let Clause::Fact(fact) = clause.as_ref() else {
            panic!("expected fact")
        };

        assert_eq!((fact.name, fact.arity), ("person", 2));
    }
}
use std::sync::Arc;
