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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExploreOptions {
    pub swi: bool,
}

pub type ItemRef<'source> = Arc<Item<'source>>;
pub type ClauseRef<'source> = Arc<Clause<'source>>;
pub type CommentRef<'source> = Arc<Comment<'source>>;
pub type ContinuousGroupRef<'source> = Arc<ContinuousGroup<'source>>;
pub type InlineCommentRef<'source> = Arc<InlineComment<'source>>;
pub type LineCommentRef<'source> = Arc<LineComment<'source>>;

#[derive(Debug, PartialEq, Eq)]
pub enum Entry<'source> {
    Item(ItemRef<'source>),
    Group(Group<'source>),
    Comment(CommentRef<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Group<'source> {
    Continuous(ContinuousGroupRef<'source>),
    Split(SplitGroup<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ContinuousGroup<'source> {
    pub items: Vec<ItemRef<'source>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SplitGroup<'source> {
    pub groups: Vec<ContinuousGroupRef<'source>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Comment<'source> {
    Vertical(VerticalComment<'source>),
    Block(BlockComment<'source>),
    Inline(InlineCommentRef<'source>),
    Line(LineCommentRef<'source>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerticalComment<'source> {
    pub comments: Vec<InlineCommentRef<'source>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockComment<'source> {
    pub comments: Vec<LineCommentRef<'source>>,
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
pub enum Item<'source> {
    Fact(Fact<'source>),
    Predicate(Predicate<'source>),
    Query(Query<'source>),
    Initialization(Initialization<'source>),
    Macro(MacroItem<'source>),
    Whitespace(Whitespace<'source>),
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
    Macro(MacroPredicate<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct RegularPredicate<'source> {
    pub source: &'source str,
    pub span: Span,
    pub head: &'source str,
    pub clauses: Vec<ClauseRef<'source>>,
    pub tainted: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Clause<'source> {
    pub source: &'source str,
    pub span: Span,
    pub following: Option<ClauseOperator>,
    pub conditional: Option<ConditionalClause<'source>>,
    pub disjunction: Option<DisjunctionClause>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ConditionalClause<'source> {
    pub condition: &'source str,
    pub then_branch: &'source str,
    pub else_branch: &'source str,
    pub multiline: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DisjunctionClause {
    pub rendered: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClauseOperator {
    Conjunction,
    Disjunction,
    VerticalPipe,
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
    pub head: &'source str,
    pub clauses: Vec<ClauseRef<'source>>,
    pub tainted: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SimplificationCHRRule<'source> {
    pub source: &'source str,
    pub span: Span,
    pub head: &'source str,
    pub clauses: Vec<ClauseRef<'source>>,
    pub tainted: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SimpagationCHRRule<'source> {
    pub source: &'source str,
    pub span: Span,
    pub head: &'source str,
    pub clauses: Vec<ClauseRef<'source>>,
    pub tainted: bool,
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

#[derive(Debug, PartialEq, Eq)]
pub struct MacroItem<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MacroPredicate<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Whitespace<'source> {
    VoidSpace(VoidSpace<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct VoidSpace<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BroadItem {
    Fact,
    Predicate,
    MacroPredicate,
    Query,
    Initialization,
    Macro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RawItem<'source> {
    source: &'source str,
    span: Span,
    broad: BroadItem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FactSignature<'source> {
    name: &'source str,
    arity: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroupSignature<'source> {
    Callable(FactSignature<'source>),
    Initialization,
    VoidSpace,
}

pub fn explore_document<'source>(source: &'source str, state: &AppState) -> Document<'source> {
    explore_document_with_options(source, ExploreOptions::default(), state)
}

pub fn explore_document_with_options<'source>(
    source: &'source str,
    options: ExploreOptions,
    state: &AppState,
) -> Document<'source> {
    let raw_items = split_raw_items(source, options);
    let mut items: Vec<_> = raw_items
        .iter()
        .copied()
        .map(|raw| explore_item(raw, state))
        .map(Arc::new)
        .collect();
    items.extend(discover_void_spaces(source).into_iter().map(Arc::new));
    items.sort_by_key(|item| item.span().start);
    let (groups, comments) = std::thread::scope(|scope| {
        let groups = scope.spawn(|| discover_groups(&items, state));
        let comments = scope.spawn(|| find_comments(source, &items, state));
        (
            groups.join().expect("group discovery task failed"),
            comments.join().expect("comment discovery task failed"),
        )
    });
    let mut entries: Vec<_> = items.iter().cloned().map(Entry::Item).collect();
    entries.extend(groups.into_iter().map(Entry::Group));
    entries.extend(comments.into_iter().map(Entry::Comment));
    entries.sort_by_key(Entry::start);
    Document { entries }
}

fn discover_groups<'source>(items: &[ItemRef<'source>], _state: &AppState) -> Vec<Group<'source>> {
    let mut continuous = Vec::new();
    let mut index = 0;
    while index < items.len() {
        let Some(signature) = item_signature(&items[index]) else {
            index += 1;
            continue;
        };
        let mut end = index + 1;
        while end < items.len()
            && item_signature(&items[end]) == Some(signature)
            && items[end].span().start_line <= items[end - 1].span().end_line + 1
        {
            end += 1;
        }
        if end - index >= 2 {
            continuous.push(Arc::new(ContinuousGroup {
                items: items[index..end].to_vec(),
            }));
        }
        index = end;
    }

    let mut groups: Vec<_> = continuous.iter().cloned().map(Group::Continuous).collect();
    let mut index = 0;
    while index < continuous.len() {
        let signature = item_signature(&continuous[index].items[0]).expect("group signature");
        let mut end = index + 1;
        while end < continuous.len()
            && matches!(signature, GroupSignature::Callable(_))
            && item_signature(&continuous[end].items[0]) == Some(signature)
        {
            end += 1;
        }
        if end - index >= 2 {
            groups.push(Group::Split(SplitGroup {
                groups: continuous[index..end].to_vec(),
            }));
        }
        index = end;
    }
    groups
}

fn explore_item<'source>(raw: RawItem<'source>, state: &AppState) -> Item<'source> {
    match raw.broad {
        BroadItem::Fact => {
            let signature = fact_signature(raw.source).expect("fact has signature");
            Item::Fact(Fact {
                source: raw.source,
                span: raw.span,
                name: signature.name,
                arity: signature.arity,
            })
        }
        BroadItem::Predicate => Item::Predicate(explore_predicate(raw, state)),
        BroadItem::MacroPredicate => Item::Predicate(Predicate::Macro(MacroPredicate {
            source: raw.source,
            span: raw.span,
        })),
        BroadItem::Query => Item::Query(Query {
            source: raw.source,
            span: raw.span,
        }),
        BroadItem::Initialization => Item::Initialization(Initialization {
            source: raw.source,
            span: raw.span,
        }),
        BroadItem::Macro => Item::Macro(MacroItem {
            source: raw.source,
            span: raw.span,
        }),
    }
}

fn discover_void_spaces(source: &str) -> Vec<Item<'_>> {
    let mut items = Vec::new();
    let mut start = 0;
    let mut line = 1;
    for (index, byte) in source.bytes().enumerate() {
        if byte != b'\n' {
            continue;
        }
        if source[start..index]
            .bytes()
            .all(|byte| byte.is_ascii_whitespace())
        {
            items.push(Item::Whitespace(Whitespace::VoidSpace(VoidSpace {
                source: &source[start..index + 1],
                span: Span {
                    start,
                    end: index + 1,
                    start_line: line,
                    end_line: line,
                },
            })));
        }
        start = index + 1;
        line += 1;
    }
    items
}

fn explore_predicate<'source>(raw: RawItem<'source>, _state: &AppState) -> Predicate<'source> {
    let significant = significant_top_level(raw.source);
    if contains_operator(&significant, b"-->") {
        Predicate::DCG(DCGPredicate {
            source: raw.source,
            span: raw.span,
        })
    } else if contains_operator(&significant, b"==>") {
        let (head, clauses, tainted) = split_chr_predicate(raw, b"==>");
        Predicate::CHR(CHRPredicate::OneSided(OneSidedCHRRule {
            source: raw.source,
            span: raw.span,
            head,
            clauses,
            tainted,
        }))
    } else if contains_operator(&significant, b"<=>") {
        let (head, clauses, tainted) = split_chr_predicate(raw, b"<=>");
        if is_simpagation(&significant) {
            Predicate::CHR(CHRPredicate::Simpagation(SimpagationCHRRule {
                source: raw.source,
                span: raw.span,
                head,
                clauses,
                tainted,
            }))
        } else {
            Predicate::CHR(CHRPredicate::Simplification(SimplificationCHRRule {
                source: raw.source,
                span: raw.span,
                head,
                clauses,
                tainted,
            }))
        }
    } else {
        let body_start = find_top_level_operator(raw.source, b":-");
        let clauses = body_start.and_then(|_| split_regular_predicate(raw));
        Predicate::Regular(RegularPredicate {
            source: raw.source,
            span: raw.span,
            head: body_start.map_or(raw.source, |start| raw.source[..start].trim()),
            tainted: clauses.is_none(),
            clauses: clauses.unwrap_or_default(),
        })
    }
}

fn split_regular_predicate(raw: RawItem<'_>) -> Option<Vec<ClauseRef<'_>>> {
    split_predicate_clauses(raw, b":-", false)
}

fn split_chr_predicate<'source>(
    raw: RawItem<'source>,
    operator: &[u8],
) -> (&'source str, Vec<ClauseRef<'source>>, bool) {
    let operator_start = find_top_level_operator(raw.source, operator);
    let clauses = operator_start.and_then(|_| split_predicate_clauses(raw, operator, true));
    (
        operator_start.map_or(raw.source, |start| raw.source[..start].trim()),
        clauses.clone().unwrap_or_default(),
        clauses.is_none(),
    )
}

fn split_predicate_clauses<'source>(
    raw: RawItem<'source>,
    predicate_operator: &[u8],
    split_vertical_pipe: bool,
) -> Option<Vec<ClauseRef<'source>>> {
    let body_start =
        find_top_level_operator(raw.source, predicate_operator)? + predicate_operator.len();
    let body_end = raw.source.trim_end().strip_suffix('.')?.len();
    let body = &raw.source[body_start..body_end];
    if let Some(clause) = make_multiline_disjunction_clause(raw, body_start, body) {
        return Some(vec![clause]);
    }
    let mut clauses = Vec::new();
    let mut nesting = Vec::new();
    let mut quote = None;
    let mut index = 0;
    let mut clause_start = 0;
    let mut conditional_start = None;
    let mut conditional_arrow = None;

    while index < body.len() {
        let bytes = body.as_bytes();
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
            index += 1;
            continue;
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
                index += 2;
                while index < bytes.len()
                    && !(bytes[index] == b'*' && bytes.get(index + 1) == Some(&b'/'))
                {
                    index += 1;
                }
                if index == bytes.len() {
                    return None;
                }
                index += 2;
                continue;
            }
            b'(' | b'[' | b'{' => nesting.push(byte),
            b')' | b']' | b'}' => {
                let expected = match byte {
                    b')' => b'(',
                    b']' => b'[',
                    b'}' => b'{',
                    _ => unreachable!(),
                };
                if nesting.pop() != Some(expected) {
                    return None;
                }
            }
            b',' | b';' if nesting.is_empty() && conditional_start.is_none() => {
                let operator = if byte == b',' {
                    ClauseOperator::Conjunction
                } else {
                    ClauseOperator::Disjunction
                };
                clauses.push(make_clause(
                    raw,
                    body_start,
                    body,
                    clause_start,
                    index,
                    Some(operator),
                )?);
                clause_start = index + 1;
            }
            b';' if nesting.is_empty() && conditional_start.is_some() => {
                let start = conditional_start.expect("conditional start");
                let arrow = conditional_arrow.expect("conditional arrow");
                clauses.push(make_conditional_clause(
                    raw, body_start, body, start, arrow, index,
                )?);
                clause_start = body.len();
                conditional_start = None;
                conditional_arrow = None;
                index = body.len();
                continue;
            }
            b'|' if split_vertical_pipe && nesting.is_empty() => {
                clauses.push(make_clause(
                    raw,
                    body_start,
                    body,
                    clause_start,
                    index,
                    Some(ClauseOperator::VerticalPipe),
                )?);
                clause_start = index + 1;
            }
            b'-' if nesting.is_empty() && bytes.get(index + 1) == Some(&b'>') => {
                conditional_start = Some(clause_start);
                conditional_arrow = Some(index);
                index += 1;
            }
            _ => {}
        }
        index += 1;
    }

    if quote.is_some() || !nesting.is_empty() {
        return None;
    }
    if conditional_start.is_some() {
        return None;
    }
    if clause_start < body.len() {
        clauses.push(make_clause(
            raw,
            body_start,
            body,
            clause_start,
            body.len(),
            None,
        )?);
    }
    Some(clauses)
}

fn make_clause<'source>(
    raw: RawItem<'source>,
    body_start: usize,
    body: &'source str,
    start: usize,
    end: usize,
    following: Option<ClauseOperator>,
) -> Option<ClauseRef<'source>> {
    let segment = &body[start..end];
    let leading = segment.len() - segment.trim_start().len();
    let length = segment.trim().len();
    let start = start + leading;
    let end = start + length;
    if start == end {
        return None;
    }
    let absolute_start = raw.span.start + body_start + start;
    let absolute_end = raw.span.start + body_start + end;
    Some(Arc::new(Clause {
        source: &body[start..end],
        following,
        conditional: None,
        disjunction: None,
        span: Span {
            start: absolute_start,
            end: absolute_end,
            start_line: raw.span.start_line
                + raw.source[..body_start + start]
                    .bytes()
                    .filter(|byte| *byte == b'\n')
                    .count(),
            end_line: raw.span.start_line
                + raw.source[..body_start + end]
                    .bytes()
                    .filter(|byte| *byte == b'\n')
                    .count(),
        },
    }))
}

fn make_conditional_clause<'source>(
    raw: RawItem<'source>,
    body_start: usize,
    body: &'source str,
    start: usize,
    arrow: usize,
    semicolon: usize,
) -> Option<ClauseRef<'source>> {
    let else_end = body.len();
    let condition = body[start..arrow].trim();
    let then_branch = body[arrow + 2..semicolon].trim();
    let else_branch = body[semicolon + 1..else_end].trim();
    if condition.is_empty() || then_branch.is_empty() || else_branch.is_empty() {
        return None;
    }
    let source = body[start..else_end].trim();
    let source_start = body[start..else_end].find(source)? + start;
    let absolute_start = raw.span.start + body_start + source_start;
    let absolute_end = absolute_start + source.len();
    Some(Arc::new(Clause {
        source,
        following: None,
        conditional: Some(ConditionalClause {
            condition,
            then_branch,
            else_branch,
            multiline: body[start..arrow]
                .trim_end_matches([' ', '\t'])
                .ends_with('\n')
                || body[arrow + 2..semicolon]
                    .trim_start_matches([' ', '\t'])
                    .starts_with('\n'),
        }),
        disjunction: None,
        span: Span {
            start: absolute_start,
            end: absolute_end,
            start_line: raw.span.start_line
                + raw.source[..body_start + source_start]
                    .bytes()
                    .filter(|byte| *byte == b'\n')
                    .count(),
            end_line: raw.span.start_line
                + raw.source[..body_start + source_start + source.len()]
                    .bytes()
                    .filter(|byte| *byte == b'\n')
                    .count(),
        },
    }))
}

fn make_multiline_disjunction_clause<'source>(
    raw: RawItem<'source>,
    body_start: usize,
    body: &'source str,
) -> Option<ClauseRef<'source>> {
    if find_top_level_operator(body, b"->").is_some() {
        return None;
    }
    let separators = top_level_separators(body)?;
    let first_semicolon = separators
        .iter()
        .position(|(_, separator)| *separator == b';')?;
    if !separators
        .iter()
        .filter(|(_, separator)| *separator == b';')
        .any(|(index, _)| body[..*index].trim_end_matches([' ', '\t']).ends_with('\n'))
    {
        return None;
    }

    let first_semicolon_index = separators[first_semicolon].0;
    let prefix = body[..first_semicolon_index].trim();
    let alignment = prefix
        .rfind(',')
        .map_or(0, |comma| prefix[..=comma].chars().count() + 1);
    let mut branches = Vec::new();
    let mut branch_start = first_semicolon_index + 1;
    let mut final_semicolon = first_semicolon_index;
    for (index, separator) in separators.iter().skip(first_semicolon + 1) {
        if *separator == b';' {
            branches.push(body[branch_start..*index].trim());
            branch_start = index + 1;
            final_semicolon = *index;
        } else {
            break;
        }
    }
    let tail_start = separators
        .iter()
        .find(|(index, separator)| *index > final_semicolon && *separator == b',')
        .map(|(index, _)| *index);
    let final_branch_end = tail_start.unwrap_or(body.len());
    branches.push(body[branch_start..final_branch_end].trim());

    let mut rendered = prefix.to_owned();
    for (index, branch) in branches.iter().enumerate() {
        rendered.push('\n');
        rendered.push_str(&" ".repeat(alignment));
        rendered.push_str("; ");
        rendered.push_str(branch);
        if index + 1 == branches.len() && tail_start.is_some() {
            rendered.push(',');
        }
    }

    if let Some(tail_start) = tail_start {
        let tail = &body[tail_start + 1..];
        let mut row = String::new();
        for segment in tail.split_inclusive(',') {
            let starts_new_row = segment.trim_start_matches([' ', '\t']).starts_with('\n');
            if starts_new_row && !row.is_empty() {
                rendered.push('\n');
                rendered.push_str(&" ".repeat(alignment));
                rendered.push_str(row.trim());
                row.clear();
            }
            if !row.is_empty() {
                row.push(' ');
            }
            row.push_str(segment.trim());
        }
        if !row.is_empty() {
            rendered.push('\n');
            rendered.push_str(&" ".repeat(alignment));
            rendered.push_str(row.trim());
        }
    }

    let source = body.trim();
    let source_start = body.find(source)?;
    Some(Arc::new(Clause {
        source,
        following: None,
        conditional: None,
        disjunction: Some(DisjunctionClause { rendered }),
        span: Span {
            start: raw.span.start + body_start + source_start,
            end: raw.span.start + body_start + source_start + source.len(),
            start_line: raw.span.start_line
                + raw.source[..body_start + source_start]
                    .bytes()
                    .filter(|byte| *byte == b'\n')
                    .count(),
            end_line: raw.span.end_line,
        },
    }))
}

fn top_level_separators(source: &str) -> Option<Vec<(usize, u8)>> {
    let bytes = source.as_bytes();
    let mut separators = Vec::new();
    let mut nesting = Vec::new();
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
                b'(' | b'[' | b'{' => nesting.push(byte),
                b')' | b']' | b'}' => {
                    nesting.pop()?;
                }
                b',' | b';' if nesting.is_empty() => separators.push((index, byte)),
                _ => {}
            }
        }
        index += 1;
    }
    (quote.is_none() && nesting.is_empty()).then_some(separators)
}

