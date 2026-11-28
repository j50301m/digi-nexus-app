//! [Hinukamuy]（ヒヌカムイ） Token — White Digimon Token, DP 6000, created by BT23-057 Gankoomon
//!   ("[On Play] [When Digivolving] You may play 1 [Hinukamuy] Token.
//!    (Digimon/White/6000 DP/＜Alliance＞＜Reboot＞＜Blocker＞)").
//! Keywords: ＜Alliance＞ ＜Reboot＞ ＜Blocker＞.
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the
//! field, and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken`
//! (registry key "BT23-Hinukamuy"); it is NOT a deck-legal card. Tokens have no printed level.
//!
//! - ＜Alliance＞ (§16-24) / ＜Reboot＞ / ＜Blocker＞: printed `Property`s (engine-fixed icons).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT23-Hinukamuy",
    name: "ヒヌカムイ",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    dp: CardNumber::new(6000),
    token: true,
    properties: &[Property::Alliance, Property::Reboot, Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_has_printed_keywords() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT23-Hinukamuy".to_string()]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "＜Alliance＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "＜Reboot＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Blocker＞"
        );
        assert!(CARD.token, "is a token (§4-21)");
        assert!(CARD.colors == [Color::White] && CARD.dp == 6000);
    }
}
