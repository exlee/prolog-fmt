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
            .rfind(|line| line.source_line <= source_line && !line.text.trim().is_empty())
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

mod assignment;
mod brackets;
use assignment::*;
use brackets::*;

#[cfg(test)]
mod tests;
