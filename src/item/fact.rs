use super::Span;
use crate::render::RenderBuffer;

#[derive(Debug, PartialEq, Eq)]
pub struct Fact<'source> {
    pub source: &'source str,
    pub span: Span,
    pub name: &'source str,
    pub arity: usize,
}

impl Fact<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_discovered_source(self.span.start_line, self.source);
    }
}
