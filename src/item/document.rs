use super::comment::render_comment_block;
use super::*;
use crate::render::RenderBuffer;
use std::sync::Arc;

#[derive(Debug, PartialEq, Eq)]
pub struct Document<'source> {
    pub entries: Vec<Entry<'source>>,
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

impl Document<'_> {
    pub fn render(&self) -> String {
        let inline_comments: Vec<_> = self
            .entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Comment(comment) => match comment.as_ref() {
                    Comment::Inline(inline) => Some(inline),
                    _ => None,
                },
                _ => None,
            })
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
        let mut entries: Vec<_> = self.entries.iter().filter(|entry| match entry {
            Entry::Item(item) => {
                !matches!(item.as_ref(), Item::Whitespace(_))
                    || !void_space_belongs_to_compacted_clause(item, &self.entries)
            }
            Entry::Comment(comment) => matches!(comment.as_ref(), Comment::Block(_))
                || matches!(comment.as_ref(), Comment::Line(line) if !block_members.contains(&line.span.start)),
            Entry::Group(_) => false,
        }).collect();
        entries.sort_by_key(|entry| entry.start());

        let mut buffer = RenderBuffer::default();
        apply_document_spacing(&entries, &self.entries, &mut buffer);
        schedule_predicate_alignments(&self.entries, &mut buffer);
        for entry in &self.entries {
            if let Entry::Item(item) = entry {
                let span = inline_alignment_span(item);
                if matches!(item.as_ref(), Item::Predicate(_)) {
                    buffer.set_blank_line_cap(span.start_line, span.end_line, 1);
                }
                let comments: Vec<_> = inline_comments
                    .iter()
                    .filter(|comment| {
                        span.start_line <= comment.span.start_line
                            && comment.span.start_line <= span.end_line
                    })
                    .map(|comment| (comment.span.start_line, comment.render()))
                    .collect();
                if !comments.is_empty() {
                    let lines: Vec<_> = comments.iter().map(|(_, line)| line.clone()).collect();
                    buffer.schedule_body_comments(
                        span.start_line,
                        span.end_line,
                        comments
                            .into_iter()
                            .zip(render_comment_block(lines))
                            .map(|((line, _), rendered)| (line, rendered)),
                    );
                }
            }
        }
        for entry in entries {
            match entry {
                Entry::Item(item) => item.render(&mut buffer),
                Entry::Comment(comment) => {
                    if let Comment::Line(line) = comment.as_ref()
                        && line.source.starts_with(char::is_whitespace)
                        && self.entries.iter().any(|entry| match entry {
                            Entry::Item(item) => {
                                let span = item.span();
                                span.start_line <= line.span.start_line
                                    && line.span.start_line <= span.end_line
                            }
                            _ => false,
                        })
                    {
                        buffer.push_contextual_line_comment(line.span.start_line, &line.render());
                    } else {
                        comment.compose(&mut buffer);
                    }
                }
                Entry::Group(_) => {}
            }
            buffer.complete_through(entry.end_line());
        }
        buffer.finish()
    }
}

fn void_space_belongs_to_compacted_clause(item: &ItemRef<'_>, entries: &[Entry<'_>]) -> bool {
    let Item::Whitespace(Whitespace::VoidSpace(space)) = item.as_ref() else {
        return false;
    };
    entries.iter().any(|entry| match entry {
        Entry::Item(item) => match item.as_ref() {
            Item::Predicate(Predicate::Regular(predicate)) => {
                predicate.clauses.iter().any(|clause| {
                    clause.conditional.is_none()
                        && find_top_level_operator(clause.source, b":-").is_some()
                        && clause.span.start_line <= space.span.start_line
                        && space.span.end_line <= clause.span.end_line
                })
            }
            _ => false,
        },
        _ => false,
    })
}

fn inline_alignment_span(item: &ItemRef<'_>) -> Span {
    let clauses = match item.as_ref() {
        Item::Predicate(Predicate::Regular(predicate)) => Some(&predicate.clauses),
        Item::Predicate(Predicate::CHR(CHRPredicate::OneSided(predicate))) => {
            Some(&predicate.clauses)
        }
        Item::Predicate(Predicate::CHR(CHRPredicate::Simplification(predicate))) => {
            Some(&predicate.clauses)
        }
        Item::Predicate(Predicate::CHR(CHRPredicate::Simpagation(predicate))) => {
            Some(&predicate.clauses)
        }
        _ => None,
    };
    clauses
        .and_then(|clauses| Some((clauses.first()?, clauses.last()?)))
        .map_or_else(
            || item.span(),
            |(first, last)| Span {
                start: first.span.start,
                end: last.span.end,
                start_line: first.span.start_line,
                end_line: last.span.end_line,
            },
        )
}

