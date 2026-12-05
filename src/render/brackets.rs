pub(super) fn format_multiline_brackets(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut output = String::new();
    let mut index = 0;
    let mut quote = None;
    while index < bytes.len() {
        let byte = bytes[index];
        if !byte.is_ascii() {
            let length = source[index..]
                .chars()
                .next()
                .expect("non-ASCII byte begins a character")
                .len_utf8();
            output.push_str(&source[index..index + length]);
            index += length;
            continue;
        }
        if let Some(delimiter) = quote {
            output.push(byte as char);
            if byte == b'\\' {
                if index + 1 < bytes.len() {
                    let length = source[index + 1..]
                        .chars()
                        .next()
                        .expect("escape has a following character")
                        .len_utf8();
                    output.push_str(&source[index + 1..index + 1 + length]);
                    index += 1 + length;
                    continue;
                }
            } else if byte == delimiter {
                quote = None;
            }
            index += 1;
            continue;
        }
        match byte {
            b'\'' | b'"' | b'`' => {
                quote = Some(byte);
                output.push(byte as char);
                index += 1;
            }
            b'(' | b'[' | b'{' => {
                let Some(close) = matching_bracket(source, index) else {
                    output.push(byte as char);
                    index += 1;
                    continue;
                };
                let inner = &source[index + 1..close];
                let formatted_inner = format_multiline_brackets(inner);
                output.push(byte as char);
                if let Some(width) = multiline_bracket_width(inner) {
                    let items = split_bracket_items(&formatted_inner);
                    output.push('\n');
                    for (row, chunk) in items.chunks(width).enumerate() {
                        if row > 0 {
                            output.push('\n');
                        }
                        output.push_str(
                            &chunk
                                .iter()
                                .map(|item| item.trim())
                                .collect::<Vec<_>>()
                                .join(", "),
                        );
                        if (row + 1) * width < items.len() {
                            output.push(',');
                        }
                    }
                    output.push('\n');
                } else {
                    output.push_str(&formatted_inner);
                }
                output.push(matching_close(byte).expect("matched opening bracket") as char);
                index = close + 1;
            }
            _ => {
                output.push(byte as char);
                index += 1;
            }
        }
    }
    output
}

pub(super) fn compact_top_level_whitespace(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut output = String::with_capacity(source.len());
    let mut nesting = Vec::new();
    let mut quote = None;
    let mut pending_space = false;
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if !byte.is_ascii() {
            let character = source[index..]
                .chars()
                .next()
                .expect("non-ASCII byte begins a character");
            output.push(character);
            index += character.len_utf8();
            continue;
        }
        if let Some(delimiter) = quote {
            output.push(byte as char);
            if byte == b'\\' && index + 1 < bytes.len() {
                output.push(bytes[index + 1] as char);
                index += 2;
                continue;
            }
            if byte == delimiter {
                quote = None;
            }
            index += 1;
            continue;
        }
        if nesting.is_empty() && byte.is_ascii_whitespace() {
            pending_space = !output.is_empty();
            index += 1;
            continue;
        }
        if pending_space {
            output.push(' ');
            pending_space = false;
        }
        match byte {
            b'\'' | b'"' | b'`' => quote = Some(byte),
            b'(' | b'[' | b'{' => nesting.push(byte),
            b')' | b']' | b'}' => {
                nesting.pop();
            }
            _ => {}
        }
        output.push(byte as char);
        index += 1;
    }
    output
}

pub(super) fn multiline_bracket_width(inner: &str) -> Option<usize> {
    let newline = first_top_level_newline(inner)?;
    let prefix = &inner[..newline];
    if prefix.trim().is_empty() {
        let content = &inner[newline + 1..];
        let row_end = first_top_level_newline(content).unwrap_or(content.len());
        return Some(items_before_newline(&content[..row_end]));
    }
    Some(items_before_newline(prefix))
}

