//! The engine's own modules, gathered under one parent so a visibility can
//! name them as a group.
//!
//! Rust can say "visible inside this module tree"; it cannot say "visible to everyone
//! except `crate::cards`". Putting every engine module under ONE parent turns the second
//! sentence into the first: a field declared `pub(in crate::internals)` is readable by
//! every engine module and by no card file, and the compiler — not a rule in a doc — is
//! what enforces it.
//!
//! Nothing here is re-exported publicly from this module; `lib.rs` owns the crate's
//! outward surface and re-exports the same items it always did, so the crate's external
//! API (live-match, api, match-ai) is unchanged.

pub(crate) mod card_def;
pub(crate) mod card_instance;
pub(crate) mod card_query;
pub(crate) mod card_text;
pub(crate) mod client_event;
pub(crate) mod ctx;
pub(crate) mod decision;
pub(crate) mod deck_trash;
pub(crate) mod display_name;
pub(crate) mod dp_explanation;
pub(crate) mod effect_evolution;
pub(crate) mod engine;
pub(crate) mod event_log;
pub(crate) mod frame;
pub(crate) mod label_wording;
pub(crate) mod legal;
pub(in crate::internals) mod loop_references;
pub(in crate::internals) mod loop_transport;
pub(crate) mod note;
pub(crate) mod op;
pub(crate) mod persistent_order;
pub(crate) mod reference;
pub(crate) mod refusal;
pub(crate) mod revealed;
pub(crate) mod sim;
pub(crate) mod state;
pub(crate) mod view;
pub(crate) mod zone_placement;

#[cfg(test)]
pub(crate) mod trace;

#[cfg(test)]
pub(crate) mod persistent_test_support;