fn find_top_level_operator(source: &str, operator: &[u8]) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut nesting: usize = 0;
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
                b')' | b']' | b'}' => nesting = nesting.saturating_sub(1),
                _ if nesting == 0 && bytes[index..].starts_with(operator) => return Some(index),
                _ => {}
            }
        }
        index += 1;
    }
    None
}

fn split_raw_items(source: &str, options: ExploreOptions) -> Vec<RawItem<'_>> {
    let bytes = source.as_bytes();
    let mut items = Vec::new();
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
                    if index < bytes.len() {
                        line += 1;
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
                b'.' if is_item_terminator(bytes, index) => {
                    if let Some((start, start_line)) = start {
                        let end = index + 1;
                        let item_source = &source[start..end];
                        items.push(RawItem {
                            source: item_source,
                            span: Span {
                                start,
                                end,
                                start_line,
                                end_line: line,
                            },
                            broad: classify_broad(item_source, options),
                        });
                    }
                    start = None;
                    nesting.clear();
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
        let item_source = &source[start..];
        items.push(RawItem {
            source: item_source,
            span: Span {
                start,
                end: source.len(),
                start_line,
                end_line: line,
            },
            broad: classify_broad(item_source, options),
        });
    }
    items
}

fn find_comments<'source>(
    source: &'source str,
    items: &[ItemRef<'source>],
    _state: &AppState,
) -> Vec<CommentRef<'source>> {
    let (mut line_comments, inline_comments) = std::thread::scope(|scope| {
        let line_comments = scope.spawn(|| find_line_comments(source));
        let inline_comments = scope.spawn(|| find_inline_comments(source, items));
        (
            line_comments.join().expect("line comment search failed"),
            inline_comments
                .join()
                .expect("inline comment search failed"),
        )
    });
    line_comments.extend(inline_comments);
    line_comments.sort_by_key(|comment| comment.span().start);

    let mut entities: Vec<_> = line_comments.iter().cloned().map(Arc::new).collect();
    entities.extend(
        discover_composite_comments(&line_comments)
            .into_iter()
            .map(Arc::new),
    );
    entities
}

