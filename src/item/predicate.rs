use super::{ClauseRef, Span};
use crate::render::RenderBuffer;

#[derive(Debug, PartialEq, Eq)]
#[allow(clippy::upper_case_acronyms)]
pub enum Predicate<'source> {
    Regular(RegularPredicate<'source>),
    DCG(DCGPredicate<'source>),
    CHR(CHRPredicate<'source>),
    Macro(MacroPredicate<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct RegularPredicate<'source> {
    pub source: &'source str,
    pub span: Span,
    pub head: &'source str,
    pub operator: &'source str,
    pub clauses: Vec<ClauseRef<'source>>,
    pub tainted: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DCGPredicate<'source> {
    pub source: &'source str,
    pub span: Span,
    pub head: &'source str,
    pub clauses: Vec<ClauseRef<'source>>,
    pub tainted: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CHRPredicate<'source> {
    OneSided(OneSidedCHRRule<'source>),
    Simplification(SimplificationCHRRule<'source>),
    Simpagation(SimpagationCHRRule<'source>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct OneSidedCHRRule<'source> {
    pub source: &'source str,
    pub span: Span,
    pub head: &'source str,
    pub clauses: Vec<ClauseRef<'source>>,
    pub tainted: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SimplificationCHRRule<'source> {
    pub source: &'source str,
    pub span: Span,
    pub head: &'source str,
    pub clauses: Vec<ClauseRef<'source>>,
    pub tainted: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SimpagationCHRRule<'source> {
    pub source: &'source str,
    pub span: Span,
    pub head: &'source str,
    pub clauses: Vec<ClauseRef<'source>>,
    pub tainted: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MacroPredicate<'source> {
    pub source: &'source str,
    pub span: Span,
}

impl Predicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::Regular(value) => value.render(buffer),
            Self::DCG(value) => value.render(buffer),
            Self::CHR(value) => value.render(buffer),
            Self::Macro(value) => value.render(buffer),
        }
    }
}

impl RegularPredicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        if self.tainted {
            buffer.push_discovered_source(self.span.start_line, self.source);
            return;
        }
        if self.renders_inline() {
            buffer.push_code_block(
                self.span.start_line,
                &format!(
                    "{} {} {}.",
                    self.head,
                    self.operator,
                    self.clauses[0].render()
                ),
            );
            return;
        }
        if self.clauses.len() == 1
            && self.clauses[0]
                .disjunction
                .as_ref()
                .is_some_and(|disjunction| disjunction.inline_with_head)
        {
            let prefix = format!("{} {} ", self.head, self.operator);
            let mut composed = prefix.clone();
            for (index, line) in self.clauses[0].render().lines().enumerate() {
                if index > 0 {
                    composed.push('\n');
                    composed.push_str(&" ".repeat(prefix.chars().count()));
                }
                composed.push_str(line);
            }
            buffer.push_aligned_code_block(self.span.start_line, &composed);
            buffer.append_to_last_line(".");
            return;
        }
        buffer.push_code_block(
            self.span.start_line,
            &format!("{} {}", self.head, self.operator),
        );
        compose_clauses(buffer, &self.clauses);
        buffer.append_to_last_line(".");
    }

    pub(super) fn renders_inline(&self) -> bool {
        !self.tainted
            && !self.head.contains('\n')
            && self.clauses.len() == 1
            && !self.clauses[0].render().contains('\n')
    }
}

impl DCGPredicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        if self.tainted {
            buffer.push_discovered_source(self.span.start_line, self.source);
            return;
        }
        if !self.head.contains('\n')
            && self.clauses.len() == 1
            && !self.clauses[0].render().contains('\n')
        {
            buffer.push_code_block(
                self.span.start_line,
                &format!("{} --> {}.", self.head, self.clauses[0].render()),
            );
            return;
        }
        buffer.push_code_block(self.span.start_line, &format!("{} -->", self.head));
        compose_clauses(buffer, &self.clauses);
        buffer.append_to_last_line(".");
    }
}

impl OneSidedCHRRule<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        render_chr_rule(
            buffer,
            self.source,
            self.span,
            self.head,
            &self.clauses,
            self.tainted,
            "==>",
        );
    }
}

impl SimplificationCHRRule<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        render_chr_rule(
            buffer,
            self.source,
            self.span,
            self.head,
            &self.clauses,
            self.tainted,
            "<=>",
        );
    }
}

impl SimpagationCHRRule<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        render_chr_rule(
            buffer,
            self.source,
            self.span,
            self.head,
            &self.clauses,
            self.tainted,
            "<=>",
        );
    }
}

impl MacroPredicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        buffer.push_discovered_source(self.span.start_line, self.source);
    }
}

impl CHRPredicate<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::OneSided(value) => value.render(buffer),
            Self::Simplification(value) => value.render(buffer),
            Self::Simpagation(value) => value.render(buffer),
        }
    }

    pub(super) fn renders_inline(&self) -> bool {
        match self {
            Self::OneSided(value) => {
                chr_rule_renders_inline(value.head, &value.clauses, value.tainted)
            }
            Self::Simplification(value) => {
                chr_rule_renders_inline(value.head, &value.clauses, value.tainted)
            }
            Self::Simpagation(value) => {
                chr_rule_renders_inline(value.head, &value.clauses, value.tainted)
            }
        }
    }
}

fn render_chr_rule(
    buffer: &mut RenderBuffer,
    source: &str,
    span: Span,
    head: &str,
    clauses: &[ClauseRef<'_>],
    tainted: bool,
    operator: &str,
) {
    if tainted {
        buffer.push_discovered_source(span.start_line, source);
        return;
    }
    if chr_rule_renders_inline(head, clauses, tainted) {
        buffer.push_code_block(
            span.start_line,
            &format!("{head} {operator} {}.", clauses[0].render()),
        );
        return;
    }
    buffer.push_code_block(span.start_line, &format!("{head} {operator}"));
    compose_clauses(buffer, clauses);
    buffer.append_to_last_line(".");
}

fn chr_rule_renders_inline(head: &str, clauses: &[ClauseRef<'_>], tainted: bool) -> bool {
    !tainted && !head.contains('\n') && clauses.len() == 1 && !clauses[0].render().contains('\n')
}

fn compose_clauses(buffer: &mut RenderBuffer, clauses: &[ClauseRef<'_>]) {
    let mut prefix_vertical_pipe = false;
    for clause in clauses {
        if prefix_vertical_pipe {
            buffer.push_clause(clause.span.start_line, &format!("| {}", clause.render()));
            prefix_vertical_pipe = false;
        } else if clause.parenthesized_semicolon.is_some() {
            buffer.push_structured_clause(clause.span.start_line, &clause.render());
        } else if clause.disjunction.is_some() {
            buffer.push_aligned_clause(clause.span.start_line, &clause.render());
        } else if clause.conditional.is_none()
            && super::find_top_level_operator(clause.source, b":-").is_some()
        {
            buffer.push_compact_clause(clause.span.start_line, &clause.render());
        } else {
            buffer.push_clause(clause.span.start_line, &clause.render());
        }
        if let Some(operator) = clause.following {
            if operator == super::ClauseOperator::VerticalPipe {
                prefix_vertical_pipe = true;
            } else {
                buffer.append_to_last_line(operator.render());
            }
        }
    }
}
