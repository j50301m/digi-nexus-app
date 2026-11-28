//! ST22-TOKEN02 Uka no Mitama（宇迦之御魂） — Yellow Digimon Token, no level, DP 9000.
//! Effect: ■This card can be used as an [Uka no Mitama] token.■Tokens can't be put in decks or
//!         Digi-Egg decks.■Tokens can't digivolve.■Cards can't be placed under tokens.■When a
//!         token would leave the field, it's removed from the game.
//!         ＜Rush＞ (This Digimon can attack the turn it was played.)
//!
//! Data erratum (spec 資料勘誤): the EN oracle's trailing "[Link Effect] 6" is crawler noise —
//! the ja card has only ≪速攻≫ — so no link box is authored. W2 §4-21: a token —
//! `token: true` (leaves the GAME, not the trash; never a deck/digivolution/link card; no
//! printed level). No in-pool summoner (a BT-range card) — authored as a pure data file per
//! the spec, only the printed ＜Rush＞ icon.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST22-TOKEN02",
    name: "宇迦之御魂",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    dp: CardNumber::new(9000),
    token: true,
    properties: &[Property::Rush],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Registry shape: a no-level 9000-DP token whose printed ＜Rush＞ icon reads through the
    // one `has_keyword` (so the summoning-sickness attack gate honours it).
    #[test]
    fn token_is_registered_with_rush() {
        let def = crate::cards::card("ST22-TOKEN02").expect("registered");
        assert!(def.token, "§4-21 token");
        assert!(!(def.level).exists());
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["ST22-TOKEN02".to_string()]));
        assert_eq!(effective_dp(&g, &reg, 1), 9000);
        assert!(has_keyword(&g, &reg, 1, Property::Rush));
    }
}
