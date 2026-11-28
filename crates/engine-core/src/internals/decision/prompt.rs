//! Closed card-authored prompts and the data used to audit them.
use crate::PromptText;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptRef {
    owner: &'static str,
    key: &'static str,
    text: PromptText,
    legacy_field_order: bool,
}

impl PromptRef {
    const KIND: PromptKind = PromptKind::Question;
    const fn prompt(&self) -> &PromptRef {
        self
    }

    const fn declared(owner: &'static str, key: &'static str, text: PromptText) -> Self {
        Self {
            owner,
            key,
            text,
            legacy_field_order: false,
        }
    }

    pub(in crate::internals) fn uses_legacy_field_order(&self) -> bool {
        self.legacy_field_order
    }

    const fn legacy_field_order(mut self) -> Self {
        self.legacy_field_order = true;
        self
    }

    // Recorded positional answers must retain the ordering used when they were written.
    pub(in crate::internals) fn field_order(
        &self,
        identities: impl Iterator<Item = Option<crate::Iid>>,
    ) -> Vec<usize> {
        let mut entries: Vec<_> = identities.enumerate().collect();
        if self.legacy_field_order {
            entries.sort_by_key(|(index, iid)| (iid.is_none(), iid.unwrap_or_default(), *index));
        }
        entries.into_iter().map(|(index, _)| index).collect()
    }

    pub const fn text(&self) -> &PromptText {
        &self.text
    }

    pub(in crate::internals) fn engine(text: PromptText) -> Self {
        Self::declared("shared", "engine", text)
    }

    /// A position label contains no authored language.
    pub fn position(position: usize) -> Self {
        Self::declared(
            "shared",
            "position",
            PromptText::uniform(position.to_string()),
        )
    }

    #[cfg(test)]
    pub(crate) const fn fixture(text: PromptText) -> Self {
        Self::declared("fixture", "fixture", text)
    }

    #[cfg(test)]
    pub(crate) const fn new(
        en: &'static str,
        ja: &'static str,
        hant: &'static str,
        hans: &'static str,
    ) -> Self {
        Self::declared("fixture", "fixture", PromptText::new(en, ja, hant, hans))
    }
}

impl std::ops::Deref for PromptRef {
    type Target = PromptText;
    fn deref(&self) -> &Self::Target {
        self.text()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadingRef(PromptRef);

impl HeadingRef {
    const KIND: PromptKind = PromptKind::Heading;
    const fn declared(owner: &'static str, key: &'static str, text: PromptText) -> Self {
        Self(PromptRef::declared(owner, key, text))
    }
    const fn prompt(&self) -> &PromptRef {
        &self.0
    }
    pub const fn text(&self) -> &PromptText {
        self.0.text()
    }
    pub(in crate::internals) fn engine(text: PromptText) -> Self {
        Self(PromptRef::engine(text))
    }
    #[cfg(test)]
    pub(crate) const fn fixture(text: PromptText) -> Self {
        Self(PromptRef::fixture(text))
    }
}
impl std::ops::Deref for HeadingRef {
    type Target = PromptRef;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub struct RevealedPrompt(PromptRef);
impl RevealedPrompt {
    const KIND: PromptKind = PromptKind::RevealedCard;
    const fn declared(owner: &'static str, key: &'static str, text: PromptText) -> Self {
        Self(PromptRef::declared(owner, key, text))
    }
    const fn prompt(&self) -> &PromptRef {
        &self.0
    }
    pub fn for_revealed(&self, card: &crate::RevealedCard) -> PromptRef {
        PromptRef::declared(
            self.0.owner,
            self.0.key,
            render_revealed(self.0.text(), &(card.offset.0 + 1).to_string(), card.card()),
        )
    }
}
fn render_revealed(text: &PromptText, position: &str, number: &str) -> PromptText {
    let render = |s: &str| {
        s.replace("{position}", position)
            .replace("{number}", number)
    };
    PromptText::owned(
        render(&text.en),
        render(&text.ja),
        render(&text.zh_hant),
        render(&text.zh_hans),
    )
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptKind {
    Question,
    Heading,
    RevealedCard,
}

pub struct PromptDeclaration {
    pub owner: &'static str,
    pub key: &'static str,
    pub kind: PromptKind,
    pub prompt: &'static PromptRef,
}

impl PromptDeclaration {
    /// Audit template wording without treating a position or card number as authored language.
    pub fn wording(&self) -> PromptText {
        match self.kind {
            PromptKind::Question | PromptKind::Heading => self.prompt.text().clone(),
            PromptKind::RevealedCard => render_revealed(self.prompt.text(), "1", "1"),
        }
    }
}

pub fn prompt_declarations() -> &'static [PromptDeclaration] {
    catalog::ALL
}

pub(crate) mod catalog {
    include!("prompt_catalog.rs");
}

pub type PromptGroup = crate::PickGroup<HeadingRef>;

impl crate::GroupLabel<HeadingRef> {
    pub(in crate::internals) fn render(&self) -> crate::GroupLabel {
        match self {
            Self::Key(key) => crate::GroupLabel::Key(*key),
            Self::Text(text) => crate::GroupLabel::Text(text.text().clone()),
        }
    }
}
impl PromptGroup {
    pub fn selection(prompt: &PromptRef, eligible: Vec<usize>, bounds: (u8, u8)) -> Self {
        Self {
            label: crate::GroupLabel::Text(HeadingRef::engine(prompt.text().clone())),
            eligible,
            min: bounds.0,
            max: bounds.1,
        }
    }

    pub(in crate::internals) fn render(self) -> crate::PickGroup {
        crate::PickGroup {
            label: self.label.render(),
            eligible: self.eligible,
            min: self.min,
            max: self.max,
        }
    }
}

impl serde::Serialize for PromptRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.text.serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiled_prompts_keep_their_answer_order() {
        let identities = [Some(9), None, Some(2), Some(9), None, Some(1)];
        let mut legacy = 0;
        for entry in prompt_declarations() {
            let expected = if entry.prompt.legacy_field_order {
                legacy += 1;
                vec![5, 2, 0, 3, 1, 4]
            } else {
                vec![0, 1, 2, 3, 4, 5]
            };
            assert_eq!(
                entry.prompt.field_order(identities.into_iter()),
                expected,
                "{}",
                entry.key
            );
        }
        assert!(legacy > 0, "no legacy answer order exercised");
    }
}
