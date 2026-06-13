use super::Span;
use crate::render::RenderBuffer;

#[derive(Debug, PartialEq, Eq)]
pub struct MacroItem<'source> {
    pub source: &'source str,
    pub span: Span,
}

impl MacroItem<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_discovered_source(self.span.start_line, self.source);
    }
}
