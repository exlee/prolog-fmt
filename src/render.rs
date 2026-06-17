const INDENT: &str = "    ";

#[derive(Debug, Default)]
pub struct RenderBuffer {
    lines: Vec<RenderedLine>,
    vertical_windows: Vec<VerticalWindow>,
    predicate_alignments: Vec<Vec<usize>>,
    spacing: Vec<SpacingBoundary>,
    blank_line_caps: Vec<BlankLineCap>,
    rendered_through: usize,
}

#[derive(Debug)]
struct RenderedLine {
    source_line: usize,
    text: String,
    align_assignments: bool,
    preserve_spacing: bool,
}

#[derive(Debug)]
struct VerticalWindow {
    end_line: usize,
    eof_only: bool,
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

#[derive(Debug)]
struct BlankLineCap {
    start_line: usize,
    end_line: usize,
    maximum: usize,
}

impl RenderBuffer {
    pub fn schedule_vertical<T>(&mut self, comments: impl IntoIterator<Item = (usize, T)>)
    where
        T: Into<String>,
    {
        let comments: Vec<_> = comments.into_iter().collect();
        let Some(first) = comments.first() else {
            return;
        };
        let start_line = first.0;
        let end_line = comments.last().expect("vertical comment member").0;
        self.schedule_vertical_for_range(start_line, end_line, comments);
    }

