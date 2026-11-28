//! [Kotenken]（コウテンケン） Token — created by EX12-034 Erlangmon:
//!   "[On Play] [When Digivolving] You may play 1 [Kotenken] Token. (Digimon/Black/9000 DP/＜Blocker＞)"
//! Digimon / Black / DP 9000 / ＜Blocker＞. No level, no play cost, no effect boxes beyond the
//! printed keyword.
//!
//! §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the field,
//! and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken` (registry
//! key "EX12-Kotenken"); it is NOT a deck-legal card. ＜Blocker＞ (§16-1) is an engine-fixed printed
//! `Property` icon. (EX7-VoleeZerdrucken shape.)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX12-Kotenken",
    name: "コウテンケン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    dp: CardNumber::new(9000),
    properties: &[Property::Blocker],
    token: true,
    ..CardDef::EMPTY
};
