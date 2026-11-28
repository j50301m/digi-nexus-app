//! Card queries over `cards` + `card_localizations`. Callers usually go
//! through [`crate::traits::CardRepoRef`].

use domain::{CardCore, CardLocalization, PrintIdentity};
use entity::{card_localizations, cards};
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ActiveModelTrait, ActiveValue::NotSet, ActiveValue::Set, ColumnTrait, ConnectionTrait,
    EntityTrait, QueryFilter,
};

use crate::RepoError;

/// Insert/update the language-neutral `cards` row (keyed by `card_number`), returning whether
/// a row for this card exists afterwards.
///
/// **Only the unmarked face may write these columns**, by UPDATE or by INSERT. Every face of a
/// number shares this row, so a face the site tags — or one whose identity could not be read —
/// would otherwise overwrite the card with values Bandai prints only on that face. See
/// `ADR-0006 in docs/architecture.md`.
///
/// **English is canonical** on top of that: only `is_primary` (the `en` crawl) UPDATES an
/// existing row (`form`/`attribute` are localized text and would otherwise mix languages).
/// INSERT stays open to every language — a `--lang ja` run creating rows is existing,
/// deliberate behaviour.
///
/// A `false` return means nothing was written and no row exists: the caller must not go on to
/// write a localization (the `card_localizations` foreign key would reject it).
pub async fn upsert_core(
    conn: &impl ConnectionTrait,
    core: &CardCore,
    is_primary: bool,
    print: PrintIdentity,
) -> Result<bool, RepoError> {
    let row_exists = cards::Entity::find_by_id(core.card_number.clone())
        .one(conn)
        .await?
        .is_some();
    match core_write(print, is_primary, row_exists) {
        CoreWrite::Nothing => return Ok(row_exists),
        CoreWrite::Update => active_model(core)?.update(conn).await?,
        CoreWrite::Insert => active_model(core)?.insert(conn).await?,
    };
    Ok(true)
}

/// What one face may do to the shared `cards` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CoreWrite {
    Insert,
    Update,
    Nothing,
}

/// The write policy for the language-neutral columns, kept apart from the IO so it can be read
/// — and tested — without a database.
///
/// Every face of a number shares one row, so only the face the site leaves untagged may write
/// it: the tagged ones carry values Bandai prints on that face alone. A face whose identity
/// could not be read counts as tagged, so a markup change cannot hand write access back.
/// English is canonical on top of that, but only for overwrites — INSERT stays open to every
/// language, since a `--lang ja` run creating rows is existing, deliberate behaviour.
fn core_write(print: PrintIdentity, is_primary: bool, row_exists: bool) -> CoreWrite {
    if !print.defines_the_card() {
        return CoreWrite::Nothing;
    }
    match (row_exists, is_primary) {
        (false, _) => CoreWrite::Insert,
        (true, true) => CoreWrite::Update,
        (true, false) => CoreWrite::Nothing,
    }
}

fn active_model(core: &CardCore) -> Result<cards::ActiveModel, RepoError> {
    Ok(cards::ActiveModel {
        card_number: Set(core.card_number.clone()),
        colors: Set(serde_json::to_value(
            core.colors.iter().map(|c| c.as_str()).collect::<Vec<_>>(),
        )?),
        card_type: Set(core.card_type.as_str().to_string()),
        level: Set(core.level),
        dp: Set(core.dp),
        play_cost: Set(core.play_cost),
        attribute: Set(core.attribute.clone()),
        form: Set(core.form.clone()),
        digivolve_requirements: Set(serde_json::to_value(&core.digivolve_requirements)?),
    })
}