fn find_line_comments(source: &str) -> Vec<Comment<'_>> {
    scan_comments(source, 0, 1)
        .into_iter()
        .filter(|comment| matches!(comment, Comment::Line(_)))
        .collect()
}

fn find_inline_comments<'source>(
    source: &'source str,
    items: &[ItemRef<'source>],
) -> Vec<Comment<'source>> {
    items
        .iter()
        .flat_map(|item| {
            let span = item.span();
            let line_end = source[span.end..]
                .find('\n')
                .map_or(source.len(), |offset| span.end + offset);
            scan_comments(&source[span.start..line_end], span.start, span.start_line)
                .into_iter()
                .filter(|comment| matches!(comment, Comment::Inline(_)))
        })
        .collect()
}

fn scan_comments(source: &str, offset: usize, first_line: usize) -> Vec<Comment<'_>> {
    let bytes = source.as_bytes();
    let mut comments = Vec::new();
    let mut index = 0;
    let mut line = first_line;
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
                    let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
                    let inline = source[line_start..start]
                        .chars()
                        .any(|character| !character.is_whitespace());
                    while index < bytes.len() && bytes[index] != b'\n' {
                        index += 1;
                    }
                    let comment_start = if inline { start } else { line_start };
                    let comment_source = &source[comment_start..index];
                    let span = Span {
                        start: offset + comment_start,
                        end: offset + index,
                        start_line: line,
                        end_line: line,
                    };
                    comments.push(if inline {
                        Comment::Inline(Arc::new(InlineComment {
                            source: comment_source,
                            span,
                        }))
                    } else {
                        Comment::Line(Arc::new(LineComment {
                            source: comment_source,
                            span,
                        }))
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
                    comments.push(Comment::Line(Arc::new(LineComment {
                        source: &source[start..index],
                        span: Span {
                            start: offset + start,
                            end: offset + index,
                            start_line,
                            end_line: line,
                        },
                    })));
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

fn discover_composite_comments<'source>(comments: &[Comment<'source>]) -> Vec<Comment<'source>> {
    let mut composites = Vec::new();
    let mut index = 0;
    while index < comments.len() {
        match &comments[index] {
            Comment::Inline(_) => {
                let mut members = Vec::new();
                let mut expected_line = comments[index].span().start_line;
                while let Some(Comment::Inline(comment)) = comments.get(index)
                    && comment.span.start_line == expected_line
                {
                    members.push(Arc::clone(comment));
                    expected_line += 1;
                    index += 1;
                }
                if members.len() >= 2 {
                    composites.push(Comment::Vertical(VerticalComment { comments: members }));
                }
            }
            Comment::Line(_) => {
                let mut members = Vec::new();
                let mut expected_line = comments[index].span().start_line;
                while let Some(Comment::Line(comment)) = comments.get(index)
                    && comment.span.start_line == expected_line
                {
                    members.push(Arc::clone(comment));
                    expected_line += 1;
                    index += 1;
                }
                if members.len() >= 2 {
                    composites.push(Comment::Block(BlockComment { comments: members }));
                }
            }
            Comment::Vertical(_) | Comment::Block(_) => index += 1,
        }
    }
    composites
}

