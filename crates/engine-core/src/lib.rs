#![forbid(unsafe_code)]
//! Digimon Card Game rules engine.
//!
//! Actions and phase transitions emit events. Registered effects run in
//! rule order until a player must choose or the game reaches a stable state.
//! The build registers per-card definitions from `src/cards`.

pub type Iid = u32;
pub type Pid = usize; // 0 or 1
pub type CardId = String; // a printed number, e.g. "BT1-009"

// Cards are outside the internals module so restricted fields stay inaccessible.
pub mod cards;
mod internals;

#[cfg(test)]
pub(crate) use internals::trace;
pub(crate) use internals::{
    card_def, card_query, card_text, client_event, ctx, decision, display_name, engine, frame,
    label_wording, legal, note, op, refusal, revealed, sim, state, view,
};

#[cfg(test)]
mod board_change_events_tests;
#[cfg(test)]
mod card_deadline_test_support;
#[cfg(test)]
mod card_source_test_support;
#[cfg(test)]
mod cards_tests;
#[cfg(test)]
mod decision_source_context_tests;
#[cfg(test)]
mod digivolve_audit_tests;
#[cfg(test)]
mod dp_floor_and_treatment_explanations_tests;
#[cfg(test)]
mod dp_less_modifier_explanations_tests;
#[cfg(test)]
mod dp_override_breakdown_tests;
#[cfg(test)]
mod economy_tests;
#[cfg(test)]
mod effect_event_log_tests;
#[cfg(test)]
mod effect_preview_warnings_tests;
#[cfg(test)]
mod engine_tests;
#[cfg(test)]
mod inherited_effect_attribution_tests;
#[cfg(test)]
mod legal_actions_tests;
#[cfg(test)]
mod mass_effects_and_materials_tests;
#[cfg(test)]
mod modifier_display_values_tests;
#[cfg(test)]
mod modifier_precedence_tests;
#[cfg(test)]
mod ordinary_digivolution_trash_tests;
#[cfg(test)]
mod paused_run_events_tests;
#[cfg(test)]
mod placement_and_immunity_tests;
#[cfg(test)]
mod rejected_answer_tests;
#[cfg(test)]
mod state_selection_test_support;
#[cfg(test)]
mod turn_transition_events_tests;

pub use card_def::*;
pub use card_query::{
    NameMatch, NameRef, QueryClause, QueryDeclaration, QueryKind, TextRef, TraitMatch, TraitRef,
    query_declarations,
};
pub use card_text::*;
pub use client_event::*;
pub use ctx::*;
pub use decision::*;
pub use engine::*;
pub use frame::*;
pub(crate) use internals::card_instance::card_numbers;
pub use internals::card_instance::{CardInstance, CardNumbers, CardRefId, Cid};
pub use internals::deck_trash::{
    DeckTrashBatch, DeckTrashCard, DeckTrashDestination, DeckTrashMember, DeckTrashReceipt,
};
pub use internals::dp_explanation::{DpExplanation, DpReduction};
pub use internals::event_log::*;
pub use internals::reference::{
    AttackRef, CardIdentities, CardLifetimeRef, IdentityFamily, InstanceRef, RevealRef,
    RuntimeIdentities,
};
pub use internals::zone_placement::{
    CardPlacement, CardPlacementReceipt, PlacementCause, PlacementCauseData, PlacementZone,
    PlacementZoneData,
};
pub use legal::*;
pub use note::*;
pub use op::*;
pub use refusal::*;
pub use revealed::*;
pub use state::*;
pub(crate) use state::{FieldZone, base_dp_from, find_field_instance, find_instance, memory_from};
#[cfg(test)]
pub(crate) use state::{collect_modifiers, effective_colors, effective_dp, has_dp, has_keyword};
pub use view::*;

/// A [`Registry`] of every real card discovered under `src/cards/` (built by
/// `build.rs`). The entry point for playing with real card data.
pub fn card_registry() -> Registry {
    Registry::new(cards::all_cards())
}

#[cfg(test)]
pub(crate) use internals::persistent_test_support;

pub(crate) use internals::effect_evolution;
pub use internals::effect_evolution::{EvolutionRef, evolution_declarations};

#[cfg(test)]
pub mod card_test_choices;

#[cfg(test)]
pub use card_test_choices::CardTestChoices;

#[cfg(test)]
mod terminal_match_verdict_tests;
