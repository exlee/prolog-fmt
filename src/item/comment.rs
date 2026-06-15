use super::{InlineCommentRef, LineCommentRef, Span};
use crate::render::RenderBuffer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Comment<'source> {
    Vertical(VerticalComment<'source>),
    Block(BlockComment<'source>),
    Inline(InlineCommentRef<'source>),
    Line(LineCommentRef<'source>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerticalComment<'source> {
    pub comments: Vec<InlineCommentRef<'source>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockComment<'source> {
    pub comments: Vec<LineCommentRef<'source>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InlineComment<'source> {
    pub source: &'source str,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LineComment<'source> {
    pub source: &'source str,
    pub span: Span,
}

impl Comment<'_> {
    pub fn compose(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::Inline(value) => buffer.attach_inline(value.span.start_line, &value.render()),
            Self::Line(value) => buffer.push_block(value.span.start_line, value.render()),
            Self::Vertical(value) => value.compose(buffer),
            Self::Block(value) => value.compose(buffer),
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Vertical(_) => "vertical",
            Self::Block(_) => "block",
            Self::Inline(_) => "inline",
            Self::Line(_) => "line",
        }
    }

    pub fn source(&self) -> Option<&str> {
        match self {
            Self::Vertical(_) | Self::Block(_) => None,
            Self::Inline(value) => Some(value.source),
            Self::Line(value) => Some(value.source),
        }
    }

    pub fn span(&self) -> Span {
        let merge = |first: Span, last: Span| Span {
            start: first.start,
            end: last.end,
            start_line: first.start_line,
            end_line: last.end_line,
        };
        match self {
            Self::Vertical(value) => merge(
                value
                    .comments
                    .first()
                    .expect("vertical comment member")
                    .span,
                value.comments.last().expect("vertical comment member").span,
            ),
            Self::Block(value) => merge(
                value.comments.first().expect("block comment member").span,
                value.comments.last().expect("block comment member").span,
            ),
            Self::Inline(value) => value.span,
            Self::Line(value) => value.span,
        }
    }
}

impl VerticalComment<'_> {
    pub fn compose(&self, buffer: &mut RenderBuffer) {
        buffer.schedule_vertical(
            self.comments
                .iter()
                .zip(render_comment_block(
                    self.comments.iter().map(|comment| comment.render()),
                ))
                .map(|(comment, rendered)| (comment.span.start_line, rendered)),
        );
    }
}

impl BlockComment<'_> {
    pub fn compose(&self, buffer: &mut RenderBuffer) {
        for (comment, rendered) in self.comments.iter().zip(render_comment_block(
            self.comments.iter().map(|comment| comment.render()),
        )) {
            let trimmed = rendered.trim_start();
            let text = if let Some(content) = trimmed.strip_prefix('%') {
                let indentation = &rendered[..rendered.len() - trimmed.len()];
                if indentation.is_empty() {
                    rendered
                } else {
                    let source_content = comment
                        .source
                        .trim_start()
                        .strip_prefix('%')
                        .expect("rendered percent comment source");
                    let content = if source_content.starts_with(char::is_whitespace)
                        || source_content.is_empty()
                    {
                        content
                    } else {
                        content.strip_prefix(' ').unwrap_or(content)
                    };
                    format!(
                        "%{}{}",
                        " ".repeat(indentation.chars().count().saturating_sub(1)),
                        content
                    )
                }
            } else {
                rendered
            };
            buffer.push_block(comment.span.start_line, text);
        }
    }
}

pub(super) fn render_comment_block(comments: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut comments: Vec<_> = comments.into_iter().collect();
    let width = comments
        .iter()
        .map(|comment| comment.chars().count())
        .max()
        .unwrap_or_default();
    for comment in &mut comments {
        let trimmed = comment.trim_start();
        let Some(content) = trimmed.strip_prefix("% ") else {
            continue;
        };
        let mut characters = content.chars();
        let Some(drawing) = characters.next() else {
            continue;
        };
        if is_excluded_drawing_character(drawing)
            || drawing.is_alphanumeric()
            || !characters.all(|other| other == drawing)
        {
            continue;
        }
        let indentation = &comment[..comment.len() - trimmed.len()];
        *comment = format!(
            "{indentation}% {}",
            drawing
                .to_string()
                .repeat(width.saturating_sub(indentation.chars().count() + 2))
        );
    }
    comments
}

fn is_excluded_drawing_character(character: char) -> bool {
    matches!(character, '%' | '/' | '|' | ':' | '.')
}

impl InlineComment<'_> {
    pub fn render(&self) -> String {
        normalize_comment_spacing(self.source)
    }
}

impl LineComment<'_> {
    pub fn render(&self) -> String {
        normalize_comment_spacing(self.source)
    }
}

fn normalize_comment_spacing(source: &str) -> String {
    let Some(marker) = source.find('%') else {
        return source.to_owned();
    };
    if matches!(
        source.as_bytes().get(marker + 1),
        Some(b'%' | b'!' | b'@' | b'?')
    ) {
        return source.to_owned();
    }
    let content = marker + 1;
    if source[content..].starts_with(char::is_whitespace) || content == source.len() {
        source.to_owned()
    } else {
        format!("{} {}", &source[..content], &source[content..])
    }
}
