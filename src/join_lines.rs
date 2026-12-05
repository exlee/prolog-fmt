//! Joins line breaks between two terms that have no separator between them, such as a
//! missing comma. The joined line keeps the malformed construct visible after formatting.

const WORD_OPERATORS: &[&str] = &[
    "is",
    "mod",
    "rem",
    "xor",
    "div",
    "rdiv",
    "as",
    "dynamic",
    "discontiguous",
    "multifile",
    "table",
    "initialization",
    "module_transparent",
    "meta_predicate",
    "public",
    "thread_local",
    "volatile",
];

/// Replaces each whitespace run that contains a newline with one space when the run sits
/// between the end of a term and the start of the next term, outside strings and comments.
pub fn join_unseparated_lines(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut output = String::with_capacity(source.len());
    let mut index = 0;
    let mut copied = 0;
    let mut previous_end: Option<usize> = None;

    if source.starts_with("#!") {
        index = source.find('\n').unwrap_or(source.len());
    }

    while index < bytes.len() {
        let byte = bytes[index];
        match byte {
            b'\'' | b'"' | b'`' => {
                index = skip_quoted(bytes, index);
                previous_end = Some(index);
            }
            b'0' if bytes.get(index + 1) == Some(&b'\'') => {
                index = skip_char_literal(bytes, index + 2);
                previous_end = Some(index);
            }
            b'%' => {
                index = bytes[index..]
                    .iter()
                    .position(|byte| *byte == b'\n')
                    .map_or(bytes.len(), |offset| index + offset);
                previous_end = None;
            }
            b'/' if bytes.get(index + 1) == Some(&b'*') => {
                index = source[index + 2..]
                    .find("*/")
                    .map_or(bytes.len(), |offset| index + 2 + offset + 2);
                previous_end = None;
            }
            _ if byte.is_ascii_whitespace() => {
                let end = bytes[index..]
                    .iter()
                    .position(|byte| !byte.is_ascii_whitespace())
                    .map_or(bytes.len(), |offset| index + offset);
                let has_newline = bytes[index..end].contains(&b'\n');
                let joins = has_newline
                    && previous_end == Some(index)
                    && end < bytes.len()
                    && is_term_start(bytes, end)
                    && !is_word_operator(source, word_before(bytes, index))
                    && !is_word_operator(source, word_after(bytes, end));
                if joins {
                    output.push_str(&source[copied..index]);
                    output.push(' ');
                    copied = end;
                }
                index = end;
                if !joins {
                    previous_end = previous_end.filter(|_| !has_newline);
                }
            }
            _ => {
                index += 1;
                previous_end = is_term_end(byte).then_some(index);
            }
        }
    }

    output.push_str(&source[copied..]);
    output
}

fn skip_quoted(bytes: &[u8], start: usize) -> usize {
    let quote = bytes[start];
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            byte if byte == quote && bytes.get(index + 1) == Some(&quote) => index += 2,
            byte if byte == quote => return index + 1,
            _ => index += 1,
        }
    }
    bytes.len()
}

fn skip_char_literal(bytes: &[u8], start: usize) -> usize {
    match bytes.get(start) {
        Some(b'\\') => (start + 2).min(bytes.len()),
        Some(b'\'') if bytes.get(start + 1) == Some(&b'\'') => start + 2,
        Some(_) => start + 1,
        None => bytes.len(),
    }
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

fn is_term_end(byte: u8) -> bool {
    is_word_byte(byte) || matches!(byte, b')' | b']' | b'}')
}

fn is_term_start(bytes: &[u8], index: usize) -> bool {
    let byte = bytes[index];
    if byte == b'/' && bytes.get(index + 1) == Some(&b'*') {
        return false;
    }
    is_word_byte(byte) || matches!(byte, b'(' | b'[' | b'{' | b'\'' | b'"' | b'`')
}

fn word_before(bytes: &[u8], end: usize) -> std::ops::Range<usize> {
    let start = bytes[..end]
        .iter()
        .rposition(|byte| !is_word_byte(*byte))
        .map_or(0, |index| index + 1);
    start..end
}

fn word_after(bytes: &[u8], start: usize) -> std::ops::Range<usize> {
    let end = bytes[start..]
        .iter()
        .position(|byte| !is_word_byte(*byte))
        .map_or(bytes.len(), |offset| start + offset);
    start..end
}

fn is_word_operator(source: &str, range: std::ops::Range<usize>) -> bool {
    WORD_OPERATORS.contains(&&source[range])
}

#[cfg(test)]
mod tests {
    use super::join_unseparated_lines;

    fn words(text: &str) -> Vec<&str> {
        text.split_whitespace().collect()
    }

    #[test]
    fn joins_goals_without_comma() {
        let joined = join_unseparated_lines("t :- a\n    b.");
        assert_eq!(joined.lines().count(), 1);
        assert_eq!(words(&joined), words("t :- a\n    b."));
    }

    #[test]
    fn keeps_newlines_after_separators_and_before_operators() {
        for source in [
            "t :- a,\n    b.",
            "t :-\n    a.",
            "t :- ( a\n    -> b\n    ; c\n    ).",
            "a.\nb.",
            "t :- X\n    is 1.",
            ":- dynamic\n    foo/1.",
            "t :- a % note\n    b.",
            "t :- a /* note */\n    b.",
            "#!/usr/bin/env swipl\nfoo.",
            "t :- X = 0'a,\n    b.",
        ] {
            assert_eq!(join_unseparated_lines(source), source, "source {source:?}");
        }
    }

    #[test]
    fn keeps_newlines_inside_quotes() {
        for source in ["t :- f(\"a\nb\").", "t :- f('a\nb').", "t :- f(`a\nb`)."] {
            assert_eq!(join_unseparated_lines(source), source, "source {source:?}");
        }
    }

    #[test]
    fn join_keeps_words_and_is_idempotent() {
        let samples = [
            "findall(abc\n  def\n  ghi).",
            "t :- f(\"x\ny\"\nz).",
            "t :- a\n\n\n  b\n  c.",
            "t :- f('it''s'\n  x).",
        ];
        for source in samples {
            let joined = join_unseparated_lines(source);
            assert_eq!(words(&joined), words(source), "source {source:?}");
            assert_eq!(join_unseparated_lines(&joined), joined, "source {source:?}");
        }
    }
}
