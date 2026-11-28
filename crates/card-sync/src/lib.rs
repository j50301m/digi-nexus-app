//! card-sync: crawl official Digimon card sites into Postgres.
//!
//! Scope: English official site (`world.digimoncard.com`) only,
//! but the data model is multilingual from day one.

pub mod cn_api;
pub mod cupid;
pub mod disagreement;
pub mod errata;
pub mod fetch;
pub mod image;
pub mod parser;
pub mod print_override;
pub mod site;
pub mod sync;
