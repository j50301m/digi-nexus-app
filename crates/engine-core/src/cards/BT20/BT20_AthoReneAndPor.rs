//! [Atho, René & Por]（アト＆ルネ＆ポル） Token — White Digimon Token, DP 6000, created by BT20-017 Jesmon
//!   ("[On Play] [When Digivolving] You may play 1 [Atho, René & Por] Token.").
//! Keywords: ＜Reboot＞ ＜Blocker＞ ＜Decoy (Red)/(Black)＞.
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the field,
//! and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken` (registry key
//! "BT20-AthoReneAndPor"); it is NOT a deck-legal card. Tokens have no printed level.
//!
//! - ＜Reboot＞ / ＜Blocker＞: printed `Property`s (engine-fixed icons).
//! - ＜Decoy (Red)/(Black)＞ (§16-18): `Property::Decoy { colors: &[Red, Black] }` — a friendly Digimon
//!   whose top card is red OR black is protected by sacrificing this token (`decoy_prevent_leave`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT20-AthoReneAndPor",
    name: "アト＆ルネ＆ポル",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    dp: CardNumber::new(6000),
    token: true,
    properties: &[
        Property::Reboot,
        Property::Blocker,
        Property::Decoy {
            colors: &[Color::Red, Color::Black],
            traits: &[],
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn token_has_printed_keywords() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT20-AthoReneAndPor"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "＜Reboot＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Blocker＞"
        );
        assert!(CARD.token, "is a token (§4-21)");
        assert!(
            CARD.properties
                .iter()
                .any(|p| matches!(p, Property::Decoy { colors, .. } if colors.contains(&Color::Red) && colors.contains(&Color::Black))),
            "＜Decoy (Red)/(Black)＞"
        );
    }
}
