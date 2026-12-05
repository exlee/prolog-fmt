#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub start_line: usize,
    pub end_line: usize,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BroadItem {
    Hashbang,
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
        if matches!(items[index].as_ref(), Item::Predicate(_)) {
            index += 1;
            continue;
        }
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

    let mut index = 0;
    while index < items.len() {
        if !matches!(items[index].as_ref(), Item::Predicate(_)) {
            index += 1;
            continue;
        }
        let Some(signature) = item_signature(&items[index]) else {
            index += 1;
            continue;
        };
        let mut members = vec![Arc::clone(&items[index])];
        let mut cursor = index + 1;
        let mut whitespace_lines = 0;
        while cursor < items.len() {
            if matches!(items[cursor].as_ref(), Item::Whitespace(_)) {
                whitespace_lines +=
                    items[cursor].span().end_line - items[cursor].span().start_line + 1;
                cursor += 1;
                continue;
            }
            let previous = members.last().expect("predicate group member");
            if matches!(items[cursor].as_ref(), Item::Predicate(_))
                && item_signature(&items[cursor]) == Some(signature)
                && items[cursor].span().start_line
                    <= previous.span().end_line + whitespace_lines + 1
            {
                members.push(Arc::clone(&items[cursor]));
                whitespace_lines = 0;
                cursor += 1;
                continue;
            }
            break;
        }
        if members.len() >= 2 {
            continuous.push(Arc::new(ContinuousGroup { items: members }));
        }
        index = cursor;
    }

    continuous.sort_by_key(|group| group.items[0].span().start);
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
        BroadItem::Hashbang => Item::Hashbang(Hashbang {
            source: raw.source,
            span: raw.span,
        }),
        // Unterminated or malformed text has no signature; it is kept as is.
        BroadItem::Fact => match fact_signature(raw.source) {
            Some(signature) => Item::Fact(Fact {
                source: raw.source,
                span: raw.span,
                name: signature.name,
                arity: signature.arity,
            }),
            None => Item::Macro(MacroItem {
                source: raw.source,
                span: raw.span,
            }),
        },
        BroadItem::Predicate => Item::Predicate(explore_predicate(raw, state)),
        BroadItem::MacroPredicate => Item::Predicate(Predicate::Macro(MacroPredicate {
            source: raw.source,
            span: raw.span,
        })),
        BroadItem::Query => Item::Query(Query {
            source: raw.source,
            span: raw.span,
        }),
        BroadItem::Initialization => Item::Initialization(explore_initialization(raw)),
        BroadItem::Macro => Item::Macro(MacroItem {
            source: raw.source,
            span: raw.span,
        }),
    }
}

