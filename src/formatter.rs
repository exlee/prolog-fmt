use crate::item::{Document, Entry, Item, Predicate, RegularPredicate};

const INDENT: &str = "    ";

pub fn format_document(source: &str, document: &Document<'_>) -> String {
    let mut items: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Item(item) => Some(item.as_ref()),
            _ => None,
        })
        .collect();
    items.sort_by_key(|item| item.span().start);

    let mut output = String::with_capacity(source.len());
    let mut cursor = 0;
    for item in items {
        let span = item.span();
        push_gap_before_item(&mut output, &source[cursor..span.start], cursor > 0);
        match item {
            Item::Predicate(Predicate::Regular(predicate)) if !predicate.tainted => {
                format_regular_predicate(&mut output, predicate);
            }
            _ => output.push_str(item.source()),
        }
        cursor = span.end;
    }
    output.push_str(&source[cursor..]);
    output
}

fn push_gap_before_item(output: &mut String, gap: &str, after_item: bool) {
    if after_item && !gap.contains('\n') {
        output.push('\n');
        return;
    }
    let line_start = gap.rfind('\n').map_or(0, |index| index + 1);
    output.push_str(&gap[..line_start]);
    output.push_str(gap[line_start..].trim_start_matches([' ', '\t']));
}

fn format_regular_predicate(output: &mut String, predicate: &RegularPredicate<'_>) {
    let Some(first) = predicate.clauses.first() else {
        output.push_str(predicate.source);
        return;
    };
    let item_start = predicate.span.start;
    let head_end = first.span.start - item_start;
    output.push_str(predicate.source[..head_end].trim_end());
    output.push('\n');

    for (index, clause) in predicate.clauses.iter().enumerate() {
        push_indented_clause(output, clause.source);
        if let Some(next) = predicate.clauses.get(index + 1) {
            let gap_start = clause.span.end - item_start;
            let gap_end = next.span.start - item_start;
            output.push_str(clause_operator(&predicate.source[gap_start..gap_end]));
            output.push('\n');
        } else {
            output.push('.');
        }
    }
}

fn push_indented_clause(output: &mut String, source: &str) {
    let mut delimiters = Vec::new();
    let mut quote = None;
    let mut block_comment = false;
    for (index, line) in source.lines().enumerate() {
        if index > 0 {
            output.push('\n');
        }
        let line = line.trim();
        let leading_closers = if quote.is_some() || block_comment {
            0
        } else {
            line.bytes()
                .take_while(|byte| matches!(byte, b')' | b']' | b'}'))
                .count()
        };
        let depth = delimiters.len().saturating_sub(leading_closers);
        output.push_str(&INDENT.repeat(depth + 1));
        output.push_str(line);
        scan_delimiters(line, &mut delimiters, &mut quote, &mut block_comment);
    }
}

fn scan_delimiters(
    line: &str,
    delimiters: &mut Vec<u8>,
    quote: &mut Option<u8>,
    block_comment: &mut bool,
) {
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if *block_comment {
            if byte == b'*' && bytes.get(index + 1) == Some(&b'/') {
                *block_comment = false;
                index += 2;
                continue;
            }
        } else if let Some(delimiter) = *quote {
            if byte == b'\\' {
                index += usize::min(2, bytes.len() - index);
                continue;
            }
            if byte == delimiter {
                if bytes.get(index + 1) == Some(&delimiter) {
                    index += 2;
                    continue;
                }
                *quote = None;
            }
        } else {
            match byte {
                b'\'' | b'"' | b'`' => *quote = Some(byte),
                b'%' => break,
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    *block_comment = true;
                    index += 2;
                    continue;
                }
                b'(' | b'[' | b'{' => delimiters.push(byte),
                b')' | b']' | b'}' => {
                    delimiters.pop();
                }
                _ => {}
            }
        }
        index += 1;
    }
}

fn clause_operator(gap: &str) -> &'static str {
    if gap.contains("->") {
        " ->"
    } else if gap.contains(';') {
        ";"
    } else {
        ","
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::AppState;
    use crate::item::{ExploreOptions, explore_document_with_options};

    fn format(source: &str) -> String {
        let state = AppState::default();
        let document = explore_document_with_options(source, ExploreOptions::default(), &state);
        format_document(source, &document)
    }

    #[test]
    fn aligns_items_and_indents_regular_predicate_clauses() {
        assert_eq!(
            format("  fact.\n\tvalue(X) :- first(X), second(X); third(X)."),
            "fact.\nvalue(X) :-\n    first(X),\n    second(X);\n    third(X)."
        );
    }

    #[test]
    fn indents_every_line_of_multiline_clause() {
        assert_eq!(
            format("value(X) :- call(\n        X,\n          nested(Y)\n    )."),
            "value(X) :-\n    call(\n        X,\n        nested(Y)\n    )."
        );
    }

    #[test]
    fn recursively_indents_nested_multiline_delimiters() {
        assert_eq!(
            format(
                "value(X) :- outer(\n inner([\n one,\n two\n ]),\n config({\n key: value\n })\n )."
            ),
            "value(X) :-\n    outer(\n        inner([\n                one,\n                two\n        ]),\n        config({\n                key: value\n        })\n    )."
        );
    }

    #[test]
    fn ignores_delimiters_in_quotes_and_comments_when_indenting() {
        assert_eq!(
            format("value(X) :- outer(\n text('])'), % }\n next(X)\n )."),
            "value(X) :-\n    outer(\n        text('])'), % }\n        next(X)\n    )."
        );
    }

    #[test]
    fn ignores_delimiters_in_multiline_block_comments_when_indenting() {
        assert_eq!(
            format("value(X) :- outer(\n /* ([{\n )]} */\n next(X)\n )."),
            "value(X) :-\n    outer(\n        /* ([{\n        )]} */\n        next(X)\n    )."
        );
    }

    #[test]
    fn leaves_tainted_predicate_content_untouched() {
        assert_eq!(
            format("  broken(X) :- first(X), second((X)."),
            "broken(X) :- first(X), second((X)."
        );
    }

    #[test]
    fn puts_items_that_share_a_line_on_separate_lines() {
        assert_eq!(format("first. second."), "first.\nsecond.");
    }

    #[test]
    fn formatting_is_idempotent() {
        let once = format(" value(X) :- first(X), second(X).");
        assert_eq!(format(&once), once);
    }

    #[test]
    fn recursive_multiline_indentation_is_idempotent() {
        let once = format("value(X) :- outer(\n inner([\n value\n ])\n ).");
        assert_eq!(format(&once), once);
    }
}
