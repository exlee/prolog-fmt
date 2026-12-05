use super::*;

pub(super) fn find_comments<'source>(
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

pub(super) fn find_line_comments(source: &str) -> Vec<Comment<'_>> {
    scan_comments(source, 0, 1)
        .into_iter()
        .filter(|comment| matches!(comment, Comment::Line(_)))
        .collect()
}

pub(super) fn find_inline_comments<'source>(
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

pub(super) fn scan_comments(source: &str, offset: usize, first_line: usize) -> Vec<Comment<'_>> {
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

pub(super) fn discover_composite_comments<'source>(
    comments: &[Comment<'source>],
) -> Vec<Comment<'source>> {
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
