//! Meilisearch subsystem for cards: both **query** ([`SearchClient::search`])
//! and **(re)build** ([`SearchClient::reindex`], which reads the card store via
//! `repo`). `api` only calls into here.
//!
//! Owns the `cards` index: **one document per card** carrying every language's
//! searchable text and display data. Search is language-agnostic (`search_text`
//! concatenates all languages); the caller picks a display language from
//! [`SearchDoc::langs`].

mod client;
mod filter;
mod model;

pub use client::{ReindexError, SearchClient, SearchError};
pub use model::{ArtImage, Localized, SearchDoc, SearchPage, SearchParams};
