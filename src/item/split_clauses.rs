use super::*;

pub(super) fn explore_predicate<'source>(
    raw: RawItem<'source>,
    _state: &AppState,
) -> Predicate<'source> {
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

pub(super) fn split_regular_predicate<'source>(
    raw: RawItem<'source>,
    operator: &str,
) -> Option<Vec<ClauseRef<'source>>> {
    split_predicate_clauses(raw, operator.as_bytes(), false)
}

pub(super) fn split_chr_predicate<'source>(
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

pub(super) fn split_predicate_clauses<'source>(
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

pub(super) fn make_clause<'source>(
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

pub(super) fn make_conditional_clause<'source>(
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

pub(super) fn make_multiline_disjunction_clause<'source>(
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

pub(super) fn make_parenthesized_semicolon_clause(
    source: &str,
) -> Option<ParenthesizedSemicolonClause> {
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

pub(super) fn top_level_separators(source: &str) -> Option<Vec<(usize, u8)>> {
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

pub(super) fn find_top_level_operator(source: &str, operator: &[u8]) -> Option<usize> {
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
