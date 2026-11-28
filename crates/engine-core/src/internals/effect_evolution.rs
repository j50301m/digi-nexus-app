//! Source-bound requirements for effect digivolution; payment and line scope stay independent.
use crate::{CardDef, RequirementMode};

pub struct EvolutionRef {
    card: &'static CardDef,
    clause: &'static str,
    key: &'static str,
    mode: RequirementMode,
}

impl EvolutionRef {
    #[cfg(test)]
    pub fn test_mode(mode: RequirementMode) -> Self {
        Self {
            card: &CardDef::EMPTY,
            clause: "fixture",
            key: "fixture",
            mode,
        }
    }
    pub fn mode(&self) -> RequirementMode {
        self.mode.clone()
    }
    pub fn card(&self) -> &'static CardDef {
        self.card
    }
    pub fn clause(&self) -> &'static str {
        self.clause
    }
    pub fn key(&self) -> &'static str {
        self.key
    }
    pub fn waiver(&self) -> &'static str {
        self.mode.waiver()
    }
}

macro_rules! evolutions {
    ($($module:ident($card:expr) { $($name:ident: ($clause:literal, $mode:expr)),* $(,)? })*) => {
        pub mod catalog {
            $(pub mod $module {
                $(pub static $name: super::super::EvolutionRef = super::super::EvolutionRef {
                    card: $card, clause: $clause, key: concat!(stringify!($module), "::", stringify!($name)), mode: $mode,
                };)*
            })*
        }
        static DECLARATIONS: &[&EvolutionRef] = &[$($(&catalog::$module::$name,)*)*];
        pub fn evolution_declarations() -> &'static [&'static EvolutionRef] {
            DECLARATIONS
        }
    };
}

include!("effect_evolution_catalog.rs");
