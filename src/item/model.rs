use super::{
    CHRPredicate, Fact, Hashbang, Initialization, MacroItem, Predicate, Query, Span, Whitespace,
};
use crate::render::RenderBuffer;

#[derive(Debug, PartialEq, Eq)]
pub enum Item<'source> {
    Hashbang(Hashbang<'source>),
    Fact(Fact<'source>),
    Predicate(Predicate<'source>),
    Query(Query<'source>),
    Initialization(Initialization<'source>),
    Macro(MacroItem<'source>),
    Whitespace(Whitespace<'source>),
}

impl Item<'_> {
    pub fn render(&self, buffer: &mut RenderBuffer) {
        match self {
            Self::Hashbang(value) => value.render(buffer),
            Self::Fact(value) => value.render(buffer),
            Self::Predicate(value) => value.render(buffer),
            Self::Query(value) => value.render(buffer),
            Self::Initialization(value) => value.render(buffer),
            Self::Macro(value) => value.render(buffer),
            Self::Whitespace(value) => value.render(buffer),
        }
    }
}

impl<'source> Item<'source> {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Hashbang(_) => "hashbang",
            Self::Fact(_) => "fact",
            Self::Predicate(Predicate::Regular(_)) => "regular predicate",
            Self::Predicate(Predicate::DCG(_)) => "DCG predicate",
            Self::Predicate(Predicate::CHR(CHRPredicate::OneSided(_))) => "one-sided CHR rule",
            Self::Predicate(Predicate::CHR(CHRPredicate::Simplification(_))) => {
                "simplification CHR rule"
            }
            Self::Predicate(Predicate::CHR(CHRPredicate::Simpagation(_))) => "simpagation CHR rule",
            Self::Predicate(Predicate::Macro(_)) => "macro predicate",
            Self::Query(_) => "query",
            Self::Initialization(_) => "initialization",
            Self::Macro(_) => "macro item",
            Self::Whitespace(Whitespace::VoidSpace(_)) => "void space",
        }
    }

    pub fn source(&self) -> &'source str {
        match self {
            Self::Hashbang(value) => value.source,
            Self::Fact(value) => value.source,
            Self::Predicate(Predicate::Regular(value)) => value.source,
            Self::Predicate(Predicate::DCG(value)) => value.source,
            Self::Predicate(Predicate::CHR(CHRPredicate::OneSided(value))) => value.source,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simplification(value))) => value.source,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simpagation(value))) => value.source,
            Self::Predicate(Predicate::Macro(value)) => value.source,
            Self::Query(value) => value.source,
            Self::Initialization(value) => value.source,
            Self::Macro(value) => value.source,
            Self::Whitespace(Whitespace::VoidSpace(value)) => value.source,
        }
    }

    pub fn span(&self) -> Span {
        match self {
            Self::Hashbang(value) => value.span,
            Self::Fact(value) => value.span,
            Self::Predicate(Predicate::Regular(value)) => value.span,
            Self::Predicate(Predicate::DCG(value)) => value.span,
            Self::Predicate(Predicate::CHR(CHRPredicate::OneSided(value))) => value.span,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simplification(value))) => value.span,
            Self::Predicate(Predicate::CHR(CHRPredicate::Simpagation(value))) => value.span,
            Self::Predicate(Predicate::Macro(value)) => value.span,
            Self::Query(value) => value.span,
            Self::Initialization(value) => value.span,
            Self::Macro(value) => value.span,
            Self::Whitespace(Whitespace::VoidSpace(value)) => value.span,
        }
    }
}