fn classify_broad(source: &str, options: ExploreOptions) -> BroadItem {
    let significant = significant_top_level(source);
    if options.swi && source.trim_start().starts_with("#define") {
        if contains_operator(&significant, b":-") {
            BroadItem::MacroPredicate
        } else {
            BroadItem::Macro
        }
    } else if significant.starts_with(b"?-") {
        BroadItem::Query
    } else if significant.starts_with(b":-") {
        BroadItem::Initialization
    } else if [b":-".as_slice(), b"<=>", b"==>", b"-->"]
        .iter()
        .any(|operator| contains_operator(&significant, operator))
    {
        BroadItem::Predicate
    } else {
        BroadItem::Fact
    }
}

fn fact_signature(source: &str) -> Option<FactSignature<'_>> {
    let source = source.trim().strip_suffix('.')?.trim();
    term_signature(source)
}

fn term_signature(source: &str) -> Option<FactSignature<'_>> {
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

fn item_signature<'source>(item: &Item<'source>) -> Option<GroupSignature<'source>> {
    match item {
        Item::Fact(fact) => Some(GroupSignature::Callable(FactSignature {
            name: fact.name,
            arity: fact.arity,
        })),
        Item::Predicate(_) => {
            let source = item.source();
            let operator = [":-", "-->", "<=>", "==>"]
                .iter()
                .filter_map(|operator| source.find(operator))
                .min()?;
            term_signature(source[..operator].trim()).map(GroupSignature::Callable)
        }
        Item::Initialization(_) => Some(GroupSignature::Initialization),
        Item::Whitespace(Whitespace::VoidSpace(_)) => Some(GroupSignature::VoidSpace),
        _ => None,
    }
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

fn is_item_terminator(bytes: &[u8], index: usize) -> bool {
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

impl Document<'_> {
    pub fn render(&self) -> String {
        let vertical_members: Vec<_> = self
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Comment(comment) => match comment.as_ref() {
                    Comment::Vertical(vertical) => Some(vertical),
                    _ => None,
                },
                _ => None,
            })
            .flat_map(|vertical| vertical.comments.iter().map(|comment| comment.span.start))
            .collect();
        let block_members: Vec<_> = self
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Comment(comment) => match comment.as_ref() {
                    Comment::Block(block) => Some(block),
                    _ => None,
                },
                _ => None,
            })
            .flat_map(|block| block.comments.iter().map(|comment| comment.span.start))
            .collect();
        let mut entries: Vec<_> = self
            .entries
            .iter()
            .filter(|entry| match entry {
                Entry::Item(_) => true,
                Entry::Comment(comment) => {
                    matches!(comment.as_ref(), Comment::Block(_))
                        || matches!(
                            comment.as_ref(),
                            Comment::Inline(inline) if !vertical_members.contains(&inline.span.start)
                        )
                        || matches!(
                            comment.as_ref(),
                            Comment::Line(line) if !block_members.contains(&line.span.start)
                        )
                }
                Entry::Group(_) => false,
            })
            .collect();
        entries.sort_by_key(|entry| entry.start());

        let mut buffer = RenderBuffer::default();
        apply_document_spacing(&entries, &self.entries, &mut buffer);
        for entry in &self.entries {
            if let Entry::Comment(comment) = entry
                && let Comment::Vertical(vertical) = comment.as_ref()
            {
                vertical.compose(&mut buffer);
            }
        }
        for entry in entries {
            match entry {
                Entry::Item(item) => item.render(&mut buffer),
                Entry::Comment(comment) => comment.compose(&mut buffer),
                Entry::Group(_) => {}
            }
            buffer.complete_through(entry.end_line());
        }
        buffer.finish()
    }
}