    pub fn schedule_vertical_for_range<T>(
        &mut self,
        start_line: usize,
        end_line: usize,
        comments: impl IntoIterator<Item = (usize, T)>,
    ) where
        T: Into<String>,
    {
        let comments: Vec<_> = comments
            .into_iter()
            .map(|(source_line, text)| VerticalMember {
                source_line,
                text: text.into(),
            })
            .collect();
        if comments.is_empty() {
            return;
        }
        let block = VerticalBlock {
            start_line,
            end_line,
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
                eof_only: false,
                blocks: vec![block],
            });
        }
    }

    pub fn schedule_body_comments<T>(
        &mut self,
        start_line: usize,
        end_line: usize,
        comments: impl IntoIterator<Item = (usize, T)>,
    ) where
        T: Into<String>,
    {
        self.schedule_vertical_for_range(start_line, end_line, comments);
        if let Some(window) = self.vertical_windows.last_mut() {
            window.eof_only = true;
        }
    }

    pub fn push_void(&mut self, source_line: usize) {
        if self
            .lines
            .iter()
            .any(|line| line.source_line == source_line && line.preserve_spacing)
        {
            return;
        }
        self.insert_non_code_line(source_line, String::new());
    }

    pub fn push_discovered_source(&mut self, source_line: usize, source: &str) {
        let without_comments = without_comments(source);
        self.push_indented_code(
            source_line,
            without_comments.trim(),
            0,
            false,
            source.trim(),
        );
    }

    pub fn push_code_block(&mut self, source_line: usize, source: &str) {
        self.push_indented_code(source_line, source, 0, false, source);
    }

    pub fn push_aligned_code_block(&mut self, source_line: usize, source: &str) {
        self.push_indented_code(source_line, source, 0, true, source);
    }

    pub fn push_block(&mut self, source_line: usize, text: impl AsRef<str>) {
        for (offset, line) in text.as_ref().lines().enumerate() {
            self.insert_non_code_line(source_line + offset, line.to_owned());
        }
    }

    pub fn push_clause(&mut self, source_line: usize, source: &str) {
        let without_comments = without_comments(source);
        self.push_indented_code(source_line, &without_comments, 1, false, source);
    }

    pub fn push_compact_clause(&mut self, source_line: usize, source: &str) {
        let source = without_comments(source);
        self.push_indented_code(
            source_line,
            &compact_top_level_whitespace(&source),
            1,
            false,
            &source,
        );
    }

    pub fn push_aligned_clause(&mut self, source_line: usize, source: &str) {
        let without_comments = without_comments(source);
        self.push_indented_code(source_line, &without_comments, 1, true, source);
    }

    pub fn push_structured_clause(&mut self, source_line: usize, source: &str) {
        for (offset, line) in source.lines().enumerate() {
            self.insert_rendered_line(source_line + offset, format!("{INDENT}{line}"), false);
        }
    }

    fn push_indented_code(
        &mut self,
        source_line: usize,
        source: &str,
        base_depth: usize,
        preserve_alignment: bool,
        original_source: &str,
    ) {
        let formatted = format_multiline_brackets(source);
        let expanded_brackets = formatted != source;
        let map_comment_lines = original_source.contains('%') || original_source.contains("/*");
        let source_lines = original_source
            .lines()
            .enumerate()
            .map(|(offset, line)| (source_line + offset, without_comments(line)))
            .collect::<Vec<_>>();
        let mut source_line_cursor = 0;
        let mut delimiters = Vec::new();
        let mut quote = None;
        let mut block_comment = false;
        let mut formatted_offset = 0;
        for (offset, raw_line) in formatted.lines().enumerate() {
            if quote.is_some() {
                let source_line = if expanded_brackets && !map_comment_lines {
                    source_line
                } else {
                    source_line + offset
                };
                let index = self
                    .lines
                    .partition_point(|line| line.source_line <= source_line);
                self.lines.insert(
                    index,
                    RenderedLine {
                        source_line,
                        text: raw_line.to_owned(),
                        align_assignments: false,
                        preserve_spacing: true,
                    },
                );
                scan_delimiters(
                    &formatted,
                    formatted_offset,
                    raw_line,
                    &mut delimiters,
                    &mut quote,
                    &mut block_comment,
                );
                formatted_offset += raw_line.len() + 1;
                continue;
            }
            let mut following_delimiters = delimiters.clone();
            let mut following_quote = quote;
            let mut following_block_comment = block_comment;
            let leading_whitespace = raw_line.len() - raw_line.trim_start().len();
            scan_delimiters(
                &formatted,
                formatted_offset + leading_whitespace,
                raw_line.trim_start(),
                &mut following_delimiters,
                &mut following_quote,
                &mut following_block_comment,
            );
            if following_quote.is_some() {
                let source_line = if expanded_brackets && !map_comment_lines {
                    source_line
                } else {
                    source_line + offset
                };
                let index = self
                    .lines
                    .partition_point(|line| line.source_line <= source_line);
                self.lines.insert(
                    index,
                    RenderedLine {
                        source_line,
                        text: format!("{}{}", INDENT.repeat(base_depth), raw_line.trim_start()),
                        align_assignments: false,
                        preserve_spacing: true,
                    },
                );
                delimiters = following_delimiters;
                quote = following_quote;
                block_comment = following_block_comment;
                formatted_offset += raw_line.len() + 1;
                continue;
            }
            let alignment = if preserve_alignment {
                raw_line.len() - raw_line.trim_start().len()
            } else {
                0
            };
            let line = raw_line.trim();
            if line.is_empty() {
                formatted_offset += raw_line.len() + 1;
                continue;
            }
            let leading_closers = if quote.is_some() || block_comment {
                0
            } else {
                line.bytes()
                    .take_while(|byte| matches!(byte, b')' | b']' | b'}'))
                    .count()
            };
            let depth = delimiters
                .iter()
                .filter(|(_, multiline)| *multiline)
                .count()
                .saturating_sub(
                    delimiters
                        .iter()
                        .rev()
                        .take(leading_closers)
                        .filter(|(_, multiline)| *multiline)
                        .count(),
                );
            self.insert_line(
                if map_comment_lines {
                    mapped_source_line(
                        source_line + offset,
                        raw_line,
                        &source_lines,
                        &mut source_line_cursor,
                    )
                } else if expanded_brackets {
                    source_line
                } else {
                    source_line + offset
                },
                format!(
                    "{}{}{}",
                    INDENT.repeat(depth + base_depth),
                    " ".repeat(alignment),
                    line
                ),
            );
            scan_delimiters(
                &formatted,
                formatted_offset + leading_whitespace,
                line,
                &mut delimiters,
                &mut quote,
                &mut block_comment,
            );
            formatted_offset += raw_line.len() + 1;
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

    pub fn push_contextual_line_comment(&mut self, source_line: usize, text: &str) {
        let indentation = self
            .lines
            .iter()
            .filter(|line| line.source_line <= source_line && !line.text.trim().is_empty())
            .next_back()
            .map_or(0, |line| line.text.len() - line.text.trim_start().len());
        self.push_block(
            source_line,
            format!("{}{}", " ".repeat(indentation), text.trim()),
        );
    }

    pub fn schedule_predicate_alignment(&mut self, source_lines: Vec<usize>) {
        if source_lines.len() >= 2 {
            self.predicate_alignments.push(source_lines);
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

    pub fn set_blank_line_cap(&mut self, start_line: usize, end_line: usize, maximum: usize) {
        self.blank_line_caps.push(BlankLineCap {
            start_line,
            end_line,
            maximum,
        });
    }

    pub fn finish(mut self) -> String {
        self.align_predicate_separators();
        self.align_assignments();
        self.flush_vertical_windows(true);
        self.apply_spacing();
        self.lines
            .into_iter()
            .map(|line| line.text)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn insert_line(&mut self, source_line: usize, text: String) {
        self.insert_rendered_line(source_line, text, true);
    }

    fn insert_non_code_line(&mut self, source_line: usize, text: String) {
        self.insert_rendered_line(source_line, text, false);
    }

    fn insert_rendered_line(&mut self, source_line: usize, text: String, align_assignments: bool) {
        let index = self
            .lines
            .partition_point(|line| line.source_line <= source_line);
        self.lines.insert(
            index,
            RenderedLine {
                source_line,
                text,
                align_assignments,
                preserve_spacing: false,
            },
        );
    }

    fn flush_vertical_windows(&mut self, eof: bool) {
        while self.vertical_windows.first().is_some_and(|window| {
            eof || (!window.eof_only && window.end_line <= self.rendered_through)
        }) {
            let window = self.vertical_windows.remove(0);
            self.apply_vertical_window(window);
        }
    }

    fn apply_vertical_window(&mut self, mut window: VerticalWindow) {
        let comment_width = window
            .blocks
            .iter()
            .flat_map(|block| &block.comments)
            .map(|member| member.text.chars().count())
            .max()
            .unwrap_or_default();
        for member in window
            .blocks
            .iter_mut()
            .flat_map(|block| &mut block.comments)
        {
            let Some(content) = member.text.strip_prefix("% ") else {
                continue;
            };
            let mut characters = content.chars();
            let Some(drawing) = characters.next() else {
                continue;
            };
            if matches!(drawing, '%' | '/' | '|' | ':' | '.')
                || drawing.is_alphanumeric()
                || !characters.all(|other| other == drawing)
            {
                continue;
            }
            member.text = format!(
                "% {}",
                drawing.to_string().repeat(comment_width.saturating_sub(2))
            );
        }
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
        let comment_column = width + 1;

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
                        align_assignments: false,
                        preserve_spacing: false,
                    },
                );
            }
        }
    }

    fn apply_spacing(&mut self) {
        let mut blank_run = 0;
        self.lines.retain(|line| {
            if line.preserve_spacing {
                blank_run = 0;
                return true;
            }
            if line.text.is_empty() {
                blank_run += 1;
                let maximum = self
                    .blank_line_caps
                    .iter()
                    .filter(|cap| {
                        cap.start_line <= line.source_line && line.source_line <= cap.end_line
                    })
                    .map(|cap| cap.maximum)
                    .min()
                    .unwrap_or(2);
                blank_run <= maximum
            } else {
                blank_run = 0;
                true
            }
        });

        for boundary in &self.spacing {
            self.lines.retain(|line| {
                line.preserve_spacing
                    || !(line.text.is_empty()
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
                        align_assignments: false,
                        preserve_spacing: false,
                    },
                );
            }
        }

        blank_run = 0;
        self.lines.retain(|line| {
            if line.preserve_spacing {
                blank_run = 0;
                return true;
            }
            if line.text.is_empty() {
                blank_run += 1;
                blank_run <= 2
            } else {
                blank_run = 0;
                true
            }
        });
    }

    fn align_assignments(&mut self) {
        let mut windows: Vec<AssignmentWindow> = Vec::new();
        for (line_index, line) in self.lines.iter().enumerate() {
            if !line.align_assignments {
                continue;
            }
            let Some(assignment) = find_assignment(&line.text) else {
                continue;
            };
            if let Some(window) = windows.iter_mut().rev().find(|window| {
                window.operator == assignment.operator
                    && window.indentation == assignment.indentation
            }) && line.source_line <= window.end_line + 4
            {
                window.end_line = line.source_line;
                window.members.push(AssignmentMember {
                    line_index,
                    assignment,
                });
            } else {
                windows.push(AssignmentWindow {
                    operator: assignment.operator,
                    indentation: assignment.indentation,
                    end_line: line.source_line,
                    members: vec![AssignmentMember {
                        line_index,
                        assignment,
                    }],
                });
            }
        }

        for window in windows
            .into_iter()
            .filter(|window| window.members.len() >= 2)
        {
            let operator_column = window
                .members
                .iter()
                .map(|member| {
                    member.assignment.left.chars().count()
                        + usize::from(member.assignment.operator.is_attached())
                })
                .max()
                .expect("assignment window member");
            let numeric_width = window
                .members
                .iter()
                .filter(|member| member.assignment.numeric)
                .map(|member| member.assignment.value.chars().count())
                .max()
                .unwrap_or_default();
            for member in window.members {
                let assignment = member.assignment;
                let value_padding = if assignment.numeric {
                    numeric_width.saturating_sub(assignment.value.chars().count())
                } else {
                    0
                };
                self.lines[member.line_index].text = if assignment.operator.is_attached() {
                    let prefix_width =
                        assignment.left.chars().count() + assignment.operator.text().len();
                    format!(
                        "{}{}{}{}{}{}",
                        assignment.left,
                        assignment.operator.text(),
                        " ".repeat(operator_column + 1 - prefix_width),
                        " ".repeat(value_padding),
                        assignment.value,
                        assignment.suffix
                    )
                } else {
                    let operator_padding =
                        operator_column.saturating_sub(assignment.left.chars().count());
                    format!(
                        "{}{} {} {}{}{}",
                        assignment.left,
                        " ".repeat(operator_padding),
                        assignment.operator.text(),
                        " ".repeat(value_padding),
                        assignment.value,
                        assignment.suffix
                    )
                };
            }
        }
    }

    fn align_predicate_separators(&mut self) {
        for source_lines in &self.predicate_alignments {
            let members: Vec<_> = self
                .lines
                .iter()
                .enumerate()
                .filter_map(|(index, line)| {
                    source_lines
                        .contains(&line.source_line)
                        .then(|| line.text.find(":-").map(|separator| (index, separator)))
                        .flatten()
                })
                .collect();
            let Some(width) = members.iter().map(|(_, separator)| *separator).max() else {
                continue;
            };
            for (index, separator) in members {
                self.lines[index]
                    .text
                    .insert_str(separator, &" ".repeat(width - separator));
            }
        }
    }
}

