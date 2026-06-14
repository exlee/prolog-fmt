use super::Span;
use crate::render::RenderBuffer;

#[derive(Debug, PartialEq, Eq)]
pub enum InitializationKind<'source> {
    Call,
    Declaration {
        name: &'source str,
        declarations: Vec<&'source str>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Initialization<'source> {
    pub source: &'source str,
    pub span: Span,
    pub kind: InitializationKind<'source>,
}

impl Initialization<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        let InitializationKind::Declaration { name, declarations } = &self.kind else {
            buffer.push_discovered_source(self.span.start_line, self.source);
            return;
        };

        let mut rendered = format!(":- {name}");
        if declarations.len() == 1 {
            rendered.push(' ');
        } else {
            rendered.push('\n');
            // 5 spaces for visual separation from ordinary predicate clauses.
            rendered.push_str("     ");
        }
        for (index, declaration) in declarations.iter().enumerate() {
            if index > 0 {
                rendered.push_str(",\n     ");
            }
            rendered.push_str(declaration.trim());
        }
        rendered.push('.');
        buffer.push_aligned_code_block(self.span.start_line, &rendered);
    }
}