fn apply_document_spacing(
    entries: &[&Entry<'_>],
    all_entries: &[Entry<'_>],
    buffer: &mut RenderBuffer,
) {
    let layout_entries: Vec<_> = entries
        .iter()
        .copied()
        .filter(|entry| is_layout_entry(entry, all_entries))
        .collect();
    for pair in layout_entries.windows(2) {
        if let Some(blank_lines) = spacing_between(pair[0], pair[1], all_entries) {
            buffer.set_spacing(pair[0].end_line(), pair[1].start_line(), blank_lines);
        }
    }
}

fn is_layout_entry(entry: &Entry<'_>, entries: &[Entry<'_>]) -> bool {
    match entry {
        Entry::Item(item) => !matches!(item.as_ref(), Item::Whitespace(_)),
        Entry::Comment(comment) => {
            if matches!(comment.as_ref(), Comment::Inline(_) | Comment::Vertical(_)) {
                return false;
            }
            !entries.iter().any(|entry| match entry {
                Entry::Item(item) if !matches!(item.as_ref(), Item::Whitespace(_)) => {
                    let item = item.span();
                    let comment = comment.span();
                    item.start_line <= comment.start_line && comment.end_line <= item.end_line
                }
                _ => false,
            })
        }
        Entry::Group(_) => false,
    }
}

fn spacing_between(previous: &Entry<'_>, next: &Entry<'_>, entries: &[Entry<'_>]) -> Option<usize> {
    if matches!(
        previous,
        Entry::Comment(comment) if matches!(comment.as_ref(), Comment::Block(_))
    ) {
        return Some(1);
    }

    match (entry_item(previous), entry_item(next)) {
        (Some(previous), Some(next)) => spacing_between_items(previous, next, entries),
        (Some(item), None) | (None, Some(item)) if item_group(item, entries).is_none() => {
            Some(free_item_spacing(item))
        }
        _ => None,
    }
}

fn spacing_between_items(
    previous: &ItemRef<'_>,
    next: &ItemRef<'_>,
    entries: &[Entry<'_>],
) -> Option<usize> {
    let previous_group = item_group(previous, entries);
    let next_group = item_group(next, entries);
    match (previous_group, next_group) {
        (Some(previous_group), Some(next_group)) if Arc::ptr_eq(previous_group, next_group) => {
            if matches!(previous.as_ref(), Item::Predicate(_))
                && previous_group
                    .items
                    .iter()
                    .filter(|item| item_renders_multiline(item))
                    .count()
                    >= 2
            {
                Some(1)
            } else {
                Some(0)
            }
        }
        (Some(_), Some(_)) => {
            if matches!(previous.as_ref(), Item::Initialization(_))
                && matches!(next.as_ref(), Item::Initialization(_))
            {
                return Some(1);
            }
            let previous = predicate_signature(previous);
            let next = predicate_signature(next);
            if matches!((previous, next), (Some(left), Some(right)) if left.name == right.name && left.arity != right.arity)
            {
                Some(1)
            } else {
                Some(2)
            }
        }
        (None, None) => Some(1),
        (None, Some(_)) => Some(free_item_spacing(previous)),
        (Some(_), None) => Some(free_item_spacing(next)),
    }
}

fn entry_item<'entry, 'source>(entry: &'entry Entry<'source>) -> Option<&'entry ItemRef<'source>> {
    match entry {
        Entry::Item(item) => Some(item),
        Entry::Group(_) | Entry::Comment(_) => None,
    }
}

fn item_group<'a>(
    item: &ItemRef<'_>,
    entries: &'a [Entry<'_>],
) -> Option<&'a ContinuousGroupRef<'a>> {
    entries.iter().find_map(|entry| match entry {
        Entry::Group(Group::Continuous(group))
            if group.items.iter().any(|member| Arc::ptr_eq(member, item)) =>
        {
            Some(group)
        }
        _ => None,
    })
}

fn predicate_signature<'source>(item: &'source ItemRef<'source>) -> Option<FactSignature<'source>> {
    if !matches!(item.as_ref(), Item::Predicate(_)) {
        return None;
    }
    match item_signature(item)? {
        GroupSignature::Callable(signature) => Some(signature),
        GroupSignature::Initialization | GroupSignature::VoidSpace => None,
    }
}

fn free_item_spacing(item: &ItemRef<'_>) -> usize {
    if item_renders_multiline(item) { 2 } else { 1 }
}

fn item_renders_multiline(item: &ItemRef<'_>) -> bool {
    match item.as_ref() {
        Item::Predicate(Predicate::Regular(predicate)) => !predicate.renders_inline(),
        Item::Predicate(Predicate::CHR(CHRPredicate::OneSided(predicate))) => !predicate.tainted,
        Item::Predicate(Predicate::CHR(CHRPredicate::Simplification(predicate))) => {
            !predicate.tainted
        }
        Item::Predicate(Predicate::CHR(CHRPredicate::Simpagation(predicate))) => !predicate.tainted,
        item => item.span().start_line < item.span().end_line,
    }
}

impl Item<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::Fact(value) => value.render(buffer),
            Self::Predicate(value) => value.render(buffer),
            Self::Query(value) => value.render(buffer),
            Self::Initialization(value) => value.render(buffer),
            Self::Macro(value) => value.render(buffer),
            Self::Whitespace(value) => value.render(buffer),
        }
    }
}

impl Fact<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_discovered_source(self.span.start_line, self.source);
    }
}

impl Predicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::Regular(value) => value.render(buffer),
            Self::DCG(value) => value.render(buffer),
            Self::CHR(value) => value.render(buffer),
            Self::Macro(value) => value.render(buffer),
        }
    }
}

impl RegularPredicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        if self.tainted {
            buffer.push_discovered_source(self.span.start_line, self.source);
            return;
        }
        if self.renders_inline() {
            buffer.push_code_block(
                self.span.start_line,
                &format!("{} :- {}.", self.head, self.clauses[0].render()),
            );
            return;
        }
        buffer.push_code_block(self.span.start_line, &format!("{} :-", self.head));
        compose_clauses(buffer, &self.clauses);
        buffer.append_to_last_line(".");
    }

    fn renders_inline(&self) -> bool {
        !self.tainted
            && !self.head.contains('\n')
            && self.clauses.len() == 1
            && !self.clauses[0].render().contains('\n')
    }
}

impl Clause<'_> {
    pub fn render(&self) -> String {
        if let Some(disjunction) = &self.disjunction {
            return disjunction.rendered.clone();
        }
        let Some(conditional) = &self.conditional else {
            return self.source.to_owned();
        };
        if conditional.multiline {
            format!(
                "{}\n-> {}\n;  {}",
                conditional.condition, conditional.then_branch, conditional.else_branch
            )
        } else {
            format!(
                "{} -> {} ; {}",
                conditional.condition, conditional.then_branch, conditional.else_branch
            )
        }
    }
}

impl ClauseOperator {
    fn render(self) -> &'static str {
        match self {
            Self::Conjunction => ",",
            Self::Disjunction => ";",
            Self::VerticalPipe => " |",
        }
    }
}

impl DCGPredicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_discovered_source(self.span.start_line, self.source);
    }
}

impl OneSidedCHRRule<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        render_chr_rule(
            buffer,
            self.source,
            self.span,
            self.head,
            &self.clauses,
            self.tainted,
            "==>",
        );
    }
}

impl SimplificationCHRRule<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        render_chr_rule(
            buffer,
            self.source,
            self.span,
            self.head,
            &self.clauses,
            self.tainted,
            "<=>",
        );
    }
}

impl SimpagationCHRRule<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        render_chr_rule(
            buffer,
            self.source,
            self.span,
            self.head,
            &self.clauses,
            self.tainted,
            "<=>",
        );
    }
}

fn render_chr_rule(
    buffer: &mut RenderBuffer,
    source: &str,
    span: Span,
    head: &str,
    clauses: &[ClauseRef<'_>],
    tainted: bool,
    operator: &str,
) {
    if tainted {
        buffer.push_discovered_source(span.start_line, source);
        return;
    }
    buffer.push_code_block(span.start_line, &format!("{head} {operator}"));
    compose_clauses(buffer, clauses);
    buffer.append_to_last_line(".");
}

fn compose_clauses(buffer: &mut RenderBuffer, clauses: &[ClauseRef<'_>]) {
    for clause in clauses {
        if clause.disjunction.is_some() {
            buffer.push_aligned_clause(clause.span.start_line, &clause.render());
        } else {
            buffer.push_clause(clause.span.start_line, &clause.render());
        }
        if let Some(operator) = clause.following {
            buffer.append_to_last_line(operator.render());
        }
    }
}

impl Query<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_discovered_source(self.span.start_line, self.source);
    }
}

impl Initialization<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_discovered_source(self.span.start_line, self.source);
    }
}

