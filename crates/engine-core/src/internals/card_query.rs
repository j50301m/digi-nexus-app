//! Executable, source-bound card queries and their compiled audit records.
use crate::card_def::{RawCardFacts as _, RawCardTraits as _};
use crate::{CardDef, CardFacts, CardTraits, TextFamily};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameMatch {
    Exact,
    Contains,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraitMatch {
    Exact,
    Contains,
}

/// A registered effect box, or one quoted-token occurrence in the complete printed text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryClause {
    Effect(&'static str),
    PrintedOccurrence(usize),
}

struct Source {
    card: &'static CardDef,
    clause: QueryClause,
    key: &'static str,
}

pub struct NameRef {
    source: Source,
    mode: NameMatch,
    token: &'static str,
}

impl PartialEq for NameRef {
    fn eq(&self, other: &Self) -> bool {
        self.source.card.number == other.source.card.number
            && self.mode == other.mode
            && self.token == other.token
    }
}
impl Eq for NameRef {}

impl NameRef {
    pub(in crate::internals) fn display_token(&self) -> &'static str {
        self.token
    }

    #[cfg(test)]
    pub const fn test_exact(token: &'static str) -> Self {
        Self::declared(
            &CardDef::EMPTY,
            QueryClause::Effect("fixture"),
            "fixture",
            NameMatch::Exact,
            token,
        )
    }
    #[cfg(test)]
    pub const fn test_contains(token: &'static str) -> Self {
        Self::declared(
            &CardDef::EMPTY,
            QueryClause::Effect("fixture"),
            "fixture",
            NameMatch::Contains,
            token,
        )
    }

    const fn declared(
        card: &'static CardDef,
        clause: QueryClause,
        key: &'static str,
        mode: NameMatch,
        token: &'static str,
    ) -> Self {
        Self {
            source: Source { card, clause, key },
            mode,
            token,
        }
    }

    pub(in crate::internals) fn filter_slot(&self) -> usize {
        match self.mode {
            NameMatch::Exact => 0,
            NameMatch::Contains => 1,
        }
    }

    pub(in crate::internals) fn matches_option(&self, candidate: &impl CardFacts) -> bool {
        match self.mode {
            NameMatch::Exact => candidate.option_name_is(self.token),
            NameMatch::Contains => candidate.option_name_contains(self.token),
        }
    }

    pub(in crate::internals) fn matches_event<I: crate::IdentityFamily>(
        &self,
        candidate: &crate::CardAtEventData<I>,
    ) -> bool {
        match self.mode {
            NameMatch::Exact => candidate.name_is_for(self.source.card, self.token),
            NameMatch::Contains => candidate.name_contains(self.token),
        }
    }

    pub fn matches(&self, candidate: &impl CardFacts) -> bool {
        match self.mode {
            NameMatch::Exact => {
                crate::card_def::name_is_for(self.source.card, candidate, self.token)
            }
            NameMatch::Contains => candidate.name_contains(self.token),
        }
    }
}

pub struct TraitRef {
    source: Source,
    mode: TraitMatch,
    token: &'static str,
}

impl PartialEq for TraitRef {
    fn eq(&self, other: &Self) -> bool {
        self.source.card.number == other.source.card.number
            && self.mode == other.mode
            && self.token == other.token
    }
}
impl Eq for TraitRef {}

impl TraitRef {
    #[cfg(test)]
    pub const fn test_exact(token: &'static str) -> Self {
        Self::declared(
            &CardDef::EMPTY,
            QueryClause::Effect("fixture"),
            "fixture",
            TraitMatch::Exact,
            token,
        )
    }
    #[cfg(test)]
    pub const fn test_contains(token: &'static str) -> Self {
        Self::declared(
            &CardDef::EMPTY,
            QueryClause::Effect("fixture"),
            "fixture",
            TraitMatch::Contains,
            token,
        )
    }

    const fn declared(
        card: &'static CardDef,
        clause: QueryClause,
        key: &'static str,
        mode: TraitMatch,
        token: &'static str,
    ) -> Self {
        Self {
            source: Source { card, clause, key },
            mode,
            token,
        }
    }

