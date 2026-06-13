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
        let mut entries: Vec<_> = self.entries.iter().filter(|entry| match entry {
            Entry::Item(_) => true,
            Entry::Comment(comment) => matches!(comment.as_ref(), Comment::Block(_))
                || matches!(comment.as_ref(), Comment::Inline(inline) if !vertical_members.contains(&inline.span.start))
                || matches!(comment.as_ref(), Comment::Line(line) if !block_members.contains(&line.span.start)),
            Entry::Group(_) => false,
        }).collect();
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
    if matches!(previous, Entry::Comment(comment) if matches!(comment.as_ref(), Comment::Block(_)))
    {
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
            Some(
                if matches!(previous.as_ref(), Item::Predicate(_))
                    && previous_group
                        .items
                        .iter()
                        .filter(|item| item_renders_multiline(item))
                        .count()
                        >= 2
                {
                    1
                } else {
                    0
                },
            )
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