fn mapped_source_line(
    fallback: usize,
    rendered_line: &str,
    source_lines: &[(usize, String)],
    cursor: &mut usize,
) -> usize {
    let rendered_line = rendered_line.trim();
    if rendered_line.is_empty() {
        return fallback;
    }
    let Some((index, (source_line, _))) =
        source_lines
            .iter()
            .enumerate()
            .skip(*cursor)
            .find(|(_, (_, source))| {
                let source = source.trim();
                !source.is_empty() && source.contains(rendered_line)
            })
    else {
        return fallback;
    };
    *cursor = index;
    *source_line
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AssignmentOperator {
    Is,
    Colon,
    Equals,
    HashEquals,
    Hyphen,
}

impl AssignmentOperator {
    fn text(self) -> &'static str {
        match self {
            Self::Is => "is",
            Self::Colon => ":",
            Self::Equals => "=",
            Self::HashEquals => "#=",
            Self::Hyphen => "-",
        }
    }

    fn is_attached(self) -> bool {
        matches!(self, Self::Colon | Self::Hyphen)
    }
}

#[derive(Debug)]
struct AssignmentWindow {
    operator: AssignmentOperator,
    indentation: usize,
    end_line: usize,
    members: Vec<AssignmentMember>,
}

#[derive(Debug)]
struct AssignmentMember {
    line_index: usize,
    assignment: Assignment,
}