impl MacroItem<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_discovered_source(self.span.start_line, self.source);
    }
}

impl MacroPredicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_discovered_source(self.span.start_line, self.source);
    }
}

impl VoidSpace<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_void(self.span.start_line);
    }
}

impl Whitespace<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::VoidSpace(value) => value.render(buffer),
        }
    }
}

impl CHRPredicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::OneSided(value) => value.render(buffer),
            Self::Simplification(value) => value.render(buffer),
            Self::Simpagation(value) => value.render(buffer),
        }
    }
}

impl Comment<'_> {
    pub fn compose(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::Inline(value) => buffer.attach_inline(value.span.start_line, &value.render()),
            Self::Line(value) => buffer.push_block(value.span.start_line, value.render()),
            Self::Vertical(value) => value.compose(buffer),
            Self::Block(value) => value.compose(buffer),
        }
    }
}

impl VerticalComment<'_> {
    pub fn compose(&self, buffer: &mut RenderBuffer) {
        buffer.schedule_vertical(
            self.comments
                .iter()
                .map(|comment| (comment.span.start_line, comment.render())),
        );
    }
}

impl BlockComment<'_> {
    pub fn compose(&self, buffer: &mut RenderBuffer) {
        for comment in &self.comments {
            buffer.push_block(
                comment.span.start_line,
                move_line_comment_marker(&comment.render()),
            );
        }
    }
}

impl InlineComment<'_> {
    pub fn render(&self) -> String {
        normalize_comment_spacing(self.source)
    }
}

impl LineComment<'_> {
    pub fn render(&self) -> String {
        normalize_comment_spacing(self.source)
    }
}

fn normalize_comment_spacing(source: &str) -> String {
    let Some(marker) = source.find('%') else {
        return source.to_owned();
    };
    let content = marker + 1;
    if source[content..].starts_with(char::is_whitespace) || content == source.len() {
        source.to_owned()
    } else {
        format!("{} {}", &source[..content], &source[content..])
    }
}

fn move_line_comment_marker(source: &str) -> String {
    let trimmed = source.trim_start();
    let Some(content) = trimmed.strip_prefix('%') else {
        return source.to_owned();
    };
    let indentation = &source[..source.len() - trimmed.len()];
    format!("%{indentation}{content}")
}

impl Entry<'_> {
    pub fn start(&self) -> usize {
        match self {
            Self::Item(item) => item.span().start,
            Self::Group(Group::Continuous(group)) => group.items[0].span().start,
            Self::Group(Group::Split(group)) => group.groups[0].items[0].span().start,
            Self::Comment(comment) => comment.span().start,
        }
    }

    pub fn end_line(&self) -> usize {
        match self {
            Self::Item(item) => item.span().end_line,
            Self::Group(Group::Continuous(group)) => {
                group
                    .items
                    .last()
                    .expect("continuous group member")
                    .span()
                    .end_line
            }
            Self::Group(Group::Split(group)) => {
                group
                    .groups
                    .last()
                    .expect("split group member")
                    .items
                    .last()
                    .expect("continuous group member")
                    .span()
                    .end_line
            }
            Self::Comment(comment) => comment.span().end_line,
        }
    }

    pub fn start_line(&self) -> usize {
        match self {
            Self::Item(item) => item.span().start_line,
            Self::Group(Group::Continuous(group)) => group.items[0].span().start_line,
            Self::Group(Group::Split(group)) => group.groups[0].items[0].span().start_line,
            Self::Comment(comment) => comment.span().start_line,
        }
    }
}

impl<'source> Item<'source> {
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
            Self::Predicate(Predicate::Macro(_)) => "macro predicate",
            Self::Query(_) => "query",
            Self::Initialization(_) => "initialization",
            Self::Macro(_) => "macro item",
            Self::Whitespace(Whitespace::VoidSpace(_)) => "void space",
        }
    }

    pub fn source(&self) -> &'source str {
        match self {
            Self::Fact(value) => value.source,
            Self::Predicate(Predicate::Regular(value)) => value.source,
            Self::Predicate(Predicate::DCG(value)) => value.source,
            Self::Predicate(Predicate::CHR(CHRPredicate::OneSided(value))) => value.source,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simplification(value))) => value.source,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simpagation(value))) => value.source,
            Self::Predicate(Predicate::Macro(value)) => value.source,
            Self::Query(value) => value.source,
            Self::Initialization(value) => value.source,
            Self::Macro(value) => value.source,
            Self::Whitespace(Whitespace::VoidSpace(value)) => value.source,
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
            Self::Predicate(Predicate::Macro(value)) => value.span,
            Self::Query(value) => value.span,
            Self::Initialization(value) => value.span,
            Self::Macro(value) => value.span,
            Self::Whitespace(Whitespace::VoidSpace(value)) => value.span,
        }
    }
}

impl Comment<'_> {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Vertical(_) => "vertical",
            Self::Block(_) => "block",
            Self::Inline(_) => "inline",
            Self::Line(_) => "line",
        }
    }

    pub fn source(&self) -> Option<&str> {
        match self {
            Self::Vertical(_) | Self::Block(_) => None,
            Self::Inline(value) => Some(value.source),
            Self::Line(value) => Some(value.source),
        }
    }

    pub fn span(&self) -> Span {
        match self {
            Self::Vertical(value) => merge_spans(
                value
                    .comments
                    .first()
                    .expect("vertical comment member")
                    .span,
                value.comments.last().expect("vertical comment member").span,
            ),
            Self::Block(value) => merge_spans(
                value.comments.first().expect("block comment member").span,
                value.comments.last().expect("block comment member").span,
            ),
            Self::Inline(value) => value.span,
            Self::Line(value) => value.span,
        }
    }
}

