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
mod find_comments;
mod split_clauses;
use find_comments::*;
use split_clauses::*;
