use super::Span;
use crate::render::RenderBuffer;

#[derive(Debug, PartialEq, Eq)]
pub enum Whitespace<'source> {
    VoidSpace(VoidSpace<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct VoidSpace<'source> {
    pub source: &'source str,
    pub span: Span,
}

impl Whitespace<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::VoidSpace(value) => value.render(buffer),
        }
    }
}

impl VoidSpace<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_void(self.span.start_line);
    }
}
