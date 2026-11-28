//! ST22-TOKEN01 Pipe Fox（管狐） — Yellow Digimon Token, no level, DP 6000.
//! Effect: ■This card can be used as a [Pipe Fox] token.■Tokens can't be put in decks or
//!         Digi-Egg decks.■Tokens can't digivolve.■Cards can't be placed under tokens.■When a
//!         token would leave the field, it's removed from the game.
//!         ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the
//! field, and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken`
//! (registry key "ST22-TOKEN01"); NOT deck-legal. Tokens have no printed level. The summoner
//! (a Sakuyamon-line BT card) is outside the ST22 pool — pure data file (spec 備註), only the
//! printed ＜Blocker＞ icon.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST22-TOKEN01",
    name: "管狐",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    dp: CardNumber::new(6000),
    token: true,
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Registry shape: the build-scanned token is registered under "ST22-TOKEN01" as a no-level
    // 6000-DP token whose printed ＜Blocker＞ icon reads through the one `has_keyword`.
    #[test]
    fn token_is_registered_with_blocker() {
        let def = crate::cards::card("ST22-TOKEN01").expect("registered");
        assert!(def.token, "§4-21 token");
        assert!(!(def.level).exists());
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["ST22-TOKEN01".to_string()]));
        assert_eq!(effective_dp(&g, &reg, 1), 6000);
        assert!(has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
