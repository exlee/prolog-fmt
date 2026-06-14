use super::Span;

#[derive(Debug, PartialEq, Eq)]
pub struct Clause<'source> {
    pub source: &'source str,
    pub span: Span,
    pub following: Option<ClauseOperator>,
    pub conditional: Option<ConditionalClause<'source>>,
    pub disjunction: Option<DisjunctionClause>,
    pub parenthesized_semicolon: Option<ParenthesizedSemicolonClause>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ConditionalClause<'source> {
    pub condition: &'source str,
    pub then_branch: &'source str,
    pub else_branch: &'source str,
    pub multiline: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DisjunctionClause {
    pub rendered: String,
    pub inline_with_head: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParenthesizedSemicolonClause {
    pub rendered: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClauseOperator {
    Conjunction,
    Disjunction,
    VerticalPipe,
}

impl Clause<'_> {
    pub fn render(&self) -> String {
        if let Some(parenthesized) = &self.parenthesized_semicolon {
            return parenthesized.rendered.clone();
        }
        if let Some(disjunction) = &self.disjunction {
            return disjunction.rendered.clone();
        }
        let Some(conditional) = &self.conditional else {
            return self.source.to_owned();
        };
        if conditional.multiline {
            format!(
                "{}\n-> {}\n;  {}",
                conditional.condition, conditional.then_branch, conditional.else_branch
            )
        } else {
            format!(
                "{} -> {} ; {}",
                conditional.condition, conditional.then_branch, conditional.else_branch
            )
        }
    }
}

impl ClauseOperator {
    pub(super) fn render(self) -> &'static str {
        match self {
            Self::Conjunction => ",",
            Self::Disjunction => ";",
            Self::VerticalPipe => " |",
        }
    }
}