fn schedule_predicate_alignments(entries: &[Entry<'_>], buffer: &mut RenderBuffer) {
    struct Candidate<'source> {
        name: &'source str,
        start_line: usize,
        end_line: usize,
        source_lines: Vec<usize>,
    }

    let candidates: Vec<_> = entries
        .iter()
        .filter_map(|entry| {
            let Entry::Group(Group::Continuous(group)) = entry else {
                return None;
            };
            if !group.items.iter().all(|item| {
                matches!(item.as_ref(), Item::Predicate(Predicate::Regular(predicate)) if predicate.renders_inline())
            }) {
                return None;
            }
            let GroupSignature::Callable(signature) = item_signature(&group.items[0])? else {
                return None;
            };
            Some(Candidate {
                name: signature.name,
                start_line: group.items.first()?.span().start_line,
                end_line: group.items.last()?.span().end_line,
                source_lines: group.items.iter().map(|item| item.span().start_line).collect(),
            })
        })
        .collect();

    let mut windows: Vec<Candidate<'_>> = Vec::new();
    for candidate in candidates {
        if let Some(window) = windows
            .iter_mut()
            .rev()
            .find(|window| window.name == candidate.name)
            && candidate.start_line <= window.end_line + 4
        {
            window.end_line = candidate.end_line;
            window.source_lines.extend(candidate.source_lines);
        } else {
            windows.push(candidate);
        }
    }
    for window in windows {
        buffer.schedule_predicate_alignment(window.source_lines);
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
        .filter(|entry| match entry {
            Entry::Item(item) => !matches!(item.as_ref(), Item::Whitespace(_)),
            Entry::Comment(comment) => {
                if matches!(comment.as_ref(), Comment::Inline(_) | Comment::Vertical(_)) {
                    return false;
                }
                !all_entries.iter().any(|entry| match entry {
                    Entry::Item(item) if !matches!(item.as_ref(), Item::Whitespace(_)) => {
                        let item = item.span();
                        let comment = comment.span();
                        item.start_line <= comment.start_line && comment.end_line <= item.end_line
                    }
                    _ => false,
                })
            }
            Entry::Group(_) => false,
        })
        .collect();
    for pair in layout_entries.windows(2) {
        let blank_lines = spacing_between(pair[0], pair[1], all_entries);
        if let Some(blank_lines) = blank_lines {
            buffer.set_spacing(pair[0].end_line(), pair[1].start_line(), blank_lines);
        }
    }
}

fn spacing_between(previous: &Entry<'_>, next: &Entry<'_>, entries: &[Entry<'_>]) -> Option<usize> {
    if matches!(
        (previous, next),
        (Entry::Comment(_), Entry::Item(_)) | (Entry::Item(_), Entry::Comment(_))
    ) {
        return Some(1);
    }
    match (previous, next) {
        (Entry::Item(previous), Entry::Item(next)) => {
            spacing_between_items(previous, next, entries)
        }
        (Entry::Item(item), Entry::Comment(_) | Entry::Group(_))
        | (Entry::Comment(_) | Entry::Group(_), Entry::Item(item))
            if item_group(item, entries).is_none() =>
        {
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
            Some(usize::from(
                matches!(previous.as_ref(), Item::Predicate(_))
                    && (item_renders_multiline(previous) || item_renders_multiline(next)),
            ))
        }
        (Some(_), Some(_)) => {
            if matches!(previous.as_ref(), Item::Initialization(_))
                && matches!(next.as_ref(), Item::Initialization(_))
            {
                return Some(1);
            }
            let previous = predicate_signature(previous);
            let next = predicate_signature(next);
            Some(
                if matches!((previous, next), (Some(left), Some(right)) if left.name == right.name && left.arity != right.arity)
                {
                    1
                } else {
                    2
                },
            )
        }
        (None, None) => Some(1),
        (None, Some(_)) | (Some(_), None) => Some(2),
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