fn merge_spans(first: Span, last: Span) -> Span {
    Span {
        start: first.start,
        end: last.end,
        start_line: first.start_line,
        end_line: last.end_line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn explore_document(source: &str) -> Document<'_> {
        super::explore_document(source, &AppState::default())
    }

    fn explore_document_with_options(source: &str, options: ExploreOptions) -> Document<'_> {
        super::explore_document_with_options(source, options, &AppState::default())
    }

    #[test]
    fn builds_document_entries_and_groups_without_comments_affecting_structure() {
        let document = explore_document(
            "person(alice).\nperson(bob).\n% break\nperson(carol).\nperson(dan).\nother(x).",
        );

        assert_eq!(
            document
                .entries
                .iter()
                .filter(|entry| matches!(entry, Entry::Group(_)))
                .count(),
            3
        );
        let Some(Entry::Group(Group::Split(group))) = document
            .entries
            .iter()
            .find(|entry| matches!(entry, Entry::Group(Group::Split(_))))
        else {
            panic!("separated matching facts need continuous groups before they can split")
        };
        assert_eq!(group.groups.len(), 2);
    }

    #[test]
    fn group_always_contains_at_least_two_items() {
        let document = explore_document("person(alice).\nother(bob).");

        assert!(
            document
                .entries
                .iter()
                .all(|entry| !matches!(entry, Entry::Group(_)))
        );
    }

    #[test]
    fn groups_reference_existing_item_entities() {
        let document = explore_document("person(alice).\nperson(bob).");
        let items: Vec<_> = document
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Item(item) if !matches!(item.as_ref(), Item::Whitespace(_)) => Some(item),
                _ => None,
            })
            .collect();
        let group = document.entries.iter().find_map(|entry| match entry {
            Entry::Group(Group::Continuous(group)) => Some(group),
            _ => None,
        });

        let group = group.expect("continuous group");
        assert!(Arc::ptr_eq(items[0], &group.items[0]));
        assert!(Arc::ptr_eq(items[1], &group.items[1]));
    }

    #[test]
    fn groups_matching_predicates() {
        let document = explore_document("person(X) :- human(X).\nperson(X) :- active(X).");

        assert!(
            document
                .entries
                .iter()
                .any(|entry| matches!(entry, Entry::Group(Group::Continuous(_))))
        );
    }

    #[test]
    fn grouped_single_clause_predicates_render_inline_without_spacing() {
        let document = explore_document("page(P) :- anon_page(P).\npage(P) :- auth_page(P).");

        assert_eq!(
            document.render(),
            "page(P) :- anon_page(P).\npage(P) :- auth_page(P)."
        );
    }

    #[test]
    fn multiline_single_clause_predicate_stays_multiline() {
        let document = explore_document("value(X) :- body([one,\ntwo]).");

        assert_eq!(
            document.render(),
            "value(X) :-\n    body([\n            one,\n            two\n    ])."
        );
    }

    #[test]
    fn groups_continuous_initialization_items() {
        let document = explore_document(
            ":- use_module(a).\n:- use_module(b).\n\n:- initialization(main).\n:- setting(value).",
        );
        let groups: Vec<_> = document
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Group(Group::Continuous(group)) => Some(group),
                _ => None,
            })
            .collect();

        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].items.len(), 2);
        assert_eq!(groups[1].items.len(), 2);
        assert!(
            document
                .entries
                .iter()
                .all(|entry| !matches!(entry, Entry::Group(Group::Split(_))))
        );
    }

    #[test]
    fn trailing_inline_comments_do_not_split_fact_group() {
        let source = (1..=9)
            .map(|number| format!("anon_page(page_{number}). % /{number}\n"))
            .collect::<String>();
        let document = explore_document(&source);

        let group = document.entries.iter().find_map(|entry| match entry {
            Entry::Group(Group::Continuous(group)) => Some(group),
            _ => None,
        });
        let vertical = document.entries.iter().find_map(|entry| match entry {
            Entry::Comment(comment) => match comment.as_ref() {
                Comment::Vertical(comment) => Some(comment),
                _ => None,
            },
            _ => None,
        });

        assert_eq!(group.expect("continuous fact group").items.len(), 9);
        assert_eq!(vertical.expect("vertical inline comment").comments.len(), 9);
    }

    #[test]
    fn refines_predicates_recursively() {
        let document = explore_document(
            "regular(X) :- value(X).\nsentence --> noun.\nkept(X) ==> body(X).\nremove(X) <=> body(X).\nnegated(X) <=> \\+ body(X).\nkeep(X) \\ remove(X) <=> body(X).",
        );
        let items: Vec<_> = document
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Item(item) => Some(item.label()),
                _ => None,
            })
            .collect();

        assert_eq!(
            items,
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
    fn splits_regular_predicate_into_top_level_clauses() {
        let document = explore_document(
            "route(X) :- first(X, pair(a, b)), (guard(X); fallback(X)), ready(X) -> go(X); stop(X).",
        );
        let Entry::Item(item) = &document.entries[0] else {
            panic!("expected item")
        };
        let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
            panic!("expected regular predicate")
        };

        assert!(!predicate.tainted);
        assert_eq!(
            predicate
                .clauses
                .iter()
                .map(|clause| clause.source)
                .collect::<Vec<_>>(),
            [
                "first(X, pair(a, b))",
                "(guard(X); fallback(X))",
                "ready(X) -> go(X); stop(X)"
            ]
        );
        assert!(predicate.clauses[2].conditional.is_some());
    }

    #[test]
    fn conditional_is_one_clause_and_formats_from_arrow_newline() {
        let compact = explore_document("value(X) :- a(X) -> b(X) ; c(X).");
        let multiline = explore_document("value(X) :- a(X) ->\n b(X) ; c(X).");

        assert_eq!(compact.render(), "value(X) :- a(X) -> b(X) ; c(X).");
        assert_eq!(
            multiline.render(),
            "value(X) :-\n    a(X)\n    -> b(X)\n    ;  c(X)."
        );
        let Entry::Item(item) = &multiline.entries[0] else {
            panic!("expected item")
        };
        let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
            panic!("expected regular predicate")
        };
        assert_eq!(predicate.clauses.len(), 1);
        assert!(
            predicate.clauses[0]
                .conditional
                .as_ref()
                .expect("conditional clause")
                .multiline
        );
        let rendered = multiline.render();
        assert_eq!(explore_document(&rendered).render(), rendered);
    }

    #[test]
    fn multiline_disjunction_is_one_clause_and_aligns_from_user_breaks() {
        let first = explore_document("test :- hello, one\n; two ; three ; four, end, is, near.");
        let second = explore_document("test :- hello, one ; two\n; three\n; four, end.");
        let trailing =
            explore_document("test :- hello, one ; two\n; three\n; four, end,\nis, near.");

        assert_eq!(
            first.render(),
            "test :-\n    hello, one\n           ; two\n           ; three\n           ; four,\n           end, is, near."
        );
        assert_eq!(
            second.render(),
            "test :-\n    hello, one\n           ; two\n           ; three\n           ; four,\n           end."
        );
        assert_eq!(
            trailing.render(),
            "test :-\n    hello, one\n           ; two\n           ; three\n           ; four,\n           end,\n           is, near."
        );
        let Entry::Item(item) = &first.entries[0] else {
            panic!("expected item")
        };
        let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
            panic!("expected regular predicate")
        };
        assert_eq!(predicate.clauses.len(), 1);
        assert!(predicate.clauses[0].disjunction.is_some());
        let rendered = trailing.render();
        assert_eq!(explore_document(&rendered).render(), rendered);
    }

    #[test]
    fn splits_and_formats_chr_rules_with_vertical_pipe() {
        assert_eq!(
            explore_document(
                "kept(X) ==> guard(X) | first(X), second(X).\nremove(X) <=> body(X).\nkeep(X) \\ remove(X) <=> guard(X) | body(X)."
            )
            .render(),
            "kept(X) ==>\n    guard(X) |\n    first(X),\n    second(X).\n\nremove(X) <=>\n    body(X).\n\nkeep(X) \\ remove(X) <=>\n    guard(X) |\n    body(X)."
        );
    }

    #[test]
    fn chr_clause_splitters_only_apply_at_top_level() {
        let document =
            explore_document("rule(X) ==> member(X, [head|tail]), call((left(X) | right(X))).");
        let Entry::Item(item) = &document.entries[0] else {
            panic!("expected item")
        };
        let Item::Predicate(Predicate::CHR(CHRPredicate::OneSided(rule))) = item.as_ref() else {
            panic!("expected one-sided CHR rule")
        };

        assert!(!rule.tainted);
        assert_eq!(rule.clauses.len(), 2);
        assert_eq!(rule.clauses[0].source, "member(X, [head|tail])");
        assert_eq!(rule.clauses[1].source, "call((left(X) | right(X)))");
    }

    #[test]
    fn taints_unbalanced_chr_rule_without_exposing_clauses() {
        let document = explore_document("broken(X) ==> guard(X) | body((X).");
        let Entry::Item(item) = &document.entries[0] else {
            panic!("expected item")
        };
        let Item::Predicate(Predicate::CHR(CHRPredicate::OneSided(rule))) = item.as_ref() else {
            panic!("expected one-sided CHR rule")
        };

        assert!(rule.tainted);
        assert!(rule.clauses.is_empty());
        assert_eq!(document.render(), "broken(X) ==> guard(X) | body((X).");
    }

    #[test]
    fn ignores_clause_operators_in_quotes_and_comments() {
        let document =
            explore_document("value(X) :- text('a,b;->'), first(X), % ignored , ; ->\n second(X).");
        let Entry::Item(item) = &document.entries[0] else {
            panic!("expected item")
        };
        let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
            panic!("expected regular predicate")
        };

        assert_eq!(predicate.clauses.len(), 3);
        assert_eq!(predicate.clauses[0].source, "text('a,b;->')");
        assert_eq!(predicate.clauses[2].source, "% ignored , ; ->\n second(X)");
    }

    #[test]
    fn taints_unbalanced_regular_predicate_without_exposing_clauses() {
        let document = explore_document("broken(X) :- first(X), second((X).\nhealthy.");
        let Entry::Item(item) = &document.entries[0] else {
            panic!("expected item")
        };
        let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
            panic!("expected regular predicate")
        };

        assert!(predicate.tainted);
        assert!(predicate.clauses.is_empty());
        assert_eq!(
            document
                .entries
                .iter()
                .filter(|entry| matches!(entry, Entry::Item(_)))
                .count(),
            2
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

        assert_eq!(labels, ["line", "inline", "line"]);
    }

    #[test]
    fn composite_comments_reference_primitive_comments() {
        let document = explore_document("a. % first\nb. % second\n% line one\n% line two\n");

        let vertical = document.entries.iter().find_map(|entry| match entry {
            Entry::Comment(comment) => match comment.as_ref() {
                Comment::Vertical(comment) => Some(comment),
                _ => None,
            },
            _ => None,
        });
        let block = document.entries.iter().find_map(|entry| match entry {
            Entry::Comment(comment) => match comment.as_ref() {
                Comment::Block(comment) => Some(comment),
                _ => None,
            },
            _ => None,
        });

        assert_eq!(vertical.expect("vertical comment").comments.len(), 2);
        assert_eq!(block.expect("block comment").comments.len(), 2);
    }

    #[test]
    fn block_comment_renders_members_and_moves_indented_markers() {
        let document = explore_document("%portray(s(S,L,V,H)) :- \n  %format(\"Step: ~d\", [S]).");

        assert_eq!(
            document.render(),
            "% portray(s(S,L,V,H)) :- \n%   format(\"Step: ~d\", [S])."
        );
    }

    #[test]
    fn standalone_line_comment_keeps_placement() {
        let document = explore_document("  %explanation");

        assert_eq!(document.render(), "  % explanation");
    }

    #[test]
    fn inline_comment_ensures_space_after_marker() {
        let document = explore_document("fact. %explanation");

        assert_eq!(document.render(), "fact. % explanation");
    }

    #[test]
    fn primitive_comments_render_without_contextual_placement() {
        let document = explore_document("  %line\nfact. %inline");
        let comments: Vec<_> = document
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Comment(comment) => match comment.as_ref() {
                    Comment::Line(comment) => Some(comment.render()),
                    Comment::Inline(comment) => Some(comment.render()),
                    Comment::Vertical(_) | Comment::Block(_) => None,
                },
                _ => None,
            })
            .collect();

        assert_eq!(comments, ["  % line", "% inline"]);
    }

    #[test]
    fn inline_comment_does_not_split_item() {
        let document = explore_document("person(X) :- human(X), % explanation\n active(X).");
        let items: Vec<_> = document
            .entries
            .iter()
            .filter(|entry| matches!(entry, Entry::Item(_)))
            .collect();

        assert_eq!(items.len(), 1);
    }

    #[test]
    fn comments_are_ignored_during_item_discovery() {
        let document = explore_document(
            "% heading\n/* before */\n\nfact. % after\npredicate(X) :- % middle\n body(X).",
        );
        let items: Vec<_> = document
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Item(item) if !matches!(item.as_ref(), Item::Whitespace(_)) => Some(item),
                _ => None,
            })
            .collect();

        assert_eq!(items.len(), 2);
        assert_eq!(items[0].source(), "fact.");
        assert_eq!(items[0].span().start_line, 4);
        assert_eq!(items[1].source(), "predicate(X) :- % middle\n body(X).");
        assert_eq!(items[1].span().start_line, 5);
        assert_eq!(items[1].span().end_line, 6);
    }

    #[test]
    fn discovers_whitespace_only_lines_as_void_space_items() {
        let document = explore_document("first.\n\n   \n\t\nsecond.");
        let void_spaces: Vec<_> = document
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Item(item) => match item.as_ref() {
                    Item::Whitespace(Whitespace::VoidSpace(space)) => Some(space),
                    _ => None,
                },
                _ => None,
            })
            .collect();

        assert_eq!(void_spaces.len(), 3);
        assert_eq!(void_spaces[0].span.start_line, 2);
        assert_eq!(void_spaces[0].source, "\n");
        assert_eq!(void_spaces[1].source, "   \n");
        assert_eq!(void_spaces[2].source, "\t\n");
    }

    #[test]
    fn groups_consecutive_void_space_items() {
        let document = explore_document("first.\n\n\nsecond.");
        let group = document.entries.iter().find_map(|entry| match entry {
            Entry::Group(Group::Continuous(group))
                if matches!(
                    group.items[0].as_ref(),
                    Item::Whitespace(Whitespace::VoidSpace(_))
                ) =>
            {
                Some(group)
            }
            _ => None,
        });

        assert_eq!(group.expect("continuous void-space group").items.len(), 2);
    }

    #[test]
    fn one_void_space_remains_an_individual_item() {
        let document = explore_document("first.\n\nsecond.");

        assert!(document.entries.iter().all(|entry| !matches!(
            entry,
            Entry::Group(Group::Continuous(group))
                if matches!(
                    group.items[0].as_ref(),
                    Item::Whitespace(Whitespace::VoidSpace(_))
                )
        )));
    }

    #[test]
    fn counts_nested_fact_arguments() {
        let document = explore_document("person(alice, address(city, street)).");
        let Entry::Item(item) = &document.entries[0] else {
            panic!("expected item")
        };
        let Item::Fact(fact) = item.as_ref() else {
            panic!("expected fact")
        };

        assert_eq!((fact.name, fact.arity), ("person", 2));
    }

    #[test]
    fn discovers_macros_only_with_swi_option() {
        let source = "#define(value, out).\n#define(next(X), Out) :- succ(X, Out).";
        let regular = explore_document(source);
        let swi = explore_document_with_options(source, ExploreOptions { swi: true });

        assert!(regular.entries.iter().all(|entry| !matches!(
            entry,
            Entry::Item(item)
                if matches!(item.as_ref(), Item::Macro(_) | Item::Predicate(Predicate::Macro(_)))
        )));
        assert!(swi.entries.iter().any(
            |entry| matches!(entry, Entry::Item(item) if matches!(item.as_ref(), Item::Macro(_)))
        ));
        assert!(swi.entries.iter().any(|entry| matches!(
            entry,
            Entry::Item(item)
                if matches!(item.as_ref(), Item::Predicate(Predicate::Macro(_)))
        )));
    }
}
use crate::app_state::AppState;
use crate::render::RenderBuffer;
use std::sync::Arc;