    pub(in crate::internals) fn matches_event<I: crate::IdentityFamily>(
        &self,
        candidate: &crate::CardAtEventData<I>,
    ) -> bool {
        match self.mode {
            TraitMatch::Exact => candidate.has_trait(self.token),
            TraitMatch::Contains => candidate.has_trait_containing(self.token),
        }
    }

    pub fn matches(&self, candidate: &impl CardTraits) -> bool {
        match self.mode {
            TraitMatch::Exact => candidate.has_trait(self.token),
            TraitMatch::Contains => candidate.has_trait_containing(self.token),
        }
    }
}

pub struct TextRef {
    source: Source,
    token: TextFamily,
}

impl TextRef {
    #[cfg(test)]
    pub const fn test_family(family: TextFamily) -> Self {
        Self::declared(
            &CardDef::EMPTY,
            QueryClause::Effect("fixture"),
            "fixture",
            family,
        )
    }

    pub fn matches_top<'a, B: crate::ScopedBoardRead<'a>>(
        &self,
        board: B,
        registry: impl crate::RegistryRead<'a>,
        iid: impl std::borrow::Borrow<<B::Identities as crate::IdentityFamily>::Instance>,
    ) -> bool {
        board
            .live_top(registry, iid)
            .is_some_and(|card| self.matches(&card))
    }

    pub fn matches_event<I: crate::IdentityFamily>(
        &self,
        card: &crate::CardAtEventData<I>,
    ) -> bool {
        card.has_text_family(self.token)
    }

    const fn declared(
        card: &'static CardDef,
        clause: QueryClause,
        key: &'static str,
        token: TextFamily,
    ) -> Self {
        Self {
            source: Source { card, clause, key },
            token,
        }
    }

    pub fn matches(&self, candidate: &impl CardFacts) -> bool {
        self.token.matches(candidate)
    }
}

pub enum QueryDeclaration {
    NameRef(&'static NameRef),
    TraitRef(&'static TraitRef),
    TextRef(&'static TextRef),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryKind {
    Name(NameMatch),
    Trait(TraitMatch),
    Text,
}

impl QueryDeclaration {
    fn source(&self) -> &Source {
        match self {
            Self::NameRef(query) => &query.source,
            Self::TraitRef(query) => &query.source,
            Self::TextRef(query) => &query.source,
        }
    }

    pub fn card(&self) -> &'static CardDef {
        self.source().card
    }
    pub fn clause(&self) -> QueryClause {
        self.source().clause
    }
    pub fn key(&self) -> &'static str {
        self.source().key
    }
    pub fn kind(&self) -> QueryKind {
        match self {
            Self::NameRef(query) => QueryKind::Name(query.mode),
            Self::TraitRef(query) => QueryKind::Trait(query.mode),
            Self::TextRef(_) => QueryKind::Text,
        }
    }
    pub fn tokens(&self) -> &[&'static str] {
        match self {
            Self::NameRef(query) => std::slice::from_ref(&query.token),
            Self::TraitRef(query) => std::slice::from_ref(&query.token),
            Self::TextRef(query) => query.token.tokens(),
        }
    }
    pub fn token(&self) -> &'static str {
        match self {
            Self::NameRef(query) => query.token,
            Self::TraitRef(query) => query.token,
            Self::TextRef(query) => query.token.tokens()[0],
        }
    }
}

pub fn query_declarations() -> &'static [QueryDeclaration] {
    catalog::ALL
}

pub(crate) mod catalog {
    include!("card_query_catalog.rs");
}

impl std::fmt::Debug for NameRef {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_tuple("NameRef")
            .field(&self.source.key)
            .finish()
    }
}

impl std::fmt::Debug for TraitRef {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_tuple("TraitRef")
            .field(&self.source.key)
            .finish()
    }
}

impl std::fmt::Debug for TextRef {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_tuple("TextRef")
            .field(&self.source.key)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_use_their_registered_card() {
        for query in query_declarations() {
            let card = crate::cards::card(query.card().number).unwrap();
            assert!(std::ptr::eq(query.card(), card), "{}", query.key());
        }
    }
}
