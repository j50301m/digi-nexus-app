//! BT5-069 BlackWarGreymon（ブラックウォーグレイモン） — Black Digimon, Lv.6, DP 12000, play cost 11, Mega, [Dragonkin],
//! Virus.
//! Digivolve: Black Lv.5: Cost 4.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//! Inherited: (none)
//! Security: (none)
//!
//! Pure double-keyword vanilla — `Property::SecurityAttack(1)` + `Property::Reboot`, no run logic.
//!
//! DATA FIX: the `storage/cards.jsonl` dump has `dp: null` (scraper error); the official card /
//! dtcg oracle is DP 12000 — authored as such.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-069",
    name: "ブラックウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::SecurityAttack(1), Property::Reboot],
    ..CardDef::EMPTY
};
