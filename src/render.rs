const INDENT: &str = "    ";

#[derive(Debug, Default)]
pub struct RenderBuffer {
    lines: Vec<RenderedLine>,
    vertical_windows: Vec<VerticalWindow>,
    spacing: Vec<SpacingBoundary>,
    rendered_through: usize,
}

#[derive(Debug)]
struct RenderedLine {
    source_line: usize,
    text: String,
}

#[derive(Debug)]
struct VerticalWindow {
    end_line: usize,
    blocks: Vec<VerticalBlock>,
}

#[derive(Debug)]
struct VerticalBlock {
    start_line: usize,
    end_line: usize,
    comments: Vec<VerticalMember>,
}

#[derive(Debug)]
struct VerticalMember {
    source_line: usize,
    text: String,
}

#[derive(Debug)]
struct SpacingBoundary {
    after_line: usize,
    before_line: usize,
    blank_lines: usize,
}

impl RenderBuffer {
    pub fn schedule_vertical<T>(&mut self, comments: impl IntoIterator<Item = (usize, T)>)
    where
        T: Into<String>,
    {
        let comments: Vec<_> = comments
            .into_iter()
            .map(|(source_line, text)| VerticalMember {
                source_line,
                text: text.into(),
            })
            .collect();
        let Some(first) = comments.first() else {
            return;
        };
        let block = VerticalBlock {
            start_line: first.source_line,
            end_line: comments
                .last()
                .expect("vertical comment member")
                .source_line,
            comments,
        };
        if let Some(window) = self.vertical_windows.last_mut()
            && block.start_line <= window.end_line + 3
        {
            window.end_line = block.end_line;
            window.blocks.push(block);
        } else {
            self.vertical_windows.push(VerticalWindow {
                end_line: block.end_line,
                blocks: vec![block],
            });
        }
    }

    pub fn push_void(&mut self, source_line: usize) {
        self.insert_line(source_line, String::new());
    }

    pub fn push_discovered_source(&mut self, source_line: usize, source: &str) {
        let source = without_comments(source);
        self.push_block(source_line, source.trim());
    }

    pub fn push_block(&mut self, source_line: usize, text: impl AsRef<str>) {
        for (offset, line) in text.as_ref().lines().enumerate() {
            self.insert_line(source_line + offset, line.to_owned());
        }
    }

    pub fn push_clause(&mut self, source_line: usize, source: &str) {
        let source = without_comments(source);
        let mut delimiters = Vec::new();
        let mut quote = None;
        let mut block_comment = false;
        for (offset, line) in source.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let leading_closers = if quote.is_some() || block_comment {
                0
            } else {
                line.bytes()
                    .take_while(|byte| matches!(byte, b')' | b']' | b'}'))
                    .count()
            };
            let depth = delimiters.len().saturating_sub(leading_closers);
            self.insert_line(
                source_line + offset,
                format!("{}{}", INDENT.repeat(depth + 1), line),
            );
            scan_delimiters(line, &mut delimiters, &mut quote, &mut block_comment);
        }
    }

    pub fn append_to_last_line(&mut self, text: &str) {
        if let Some(line) = self.lines.last_mut() {
            line.text.push_str(text);
        }
    }

    pub fn attach_inline(&mut self, source_line: usize, text: &str) {
        if let Some(line) = self
            .lines
            .iter_mut()
            .rev()
            .find(|line| line.source_line == source_line)
        {
            if !line.text.ends_with(char::is_whitespace) {
                line.text.push(' ');
            }
            line.text.push_str(text);
        } else {
            self.push_block(source_line, text);
        }
    }

    pub fn complete_through(&mut self, source_line: usize) {
        self.rendered_through = self.rendered_through.max(source_line);
        self.flush_vertical_windows(false);
    }

    pub fn set_spacing(&mut self, after_line: usize, before_line: usize, blank_lines: usize) {
        self.spacing.push(SpacingBoundary {
            after_line,
            before_line,
            blank_lines: blank_lines.min(2),
        });
    }

    pub fn finish(mut self) -> String {
        self.flush_vertical_windows(true);
        self.apply_spacing();
        self.lines
            .into_iter()
            .map(|line| line.text)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn insert_line(&mut self, source_line: usize, text: String) {
        let index = self
            .lines
            .partition_point(|line| line.source_line <= source_line);
        self.lines.insert(index, RenderedLine { source_line, text });
    }

    fn flush_vertical_windows(&mut self, eof: bool) {
        while self
            .vertical_windows
            .first()
            .is_some_and(|window| eof || window.end_line <= self.rendered_through)
        {
            let window = self.vertical_windows.remove(0);
            self.apply_vertical_window(window);
        }
    }

    fn apply_vertical_window(&mut self, window: VerticalWindow) {
        let width = self
            .lines
            .iter()
            .filter(|line| {
                window.blocks.iter().any(|block| {
                    block.start_line <= line.source_line && line.source_line <= block.end_line
                })
            })
            .map(|line| line.text.chars().count())
            .max()
            .unwrap_or_default();
        let comment_column = width + 2;

        for member in window.blocks.into_iter().flat_map(|block| block.comments) {
            if let Some(line) = self
                .lines
                .iter_mut()
                .rev()
                .find(|line| line.source_line == member.source_line)
            {
                let padding = comment_column.saturating_sub(line.text.chars().count());
                line.text.push_str(&" ".repeat(padding));
                line.text.push_str(&member.text);
            } else {
                let index = self
                    .lines
                    .partition_point(|line| line.source_line <= member.source_line);
                self.lines.insert(
                    index,
                    RenderedLine {
                        source_line: member.source_line,
                        text: format!("{}{}", " ".repeat(comment_column), member.text),
                    },
                );
            }
        }
    }

    fn apply_spacing(&mut self) {
        for boundary in &self.spacing {
            self.lines.retain(|line| {
                !(line.text.is_empty()
                    && boundary.after_line < line.source_line
                    && line.source_line < boundary.before_line)
            });
            let index = self
                .lines
                .partition_point(|line| line.source_line < boundary.before_line);
            for _ in 0..boundary.blank_lines {
                self.lines.insert(
                    index,
                    RenderedLine {
                        source_line: boundary.before_line,
                        text: String::new(),
                    },
                );
            }
        }

        let mut blank_run = 0;
        self.lines.retain(|line| {
            if line.text.is_empty() {
                blank_run += 1;
                blank_run <= 2
            } else {
                blank_run = 0;
                true
            }
        });
    }
}