/// Upsert a per-language, per-art localization (keyed by
/// `(card_number, language, parallel_id)`). `image_path == None` does not
/// overwrite an existing path (e.g. when a run is `--skip-images`).
pub async fn upsert_localization(
    conn: &impl ConnectionTrait,
    card_number: &str,
    loc: &CardLocalization,
) -> Result<(), RepoError> {
    let mut update_columns = vec![
        card_localizations::Column::Name,
        card_localizations::Column::Effect,
        card_localizations::Column::InheritedEffect,
        card_localizations::Column::SecurityEffect,
        card_localizations::Column::DigiTypes,
        card_localizations::Column::Rarity,
        card_localizations::Column::SourceUrl,
    ];
    if loc.image_path.is_some() {
        update_columns.push(card_localizations::Column::ImagePath);
    }

    let am = card_localizations::ActiveModel {
        id: NotSet,
        card_number: Set(card_number.to_string()),
        language: Set(loc.language.clone()),
        parallel_id: Set(loc.parallel_id),
        name: Set(loc.name.clone()),
        effect: Set(loc.effect.clone()),
        inherited_effect: Set(loc.inherited_effect.clone()),
        security_effect: Set(loc.security_effect.clone()),
        digi_types: Set(serde_json::to_value(&loc.digi_types)?),
        rarity: Set(loc.rarity.clone()),
        image_path: Set(loc.image_path.clone()),
        source_url: Set(loc.source_url.clone()),
    };
    card_localizations::Entity::insert(am)
        .on_conflict(
            OnConflict::columns([
                card_localizations::Column::CardNumber,
                card_localizations::Column::Language,
                card_localizations::Column::ParallelId,
            ])
            .update_columns(update_columns)
            .to_owned(),
        )
        .exec(conn)
        .await?;
    Ok(())
}

/// All cards together with their localizations (for reindexing).
pub async fn list_all_with_localizations(
    conn: &impl ConnectionTrait,
) -> Result<Vec<(cards::Model, Vec<card_localizations::Model>)>, RepoError> {
    cards::Entity::find()
        .find_with_related(card_localizations::Entity)
        .all(conn)
        .await
        .map_err(RepoError::from)
}

/// A card (by number) together with all its localizations (all languages,
/// all alt-art prints).
pub async fn find_with_localizations(
    conn: &impl ConnectionTrait,
    card_number: &str,
) -> Result<Option<(cards::Model, Vec<card_localizations::Model>)>, RepoError> {
    let mut rows = cards::Entity::find()
        .filter(cards::Column::CardNumber.eq(card_number))
        .find_with_related(card_localizations::Entity)
        .all(conn)
        .await?;
    Ok(rows.pop())
}

/// Many cards (by number) together with their localizations, in one
/// `WHERE card_number IN (…)` query — for enriching a board's visible cards in
/// a single round-trip. An empty input short-circuits (no query).
/// Returned order is unspecified; callers key by `card_number`.
pub async fn find_many_with_localizations(
    conn: &impl ConnectionTrait,
    card_numbers: &[String],
) -> Result<Vec<(cards::Model, Vec<card_localizations::Model>)>, RepoError> {
    if card_numbers.is_empty() {
        return Ok(Vec::new());
    }
    cards::Entity::find()
        .filter(cards::Column::CardNumber.is_in(card_numbers.iter().cloned()))
        .find_with_related(card_localizations::Entity)
        .all(conn)
        .await
        .map_err(RepoError::from)
}

#[cfg(test)]
mod tests {
    use super::{CoreWrite, core_write};
    use domain::PrintIdentity;

    /// Every combination, enumerated by the test rather than hand-picked, so a case cannot be
    /// forgotten. The invariant under all of them: a face the site tags, and a face whose
    /// identity could not be read, write nothing at all.
    #[test]
    fn only_the_unmarked_face_may_write_the_neutral_columns() {
        let not_unmarked = [
            PrintIdentity::Unknown,
            PrintIdentity::Tagged(1),
            PrintIdentity::Tagged(2),
            PrintIdentity::Tagged(0),
        ];
        for print in not_unmarked {
            for is_primary in [true, false] {
                for row_exists in [true, false] {
                    assert_eq!(
                        core_write(print, is_primary, row_exists),
                        CoreWrite::Nothing,
                        "{print:?} (primary={is_primary}, row_exists={row_exists}) must not \
                         write — not by UPDATE and not by INSERT into a missing row"
                    );
                }
            }
        }
    }

    /// What the unmarked face does, including the rule that predates this gate: English is
    /// canonical for overwrites, while INSERT stays open to every language.
    #[test]
    fn the_unmarked_face_updates_only_in_english_but_inserts_in_any_language() {
        let unmarked = PrintIdentity::Unmarked;
        assert_eq!(core_write(unmarked, true, true), CoreWrite::Update);
        assert_eq!(core_write(unmarked, false, true), CoreWrite::Nothing);
        assert_eq!(core_write(unmarked, true, false), CoreWrite::Insert);
        assert_eq!(
            core_write(unmarked, false, false),
            CoreWrite::Insert,
            "a --lang ja run creating rows is existing behaviour this gate must not break"
        );
    }
}
