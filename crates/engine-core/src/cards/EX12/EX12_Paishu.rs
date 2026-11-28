//! [Paishu]（パイシュー） Token — created by EX12-057 Takutoumon:
//!   "… You may play 1 [Paishu] Token. (Digimon/Yellow/6000 DP/＜Blocker＞ ＜Guard＞ (When any of
//!   your other Digimon would leave the battle area by your opponent's effects, by deleting this
//!   Digimon, they don't leave.))"
//! Digimon / Yellow / DP 6000 / ＜Blocker＞ ＜Guard＞. No effect boxes beyond the two printed
//! keywords.
//!
//! §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the field,
//! and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken` (registry
//! key "EX12-Paishu"); NOT a deck-legal card. ＜Blocker＞ (§16-5) is the engine-fixed printed icon;
//! ＜Guard＞ is the NEW-2 sacrifice-to-prevent-leave keyword, engine-fixed by
//! `Sim::guard_prevent_leave`. Q6857: played at `[Counter]` timing it can block the ongoing attack
//! (tokens are played unsuspended and blocking has no sickness gate).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX12-Paishu",
    name: "パイシュー",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    dp: CardNumber::new(6000),
    properties: &[Property::Blocker, Property::Guard],
    token: true,
    ..CardDef::EMPTY
};
