//! `card_localizations` — per-language, per-art text/image for a card.
//! Identity is `(card_number, language, parallel_id)`.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "card_localizations")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(indexed)]
    pub card_number: String,
    /// BCP-47 code: `en` / `ja` / `zh-Hant` / `zh-Hans`.
    pub language: String,
    /// Alt-art index **within this language**; `0` for the base print.
    pub parallel_id: i32,
    pub name: String,
    #[sea_orm(column_type = "Text", nullable)]
    pub effect: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub inherited_effect: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub security_effect: Option<String>,
    /// JSON array of localized trait strings, e.g. `["Flame"]`.
    pub digi_types: Json,
    /// Rarity is per-print (alt-arts can differ), not language-specific.
    pub rarity: Option<String>,
    pub image_path: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::cards::Entity",
        from = "Column::CardNumber",
        to = "super::cards::Column::CardNumber",
        on_delete = "Cascade"
    )]
    Card,
}

impl Related<super::cards::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Card.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
