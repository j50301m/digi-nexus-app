//! What a comparison string LOOKS LIKE in the four UI languages.
//!
//! The engine compares a card's name, a trait and a 記述 token on the Japanese printed string
//! (ADR-0015), so the string a `DigivolveReq` or an `XrosMaterialSpec` holds is an identifier to
//! three of the four languages. Printing it into a pick label handed them a word their own cards
//! are not printed with. [`display_name_for`] is the one place that turns the identifier into
//! that language's wording.
//!
//! Two tables, one question. [`generated`] is written by `tools/gen-display-names.py` out of
//! `storage/cards.jsonl`; [`residue`] is the handful of keys the corpus cannot answer, written by
//! hand with the face each cell was read off. `cards::guard` holds both to the corpus and holds the
//! generated half to what the generator produces today.
//!
//! One name can have two official spellings in a language (ドルルモン is 多魯路獸 on BT19-033 and
//! 多路路獸 on BT10-034), and a row holds one. The label prints the spelling on the card the
//! player is looking at: the generator also writes a per-card override for every referencing
//! site whose own face prints the other spelling, and the lookup takes the REFERRING card first.

mod generated;
mod residue;

/// The four cells of `key`, or `None` when neither table carries it.
fn row(key: &str) -> Option<&'static [&'static str; 4]> {
    if let Ok(at) = generated::GENERATED.binary_search_by(|(known, _)| (*known).cmp(key)) {
        return generated::GENERATED.get(at).map(|(_, cells)| cells);
    }
    residue::RESIDUE
        .iter()
        .find(|(known, _)| *known == key)
        .map(|(_, cells)| cells)
}

/// The cells of `key` as `referrer`'s own face prints them, when that card prints another
/// official spelling than the row does.
fn override_row(referrer: &str, key: &str) -> Option<&'static [&'static str; 4]> {
    generated::OVERRIDES
        .binary_search_by(|(card, known, _)| (*card, *known).cmp(&(referrer, key)))
        .ok()
        .and_then(|at| generated::OVERRIDES.get(at))
        .map(|(_, _, cells)| cells)
}

/// `key` as language `language` writes it (0 en, 1 ja, 2 zh-Hant, 3 zh-Hans).
///
/// An absent key falls back to the KEY ITSELF, which is official printed text either way — the
/// Japanese a card is named with, or a trait is written with. Never a card number (a name
/// fragment and a trait have none) and never a panic. The guards keep every shipped card off this
/// path; what reaches it is a synthetic test card.
pub(crate) fn display_name(key: &str, language: usize) -> &str {
    row(key)
        .and_then(|cells| cells.get(language).copied())
        .unwrap_or(key)
}

/// `key` as language `language` writes it on `referrer`'s face — the card whose requirement,
/// DigiXros slot, ＜Partition＞ slot or self-naming line prints the key. Its own spelling first
/// ([`generated::OVERRIDES`]), then the pool's ([`display_name`]).
pub(crate) fn display_name_for(referrer: &str, key: &'static str, language: usize) -> &'static str {
    override_row(referrer, key)
        .and_then(|cells| cells.get(language).copied())
        .unwrap_or_else(|| display_name(key, language))
}

/// Every row both tables carry, for the guards that audit them. Generated first, then residue —
/// the order the lookup consults them in.
#[cfg(test)]
pub(crate) fn rows() -> impl Iterator<Item = (&'static str, &'static [&'static str; 4])> {
    generated::GENERATED
        .iter()
        .chain(residue::RESIDUE)
        .map(|(key, cells)| (*key, cells))
}

/// The per-card rows, for the guards that hold each one to the referring card's face.
#[cfg(test)]
pub(crate) fn override_rows()
-> impl Iterator<Item = (&'static str, &'static str, &'static [&'static str; 4])> {
    generated::OVERRIDES
        .iter()
        .map(|(card, key, cells)| (*card, *key, cells))
}

/// The hand-written rows alone, for the guard that asks whether each one is still a key some
/// card compares.
#[cfg(test)]
pub(crate) fn residue_keys() -> impl Iterator<Item = &'static str> {
    residue::RESIDUE.iter().map(|(key, _)| *key)
}

