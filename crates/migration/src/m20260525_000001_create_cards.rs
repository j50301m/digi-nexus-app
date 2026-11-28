use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// `cards` — language-neutral attributes; identity is `card_number` (PK).
/// Alt-art (parallel) prints live in `card_localizations`, not here.
#[derive(DeriveIden)]
enum Cards {
    Table,
    CardNumber,
    Colors,
    CardType,
    Level,
    Dp,
    PlayCost,
    Attribute,
    Form,
    DigivolveRequirements,
}

/// `card_localizations` — per-language, per-art text/image for a card.
/// Identity is `(card_number, language, parallel_id)`.
#[derive(DeriveIden)]
enum CardLocalizations {
    Table,
    Id,
    CardNumber,
    Language,
    ParallelId,
    Name,
    Effect,
    InheritedEffect,
    SecurityEffect,
    DigiTypes,
    Rarity,
    ImagePath,
    SourceUrl,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Cards::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Cards::CardNumber)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Cards::Colors).json_binary().not_null())
                    .col(ColumnDef::new(Cards::CardType).string().not_null())
                    .col(ColumnDef::new(Cards::Level).integer().null())
                    .col(ColumnDef::new(Cards::Dp).integer().null())
                    .col(ColumnDef::new(Cards::PlayCost).integer().null())
                    .col(ColumnDef::new(Cards::Attribute).string().null())
                    .col(ColumnDef::new(Cards::Form).string().null())
                    .col(
                        ColumnDef::new(Cards::DigivolveRequirements)
                            .json_binary()
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(CardLocalizations::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(CardLocalizations::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(CardLocalizations::CardNumber)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(CardLocalizations::Language)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(CardLocalizations::ParallelId)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .col(ColumnDef::new(CardLocalizations::Name).string().not_null())
                    .col(ColumnDef::new(CardLocalizations::Effect).text().null())
                    .col(
                        ColumnDef::new(CardLocalizations::InheritedEffect)
                            .text()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(CardLocalizations::SecurityEffect)
                            .text()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(CardLocalizations::DigiTypes)
                            .json_binary()
                            .not_null(),
                    )
                    .col(ColumnDef::new(CardLocalizations::Rarity).string().null())
                    .col(ColumnDef::new(CardLocalizations::ImagePath).string().null())
                    .col(ColumnDef::new(CardLocalizations::SourceUrl).string().null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_localizations_card")
                            .from(CardLocalizations::Table, CardLocalizations::CardNumber)
                            .to(Cards::Table, Cards::CardNumber)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_localizations_card_lang_parallel")
                    .table(CardLocalizations::Table)
                    .col(CardLocalizations::CardNumber)
                    .col(CardLocalizations::Language)
                    .col(CardLocalizations::ParallelId)
                    .unique()
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(CardLocalizations::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Cards::Table).to_owned())
            .await?;
        Ok(())
    }
}
