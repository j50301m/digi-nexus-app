//! `cards` — language-neutral attributes of a card.
//! Identity is `card_number` (primary key). Alt-art (parallel) prints are not
//! separate cards; they live in `card_localizations`.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "cards")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub card_number: String,
    /// JSON array of color codes, e.g. `["red","blue"]`.
    pub colors: Json,
    pub card_type: String,
    pub level: Option<i32>,
    pub dp: Option<i32>,
    pub play_cost: Option<i32>,
    pub attribute: Option<String>,
    pub form: Option<String>,
    /// JSON array of `{colors, level, cost}`.
    pub digivolve_requirements: Json,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::card_localizations::Entity")]
    Localizations,
}

impl Related<super::card_localizations::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Localizations.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
