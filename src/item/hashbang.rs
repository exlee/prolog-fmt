use super::Span;
use crate::render::RenderBuffer;

#[derive(Debug, PartialEq, Eq)]
pub struct Hashbang<'source> {
    pub source: &'source str,
    pub span: Span,
}

impl Hashbang<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_block(self.span.start_line, self.source);
    }
}