fn without_comments(source: &str) -> String {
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

#[cfg(test)]
mod tests {
    use crate::app_state::AppState;
    use crate::item::explore_document;

    fn render(source: &str) -> String {
        explore_document(source, &AppState::default()).render()
    }

    #[test]
    fn document_renders_discovered_entities_without_source_gaps() {
        assert_eq!(
            render("\n\n  first.\n\n\n second.\n"),
            "\n\nfirst.\n\nsecond."
        );
    }

    #[test]
    fn comments_render_once_from_discovered_comment_entities() {
        assert_eq!(
            render("value(X) :- first(X), % inline\n  % line\n second(X)."),
            "value(X) :-\n    first(X), % inline\n  % line\n    second(X)."
        );
    }

    #[test]
    fn vertical_inline_comments_integrate_through_the_buffer() {
        assert_eq!(
            render("first. % one\nsecond. % two"),
            "first.   % one\n\nsecond.  % two"
        );
    }

    #[test]
    fn vertical_comment_waits_for_covered_lines_or_eof() {
        let mut buffer = super::RenderBuffer::default();
        buffer.schedule_vertical([
            (13, "% one"),
            (14, "% two"),
            (15, "% three"),
            (16, "% four"),
        ]);
        buffer.push_block(13, "first\nsecond\nthird");

        assert!(buffer.lines.iter().all(|line| !line.text.contains('%')));

        assert_eq!(
            buffer.finish(),
            "first   % one\nsecond  % two\nthird   % three\n        % four"
        );
    }

    #[test]
    fn nearby_vertical_blocks_share_one_alignment_window() {
        assert_eq!(
            render(
                "a. % one\nlong. % two\nx.\ny.\nbb. % three\nlengthiest. % four\nz.\nw.\nq. % five\nwide. % six"
            ),
            "a.           % one\n\nlong.        % two\n\nx.\n\ny.\n\nbb.          % three\n\nlengthiest.  % four\n\nz.\n\nw.\n\nq.           % five\n\nwide.        % six"
        );
    }

    #[test]
    fn vertical_blocks_four_lines_apart_use_separate_alignment_windows() {
        assert_eq!(
            render("a. % one\nbb. % two\nx.\ny.\nz.\nlongest. % three\nq. % four"),
            "a.   % one\n\nbb.  % two\n\nx.\n\ny.\n\nz.\n\nlongest.  % three\n\nq.        % four"
        );
    }

    #[test]
    fn free_standing_items_space_by_rendered_height() {
        assert_eq!(render("one.\ntwo."), "one.\n\ntwo.");
        assert_eq!(
            render("one(X) :- body(X).\ntwo(X) :- body(X)."),
            "one(X) :-\n    body(X).\n\n\ntwo(X) :-\n    body(X)."
        );
    }

    #[test]
    fn predicate_groups_space_by_signature_and_multiline_members() {
        assert_eq!(
            render(
                "same(X) :- first(X).\nsame(X) :- second(X).\nsame(X,Y) :- first(X,Y).\nsame(X,Y) :- second(X,Y).\nother(X) :- first(X).\nother(X) :- second(X)."
            ),
            "same(X) :-\n    first(X).\n\nsame(X) :-\n    second(X).\n\nsame(X,Y) :-\n    first(X,Y).\n\nsame(X,Y) :-\n    second(X,Y).\n\n\nother(X) :-\n    first(X).\n\nother(X) :-\n    second(X)."
        );
    }

    #[test]
    fn block_comments_have_one_blank_line_after_them() {
        assert_eq!(
            render("%heading\n%details\nfact."),
            "% heading\n% details\n\nfact."
        );
    }

    #[test]
    fn blank_line_runs_are_capped_at_two() {
        assert_eq!(render("% first\n\n\n\n% second"), "% first\n\n\n% second");
    }

    #[test]
    fn vertical_comment_waits_until_entity_suffixes_are_rendered() {
        let mut buffer = super::RenderBuffer::default();
        buffer.schedule_vertical([(1, "% one"), (2, "% two")]);
        buffer.push_block(1, "first");
        buffer.append_to_last_line(",");
        buffer.push_block(2, "second");
        buffer.append_to_last_line(".");
        buffer.complete_through(2);

        assert_eq!(buffer.finish(), "first,   % one\nsecond.  % two");
    }

    #[test]
    fn rendering_is_idempotent_after_rediscovery() {
        let once = render("\n value(X) :- first(X), % inline\n second(X).\n");
        assert_eq!(render(&once), once);
    }

    #[test]
    fn whitespace_only_lines_render_as_void_space() {
        assert_eq!(render("first.\n   \nsecond."), "first.\n\nsecond.");
    }
}
