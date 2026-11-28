//! HTTP handlers, grouped by resource. Each handler is a thin adapter that
//! extracts request data and calls into a subsystem (`repo` / `search` /
//! `deck-codec`); the router (`crate::router`) wires them to routes.

pub(crate) mod auth;
pub(crate) mod bot_drive;
mod card_text;
pub(crate) mod cards;
pub(crate) mod decks;
pub(crate) mod display;
pub(crate) mod health;
pub(crate) mod live;
pub(crate) mod matches;
pub(crate) mod meta;
pub(crate) mod replays;
