//! [Diaboromon]（ディアボロモン） Token — White Digimon Token, Lv.6 Mega, DP 3000, memory cost 14,
//! [Unidentified], Unknown attribute. Created by BT2-082 Diaboromon ("[When Attacking]
//! You may play 1 [Diaboromon] Token without paying its memory cost").
//! Effect: (none)
//!
//! §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the
//! field, and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken`
//! (registry key "BT2-Diaboromon-Token"); it is NOT a deck-legal card. (`form` is not modelled
//! in `CardDef` — display-only; the stats that matter for the rules — Lv.6 / DP 3000 / colour /
//! type — are authored.)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-Diaboromon-Token",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    level: CardNumber::new(6),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(14),
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    token: true,
    ..CardDef::EMPTY
};