pub(super) fn items_before_newline(prefix: &str) -> usize {
    let commas = top_level_commas(prefix);
    let last_comma = commas.last().map_or(0, |index| index + 1);
    let final_item = usize::from(!prefix[last_comma..].trim().is_empty());
    (commas.len() + final_item).max(1)
}

pub(super) fn first_top_level_newline(source: &str) -> Option<usize> {
    scan_top_level(source, |index, byte| (byte == b'\n').then_some(index))
}

pub(super) fn top_level_commas(source: &str) -> Vec<usize> {
    let mut commas = Vec::new();
    scan_top_level(source, |index, byte| {
        if byte == b',' {
            commas.push(index);
        }
        None::<()>
    });
    commas
}

pub(super) fn split_bracket_items(source: &str) -> Vec<&str> {
    let commas = top_level_commas(source);
    let mut start = 0;
    let mut items = Vec::new();
    for comma in commas {
        items.push(&source[start..comma]);
        start = comma + 1;
    }
    items.push(&source[start..]);
    items
}

pub(super) fn scan_top_level<T>(
    source: &str,
    mut visit: impl FnMut(usize, u8) -> Option<T>,
) -> Option<T> {
    let bytes = source.as_bytes();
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
                    nesting.pop();
                }
                _ if nesting.is_empty() => {
                    if let Some(result) = visit(index, byte) {
                        return Some(result);
                    }
                }
                _ => {}
            }
        }
        index += 1;
    }
    None
}

pub(super) fn matching_bracket(source: &str, opening: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let opening_byte = *bytes.get(opening)?;
    matching_close(opening_byte)?;
    let mut nesting = vec![opening_byte];
    let mut quote = None;
    let mut index = opening + 1;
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
                b')' | b']' | b'}' if matching_close(*nesting.last()?) == Some(byte) => {
                    nesting.pop();
                    if nesting.is_empty() {
                        return Some(index);
                    }
                }
                _ => {}
            }
        }
        index += 1;
    }
    None
}

pub(super) fn matching_close(opening: u8) -> Option<u8> {
    match opening {
        b'(' => Some(b')'),
        b'[' => Some(b']'),
        b'{' => Some(b'}'),
        _ => None,
    }
}

pub(super) fn without_comments(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    let mut quote = None;
    let mut line_comment = false;
    let mut block_comment = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\n' {
            output.push(byte);
            line_comment = false;
            index += 1;
            continue;
        }
        if line_comment {
            index += 1;
            continue;
        }
        if block_comment {
            if byte == b'*' && bytes.get(index + 1) == Some(&b'/') {
                block_comment = false;
                index += 2;
            } else {
                index += 1;
            }
            continue;
        }
        if let Some(delimiter) = quote {
            output.push(byte);
            if byte == b'\\' {
                if let Some(next) = bytes.get(index + 1) {
                    output.push(*next);
                    index += 2;
                    continue;
                }
            } else if byte == delimiter {
                quote = None;
            }
            index += 1;
            continue;
        }
        match byte {
            b'%' => {
                line_comment = true;
                index += 1;
            }
            b'/' if bytes.get(index + 1) == Some(&b'*') => {
                block_comment = true;
                index += 2;
            }
            b'\'' | b'"' | b'`' => {
                quote = Some(byte);
                output.push(byte);
                index += 1;
            }
            _ => {
                output.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(output).expect("comment removal preserves UTF-8")
}

pub(super) fn scan_delimiters(
    source: &str,
    line_start: usize,
    line: &str,
    delimiters: &mut Vec<(u8, bool)>,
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
                b'(' | b'[' | b'{' => {
                    let opening = line_start + index;
                    let multiline = matching_bracket(source, opening).is_some_and(|closing| {
                        first_top_level_newline(&source[opening + 1..closing]).is_some()
                    });
                    delimiters.push((byte, multiline));
                }
                b')' | b']' | b'}' => {
                    delimiters.pop();
                }
                _ => {}
            }
        }
        index += 1;
    }
}