fn explore_initialization(raw: RawItem<'_>) -> Initialization<'_> {
    let directive = raw
        .source
        .trim()
        .strip_prefix(":-")
        .and_then(|source| source.strip_suffix('.'))
        .map(str::trim);
    let kind = directive
        .and_then(|directive| {
            let name_end = directive
                .bytes()
                .position(|byte| byte.is_ascii_whitespace() || byte == b'(')
                .unwrap_or(directive.len());
            let following = &directive[name_end..];
            if following.is_empty()
                || following.starts_with('(')
                || !following.starts_with(char::is_whitespace)
            {
                return None;
            }

            let name = &directive[..name_end];
            let body = following.trim();
            let separators = top_level_separators(body)?;
            let mut declarations = Vec::new();
            let mut start = 0;
            for (index, separator) in separators {
                if separator == b',' {
                    declarations.push(body[start..index].trim());
                    start = index + 1;
                }
            }
            declarations.push(body[start..].trim());
            (!name.is_empty() && declarations.iter().all(|item| !item.is_empty()))
                .then_some(InitializationKind::Declaration { name, declarations })
        })
        .unwrap_or(InitializationKind::Call);

    Initialization {
        source: raw.source,
        span: raw.span,
        kind,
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
        let operator_start = find_top_level_operator(raw.source, b"-->");
        let clauses = operator_start.and_then(|_| split_predicate_clauses(raw, b"-->", false));
        Predicate::DCG(DCGPredicate {
            source: raw.source,
            span: raw.span,
            head: operator_start.map_or(raw.source, |start| raw.source[..start].trim()),
            tainted: clauses.is_none(),
            clauses: clauses.unwrap_or_default(),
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
        let operator = [":-", "=>"]
            .into_iter()
            .filter_map(|operator| {
                find_top_level_operator(raw.source, operator.as_bytes())
                    .map(|start| (start, operator))
            })
            .min_by_key(|(start, _)| *start);
        let clauses = operator.and_then(|(_, operator)| split_regular_predicate(raw, operator));
        Predicate::Regular(RegularPredicate {
            source: raw.source,
            span: raw.span,
            head: operator.map_or(raw.source, |(start, _)| raw.source[..start].trim()),
            operator: operator.map_or(":-", |(_, operator)| operator),
            tainted: clauses.is_none(),
            clauses: clauses.unwrap_or_default(),
        })
    }
}

fn split_regular_predicate<'source>(
    raw: RawItem<'source>,
    operator: &str,
) -> Option<Vec<ClauseRef<'source>>> {
    split_predicate_clauses(raw, operator.as_bytes(), false)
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
    let bytes = segment.as_bytes();
    let mut leading = 0;
    loop {
        while bytes
            .get(leading)
            .is_some_and(|byte| byte.is_ascii_whitespace())
        {
            leading += 1;
        }
        if bytes.get(leading) == Some(&b'%') {
            while bytes.get(leading).is_some_and(|byte| *byte != b'\n') {
                leading += 1;
            }
            continue;
        }
        if bytes.get(leading) == Some(&b'/') && bytes.get(leading + 1) == Some(&b'*') {
            leading += 2;
            while leading < bytes.len()
                && !(bytes[leading] == b'*' && bytes.get(leading + 1) == Some(&b'/'))
            {
                leading += 1;
            }
            if leading == bytes.len() {
                return None;
            }
            leading += 2;
            continue;
        }
        break;
    }
    let length = segment[leading..].trim_end().len();
    let start = start + leading;
    let end = start + length;
    if start == end {
        return None;
    }
    let source = &body[start..end];
    let absolute_start = raw.span.start + body_start + start;
    let absolute_end = raw.span.start + body_start + end;
    Some(Arc::new(Clause {
        source,
        following,
        conditional: None,
        disjunction: None,
        parenthesized_semicolon: make_parenthesized_semicolon_clause(source),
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
        parenthesized_semicolon: None,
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
        .any(|(index, _)| {
            body[..*index].trim_end_matches([' ', '\t']).ends_with('\n')
                || body[*index + 1..]
                    .trim_start_matches([' ', '\t'])
                    .starts_with('\n')
        })
    {
        return None;
    }

    let first_semicolon_index = separators[first_semicolon].0;
    let first_content = body.len() - body.trim_start().len();
    let column_at = |index: usize| {
        raw.source[..body_start + index]
            .rsplit_once('\n')
            .map_or(body_start + index, |(_, line)| line.chars().count())
    };
    let inline_with_head = body[first_semicolon_index + 1..]
        .trim_start_matches([' ', '\t'])
        .starts_with('\n')
        || (body[..first_semicolon_index]
            .trim_end_matches([' ', '\t'])
            .ends_with('\n')
            && column_at(first_content) == column_at(first_semicolon_index));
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
        if inline_with_head && !tail.contains('\n') {
            rendered.push(' ');
            rendered.push_str(tail.trim());
        } else {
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
    }

    let source = body.trim();
    let source_start = body.find(source)?;
    Some(Arc::new(Clause {
        source,
        following: None,
        conditional: None,
        disjunction: Some(DisjunctionClause {
            rendered,
            inline_with_head,
        }),
        parenthesized_semicolon: None,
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

fn make_parenthesized_semicolon_clause(source: &str) -> Option<ParenthesizedSemicolonClause> {
    let source = source.trim();
    let inner = source.strip_prefix('(')?.strip_suffix(')')?;
    let semicolons: Vec<_> = top_level_separators(inner)?
        .into_iter()
        .filter_map(|(index, separator)| (separator == b';').then_some(index))
        .collect();
    if semicolons.is_empty() {
        return None;
    }

    let mut branches = Vec::new();
    let mut start = 0;
    for semicolon in semicolons {
        branches.push(inner[start..semicolon].trim());
        start = semicolon + 1;
    }
    branches.push(inner[start..].trim());
    if branches.iter().any(|branch| branch.is_empty()) {
        return None;
    }

    let mut rendered = String::new();
    for (branch_index, branch) in branches.into_iter().enumerate() {
        for (line_index, line) in branch.lines().enumerate() {
            if branch_index == 0 && line_index == 0 {
                rendered.push_str("(  ");
            } else if line_index == 0 {
                rendered.push_str("\n;  ");
            } else {
                rendered.push_str("\n   ");
            }
            rendered.push_str(line.trim());
        }
    }
    rendered.push_str("\n)");
    Some(ParenthesizedSemicolonClause { rendered })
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
            if start.is_none()
                && line <= 3
                && (index == 0 || bytes[index - 1] == b'\n')
                && bytes[index..].starts_with(b"#!")
            {
                let end = bytes[index..]
                    .iter()
                    .position(|byte| *byte == b'\n')
                    .map_or(bytes.len(), |offset| index + offset);
                items.push(RawItem {
                    source: &source[index..end],
                    span: Span {
                        start: index,
                        end,
                        start_line: line,
                        end_line: line,
                    },
                    broad: BroadItem::Hashbang,
                });
                index = end;
                continue;
            }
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
        .filter(|item| !matches!(item.as_ref(), Item::Whitespace(_)))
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
    } else if [b":-".as_slice(), b"=>", b"<=>", b"==>", b"-->"]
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
        Item::Hashbang(_) => None,
        Item::Fact(fact) => Some(GroupSignature::Callable(FactSignature {
            name: fact.name,
            arity: fact.arity,
        })),
        Item::Predicate(_) => {
            let source = item.source();
            let operator = [":-", "=>", "-->", "<=>", "==>"]
                .iter()
                .filter_map(|operator| find_top_level_operator(source, operator.as_bytes()))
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

#[cfg(test)]
mod tests;
use crate::app_state::AppState;
use std::sync::Arc;

mod clause;
mod comment;
mod document;
mod fact;
mod hashbang;
mod initialization;
mod macro_item;
mod model;
mod predicate;
mod query;
mod whitespace;

use clause::{
    Clause, ClauseOperator, ConditionalClause, DisjunctionClause, ParenthesizedSemicolonClause,
};
pub use comment::Comment;
use comment::{BlockComment, InlineComment, LineComment, VerticalComment};
pub use document::Document;
use fact::Fact;
use hashbang::Hashbang;
use initialization::{Initialization, InitializationKind};
use macro_item::MacroItem;
pub use model::Item;
pub use predicate::{CHRPredicate, Predicate};
use predicate::{
    DCGPredicate, MacroPredicate, OneSidedCHRRule, RegularPredicate, SimpagationCHRRule,
    SimplificationCHRRule,
};
use query::Query;
use whitespace::{VoidSpace, Whitespace};