#[cfg(test)]
pub(crate) fn residue_rows() -> impl Iterator<Item = (&'static str, &'static [&'static str; 4])> {
    residue::RESIDUE.iter().map(|(key, cells)| (*key, cells))
}

/// The referencing sites whose own face prints no official spelling of the key, each with the
/// reason — for the guard that holds every other site's cell to the referring face.
#[cfg(test)]
pub(crate) fn unprinted_sites()
-> impl Iterator<Item = (&'static str, &'static str, &'static str, &'static str)> {
    residue::UNPRINTED_SITES.iter().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_the_tables_do_not_carry_is_printed_as_itself() {
        assert_eq!(display_name("ノーサッチモン", 0), "ノーサッチモン");
        assert_eq!(display_name("ノーサッチモン", 2), "ノーサッチモン");
        assert_eq!(
            display_name_for("BT1-001", "ノーサッチモン", 2),
            "ノーサッチモン"
        );
    }

    #[test]
    fn a_language_index_past_the_four_cells_falls_back_to_the_key() {
        assert_eq!(display_name("ガルルモン", 4), "ガルルモン");
        assert_eq!(display_name_for("BT10-013", "ドルルモン", 4), "ドルルモン");
    }

    #[test]
    fn a_referring_card_reads_its_own_spelling_and_another_reads_the_pools() {
        // BT10-013's zh-Hant face writes 「多路路獸」; BT19-033's writes 「多魯路獸」, the row.
        assert_eq!(display_name_for("BT10-013", "ドルルモン", 2), "多路路獸");
        assert_eq!(display_name_for("BT19-033", "ドルルモン", 2), "多魯路獸");
        // The other three cells of an override row are the row's own.
        assert_eq!(display_name_for("BT10-013", "ドルルモン", 0), "Dorulumon");
        assert_eq!(display_name_for("BT10-013", "ドルルモン", 3), "多鲁路兽");
        // An override is per card AND per key: the same card's other keys read the row.
        assert_eq!(
            display_name_for("BT10-013", "シャウトモン", 2),
            display_name("シャウトモン", 2)
        );
    }

    #[test]
    fn the_generated_table_is_sorted_so_the_bisect_finds_every_row() {
        let mut previous: Option<&str> = None;
        for (key, _) in generated::GENERATED {
            assert!(
                previous.is_none_or(|last| last < *key),
                "{key} does not follow {previous:?}"
            );
            previous = Some(key);
        }
        for (key, cells) in rows() {
            assert_eq!(
                row(key).map(|found| found[0]),
                Some(cells[0]),
                "{key} is not reachable through the lookup"
            );
        }
        let mut previous: Option<(&str, &str)> = None;
        for (card, key, cells) in override_rows() {
            assert!(
                previous.is_none_or(|last| last < (card, key)),
                "({card}, {key}) does not follow {previous:?}"
            );
            previous = Some((card, key));
            assert_eq!(
                override_row(card, key).map(|found| found[0]),
                Some(cells[0]),
                "({card}, {key}) is not reachable through the lookup"
            );
        }
    }

    #[test]
    fn the_two_tables_never_answer_the_same_key() {
        for (key, _) in residue::RESIDUE {
            assert!(
                generated::GENERATED
                    .binary_search_by(|(known, _)| (*known).cmp(key))
                    .is_err(),
                "{key} is in both tables — the generated row would win and the hand-written one \
                 would never be read"
            );
        }
    }

    #[test]
    fn an_override_only_ever_respells_a_key_a_row_carries() {
        for (card, key, _) in override_rows() {
            assert!(
                row(key).is_some(),
                "({card}, {key}) overrides a key no row carries — there is nothing to respell"
            );
        }
    }
}