#[derive(Debug)]
struct Assignment {
    operator: AssignmentOperator,
    indentation: usize,
    left: String,
    value: String,
    suffix: String,
    numeric: bool,
}

fn find_assignment(line: &str) -> Option<Assignment> {
    let operator = find_assignment_operator(line)?;
    let indentation = line
        .chars()
        .take_while(|character| character.is_whitespace())
        .count();
    let left = line[..operator.1].trim_end().to_owned();
    let remainder = line[operator.2..].trim_start();
    let trimmed_end = remainder.trim_end_matches(char::is_whitespace);
    let suffix_start = if trimmed_end.ends_with([',', '.', ';']) {
        trimmed_end.len() - 1
    } else {
        trimmed_end.len()
    };
    let value = remainder[..suffix_start].trim().to_owned();
    if left.trim().is_empty() || value.is_empty() {
        return None;
    }
    let suffix = remainder[suffix_start..].trim().to_owned();
    let numeric = value.parse::<f64>().is_ok();
    Some(Assignment {
        operator: operator.0,
        indentation,
        left,
        value,
        suffix,
        numeric,
    })
}

fn find_assignment_operator(line: &str) -> Option<(AssignmentOperator, usize, usize)> {
    let bytes = line.as_bytes();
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
            index += 1;
            continue;
        }
        match byte {
            b'\'' | b'"' | b'`' => quote = Some(byte),
            b'i' if line[index..].starts_with("is")
                && bytes
                    .get(index.wrapping_sub(1))
                    .is_none_or(|byte| byte.is_ascii_whitespace())
                && bytes
                    .get(index + 2)
                    .is_some_and(|byte| byte.is_ascii_whitespace()) =>
            {
                return Some((AssignmentOperator::Is, index, index + 2));
            }
            b':' if bytes.get(index + 1) != Some(&b'-') => {
                return Some((AssignmentOperator::Colon, index, index + 1));
            }
            b'#' => {
                let equals = bytes[index + 1..]
                    .iter()
                    .position(|byte| !byte.is_ascii_whitespace())
                    .map(|offset| index + 1 + offset);
                if let Some(equals) = equals
                    && bytes[equals] == b'='
                {
                    return Some((AssignmentOperator::HashEquals, index, equals + 1));
                }
            }
            b'=' if bytes
                .get(index.wrapping_sub(1))
                .is_none_or(|byte| !matches!(byte, b'<' | b'>' | b'=' | b'\\' | b':' | b'#'))
                && bytes
                    .get(index + 1)
                    .is_none_or(|byte| !matches!(byte, b'=' | b'<' | b'>' | b':')) =>
            {
                return Some((AssignmentOperator::Equals, index, index + 1));
            }
            b'-' if !matches!(bytes.get(index + 1), Some(b'-' | b'>'))
                && bytes.get(index.wrapping_sub(1)) != Some(&b':') =>
            {
                return Some((AssignmentOperator::Hyphen, index, index + 1));
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn format_multiline_brackets(source: &str) -> String {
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

fn compact_top_level_whitespace(source: &str) -> String {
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

fn multiline_bracket_width(inner: &str) -> Option<usize> {
    let newline = first_top_level_newline(inner)?;
    let prefix = &inner[..newline];
    if prefix.trim().is_empty() {
        let content = &inner[newline + 1..];
        let row_end = first_top_level_newline(content).unwrap_or(content.len());
        return Some(items_before_newline(&content[..row_end]));
    }
    Some(items_before_newline(prefix))
}

fn items_before_newline(prefix: &str) -> usize {
    let commas = top_level_commas(prefix);
    let last_comma = commas.last().map_or(0, |index| index + 1);
    let final_item = usize::from(!prefix[last_comma..].trim().is_empty());
    (commas.len() + final_item).max(1)
}

fn first_top_level_newline(source: &str) -> Option<usize> {
    scan_top_level(source, |index, byte| (byte == b'\n').then_some(index))
}

fn top_level_commas(source: &str) -> Vec<usize> {
    let mut commas = Vec::new();
    scan_top_level(source, |index, byte| {
        if byte == b',' {
            commas.push(index);
        }
        None::<()>
    });
    commas
}

fn split_bracket_items(source: &str) -> Vec<&str> {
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

fn scan_top_level<T>(source: &str, mut visit: impl FnMut(usize, u8) -> Option<T>) -> Option<T> {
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

fn matching_bracket(source: &str, opening: usize) -> Option<usize> {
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

fn matching_close(opening: u8) -> Option<u8> {
    match opening {
        b'(' => Some(b')'),
        b'[' => Some(b']'),
        b'{' => Some(b'}'),
        _ => None,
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
            "value(X) :-\n    first(X),  % inline\n    % line\n    second(X)."
        );
    }

    #[test]
    fn vertical_inline_comments_integrate_through_the_buffer() {
        assert_eq!(
            render("first. % one\nsecond. % two"),
            "first.  % one\n\nsecond. % two"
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
            "first  % one\nsecond % two\nthird  % three\n       % four"
        );
    }

    #[test]
    fn nearby_vertical_blocks_share_one_alignment_window() {
        assert_eq!(
            render(
                "a. % one\nlong. % two\nx.\ny.\nbb. % three\nlengthiest. % four\nz.\nw.\nq. % five\nwide. % six"
            ),
            "a.          % one\n\nlong.       % two\n\nx.\n\ny.\n\nbb.         % three\n\nlengthiest. % four\n\nz.\n\nw.\n\nq.          % five\n\nwide.       % six"
        );
    }

    #[test]
    fn vertical_blocks_four_lines_apart_use_separate_alignment_windows() {
        assert_eq!(
            render("a. % one\nbb. % two\nx.\ny.\nz.\nlongest. % three\nq. % four"),
            "a.  % one\n\nbb. % two\n\nx.\n\ny.\n\nz.\n\nlongest. % three\n\nq.       % four"
        );
    }

    #[test]
    fn free_standing_items_space_by_rendered_height() {
        assert_eq!(render("one.\ntwo."), "one.\n\ntwo.");
        assert_eq!(
            render("one(X) :- body(X).\ntwo(X) :- body(X)."),
            "one(X) :- body(X).\n\ntwo(X) :- body(X)."
        );
        assert_eq!(
            render("one(X) :- first(X), second(X).\ntwo(X) :- first(X), second(X)."),
            "one(X) :-\n    first(X),\n    second(X).\n\ntwo(X) :-\n    first(X),\n    second(X)."
        );
    }

    #[test]
    fn predicate_groups_space_by_signature_and_multiline_members() {
        assert_eq!(
            render(
                "same(X) :- first(X).\nsame(X) :- second(X).\nsame(X,Y) :- first(X,Y).\nsame(X,Y) :- second(X,Y).\nother(X) :- first(X).\nother(X) :- second(X)."
            ),
            "same(X)   :- first(X).\nsame(X)   :- second(X).\n\nsame(X,Y) :- first(X,Y).\nsame(X,Y) :- second(X,Y).\n\n\nother(X) :- first(X).\nother(X) :- second(X)."
        );
    }

    #[test]
    fn group_boundaries_have_two_blank_lines_around_free_standing_items() {
        assert_eq!(
            render(
                "before(X) :- first(X), second(X).\ngrouped(X) :- first(X).\ngrouped(X) :- second(X).\nafter(X) :- first(X), second(X)."
            ),
            "before(X) :-\n    first(X),\n    second(X).\n\n\ngrouped(X) :- first(X).\ngrouped(X) :- second(X).\n\n\nafter(X) :-\n    first(X),\n    second(X)."
        );
    }

    #[test]
    fn initialization_groups_have_one_blank_line_between_them() {
        assert_eq!(
            render(
                ":- use_module(a).\n:- use_module(b).\n\n:- initialization(main).\n:- setting(value)."
            ),
            ":- use_module(a).\n:- use_module(b).\n\n:- initialization(main).\n:- setting(value)."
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
    fn multiline_brackets_in_terms_use_first_newline_as_row_width() {
        assert_eq!(render("value([\na,b,c\n])."), "value([\n    a, b, c\n]).");
        assert_eq!(
            render("value([a,\nb,c])."),
            "value([\n    a,\n    b,\n    c\n])."
        );
        assert_eq!(
            render("value([a,b,\nc,d,e])."),
            "value([\n    a, b,\n    c, d,\n    e\n])."
        );
    }

    #[test]
    fn multiline_brackets_format_from_inner_to_outer() {
        assert_eq!(
            render("value([outer({a,\nb}), second,\nthird])."),
            "value([\n    outer({\n        a,\n        b\n    }), second,\n    third\n])."
        );
    }

    #[test]
    fn multiline_brackets_apply_to_predicate_heads_and_clauses() {
        assert_eq!(
            render("head(a,\nb) :- body([one,\ntwo])."),
            "head(\n    a,\n    b\n) :-\n    body([\n        one,\n        two\n    ])."
        );
    }

    #[test]
    fn deeply_indented_multiline_conditionals_do_not_skew_bracket_offsets() {
        let source = "request_response(Stream) :-
        (   get_line_to_chars(Stream, Chars, []),
            phrase((\"GET /\",seq(Path),\" \",...), Chars) ->
            (   dif(Path, \"\"),
                path_file(Path, File) ->
                phrase(http_header(File), Response, File)
            ;   see_other_chars(Path, Response)
            )
        ;   true
        ).";

        assert!(render(source).contains("request_response(Stream) :-"));
    }

    #[test]
    fn multiline_descendant_does_not_make_outer_bracket_multiline() {
        assert_eq!(
            render("head(a,\nb) :- body(\n[one,\ntwo])."),
            "head(\n    a,\n    b\n) :-\n    body(\n        [\n            one,\n            two\n        ]\n    )."
        );
    }

    #[test]
    fn multiline_brackets_preserve_utf8_term_content() {
        assert_eq!(
            render("value([zażółć,\ngęślą])."),
            "value([\n    zażółć,\n    gęślą\n])."
        );
    }

    #[test]
    fn multiline_bracket_formatting_is_idempotent() {
        let once = render("value([a,b,\nc,d,e]).");

        assert_eq!(render(&once), once);
    }

    #[test]
    fn aligns_assignment_operators_and_numeric_values() {
        let once = render(
            "values :- A= 123,\nB = 2,\nC = 3,\n\n% Hi there!\n\nD = 4,\nEvening = 5,\nFour = 6.",
        );
        assert_eq!(
            once,
            "values :-\n    A       = 123,\n    B       =   2,\n    C       =   3,\n\n% Hi there!\n\n    D       =   4,\n    Evening =   5,\n    Four    =   6."
        );
        assert_eq!(render(&once), once);
    }

    #[test]
    fn aligns_hash_equals_as_one_operator() {
        assert_eq!(
            render("houses :- England #= Red,\nSpain #= Dog,\nUkraine #= Tea."),
            "houses :-\n    England #= Red,\n    Spain   #= Dog,\n    Ukraine #= Tea."
        );
    }

    #[test]
    fn assignment_alignment_does_not_modify_comment_prose() {
        assert_eq!(
            render(
                "%! predicate(+Input) is det.\n%\n% This is documentation.\n% The stream is closed."
            ),
            "%! predicate(+Input) is det.\n%\n% This is documentation.\n% The stream is closed."
        );
        assert_eq!(
            render("/* This is documentation.\n   The stream is closed. */"),
            "/* This is documentation.\n   The stream is closed. */"
        );
    }

    #[test]
    fn aligns_dictionary_values() {
        assert_eq!(
            render("value :- ST = #{\nstep: 0,\nhistory: [],\ncurrent: none,\nlogged: false\n}."),
            "value :-\n    ST = #{\n        step:    0,\n        history: [],\n        current: none,\n        logged:  false\n    }."
        );
    }

    #[test]
    fn assignment_alignment_is_separate_by_operator_type() {
        assert_eq!(
            render("value :- One is 1,\nSeven is 9,\nshort-item,\nlonger-value."),
            "value :-\n    One   is 1,\n    Seven is 9,\n    short-  item,\n    longer- value."
        );
    }

    #[test]
    fn assignment_alignment_requires_matching_indentation() {
        assert_eq!(
            render("value :- inline(#{long_key: value}),\nDict = #{\na: one,\nb: two\n}."),
            "value :-\n    inline(#{long_key: value}),\n    Dict = #{\n        a: one,\n        b: two\n    }."
        );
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

        assert_eq!(buffer.finish(), "first,  % one\nsecond. % two");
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

    #[test]
    fn void_space_does_not_duplicate_preserved_string_content() {
        let mut buffer = super::RenderBuffer::default();
        buffer.push_clause(1, "format(\"\ncontent\n\n\", []).");
        buffer.push_void(3);

        assert_eq!(buffer.finish(), "    format(\"\ncontent\n\n\", []).");
    }
}
