use super::{CardFacts, CardTraits, printed_name_contains};

/// A name question supplied by the declared query; its raw text stays inside the engine.
pub struct NameQuestion<'a> {
    text: &'a str,
    contains: bool,
}

impl NameQuestion<'_> {
    pub(in crate::internals) fn answer(
        self,
        exact: impl FnOnce(&str) -> bool,
        contains: impl FnOnce(&str) -> bool,
    ) -> bool {
        if self.contains {
            contains(self.text)
        } else {
            exact(self.text)
        }
    }
}

/// Comparable trait identity without a string conversion or public constructor.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TraitIdentity(&'static str);

impl TraitIdentity {
    pub(in crate::internals) fn new(text: &'static str) -> Self {
        Self(text)
    }
}

/// The printed Save text flag is only requested through a bound text query.
#[derive(Clone, Copy)]
pub struct SaveTextQuestion {
    _private: (),
}

pub struct NumberQuestion<'a> {
    numbers: &'a [&'a str],
}
impl NumberQuestion<'_> {
    pub(in crate::internals) fn matches(self, number: &str) -> bool {
        self.numbers.contains(&number)
    }
}

pub(in crate::internals) trait RawCardFacts: CardFacts {
    fn printed_number_is_any(&self, numbers: &[&str]) -> bool {
        self.answer_printed_number(NumberQuestion { numbers })
    }
    fn xros_alias_is(&self, text: &str) -> bool {
        self.answer_xros_alias(NameQuestion {
            text,
            contains: false,
        })
    }
    fn xros_alias_contains(&self, text: &str) -> bool {
        self.answer_xros_alias(NameQuestion {
            text,
            contains: true,
        })
    }
    fn prints_save(&self) -> bool {
        self.answer_save_text(SaveTextQuestion { _private: () })
    }
    fn printed_name_is(&self, name: &str) -> bool {
        self.answer_printed_name(NameQuestion {
            text: name,
            contains: false,
        })
    }
    fn printed_name_contains(&self, text: &str) -> bool {
        self.answer_printed_name(NameQuestion {
            text,
            contains: true,
        })
    }
    fn name_is(&self, name: &str) -> bool {
        self.answer_name(NameQuestion {
            text: name,
            contains: false,
        })
    }
    fn name_contains(&self, text: &str) -> bool {
        self.answer_name(NameQuestion {
            text,
            contains: true,
        })
    }
    fn base_traits(&self) -> impl Iterator<Item = &'static str> {
        self.intrinsic_trait_identities().map(|t| t.0)
    }
    fn has_base_trait(&self, name: &str) -> bool {
        self.base_traits().any(|t| t == name)
    }
    fn has_base_trait_containing(&self, fragment: &str) -> bool {
        !fragment.is_empty() && self.base_traits().any(|t| t.contains(fragment))
    }

    fn option_name_is(&self, name: &str) -> bool {
        self.is_option_card()
            && self.dual().map_or_else(
                || self.name_is(name),
                |d| {
                    d.answer_name(NameQuestion {
                        text: name,
                        contains: false,
                    })
                },
            )
    }
    fn option_name_contains(&self, name: &str) -> bool {
        self.is_option_card()
            && self.dual().map_or_else(
                || self.name_contains(name),
                |d| {
                    d.answer_name(NameQuestion {
                        text: name,
                        contains: true,
                    })
                },
            )
    }
}
impl<T: CardFacts + ?Sized> RawCardFacts for T {}

pub(in crate::internals) trait RawCardTraits: CardTraits {
    fn effective_traits(&self) -> impl Iterator<Item = &'static str> {
        self.trait_identities().map(|t| t.0)
    }
    fn has_trait(&self, name: &str) -> bool {
        self.effective_traits().any(|t| t == name)
    }
    fn has_trait_containing(&self, fragment: &str) -> bool {
        !fragment.is_empty() && self.effective_traits().any(|t| t.contains(fragment))
    }
}
impl<T: CardTraits + ?Sized> RawCardTraits for T {}

/// Readable Option-face facts; its name is queried through the owning card.
#[derive(Clone, Copy)]
pub struct OptionRead<'a>(&'a super::DualSide);

impl<'a> OptionRead<'a> {
    pub(in crate::internals) fn new(side: &'a super::DualSide) -> Self {
        Self(side)
    }
    pub fn colors(self) -> &'static [crate::Color] {
        self.0.colors
    }
    pub fn printed_use_cost(self) -> crate::CardNumber<i32> {
        self.0.use_cost
    }
    fn answer_name(self, question: NameQuestion<'_>) -> bool {
        question.answer(
            |name| self.0.name == name,
            |name| printed_name_contains(self.0.name, name),
        )
    }
}

/// Rule-number comparison is overlap, not equivalence: aliases need not be transitive.
#[derive(Clone, Copy)]
pub struct CardNumberIdentity {
    printed: &'static str,
    aliases: &'static [&'static str],
}
impl CardNumberIdentity {
    pub(in crate::internals) fn new(
        printed: &'static str,
        aliases: &'static [&'static str],
    ) -> Self {
        Self { printed, aliases }
    }
    pub fn overlaps(self, other: Self) -> bool {
        std::iter::once(self.printed)
            .chain(self.aliases.iter().copied())
            .any(|number| number == other.printed || other.aliases.contains(&number))
    }
}
