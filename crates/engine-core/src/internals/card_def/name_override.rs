//! A printed rename instruction supplies the owned name stored in a timed override.

use super::CardDef;

#[derive(Clone, Debug, serde::Serialize)]
#[serde(transparent)]
pub struct NameOverride(String);

impl NameOverride {
    pub(in crate::internals) fn into_name(self) -> String {
        self.0
    }
    #[cfg(test)]
    pub fn test_name(name: impl Into<String>) -> Self {
        Self(name.into())
    }
}

pub struct RenameRef {
    card: &'static CardDef,
    clause: &'static str,
    token: &'static str,
}

impl RenameRef {
    pub fn name(&self) -> NameOverride {
        NameOverride(self.token.to_owned())
    }
    pub fn card(&self) -> &'static CardDef {
        self.card
    }
    pub fn clause(&self) -> &'static str {
        self.clause
    }
    pub fn token(&self) -> &'static str {
        self.token
    }
}

macro_rules! renames {
    ($($key:ident ($card:expr, $clause:literal, $token:literal),)*) => {
        pub mod rename {
            use super::*;
            $(pub static $key: RenameRef = RenameRef { card: $card, clause: $clause, token: $token };)*
        }
        static DECLARATIONS: &[&RenameRef] = &[$(&rename::$key,)*];
        pub fn rename_declarations() -> &'static [&'static RenameRef] { DECLARATIONS }
    };
}

renames! {
    EX13_031 (&crate::cards::card_ex13_031::CARD, "main-1", "スカモン"),
    BT11_043 (&crate::cards::card_bt11_043::CARD, "main-2", "スカモン"),
    BT14_097 (&crate::cards::card_bt14_097::CARD, "security-box", "スカモン"),
}
