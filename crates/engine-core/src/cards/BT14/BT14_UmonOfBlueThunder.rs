//! [Umon of Blue Thunder]（蒼雷のウモン） Token — Yellow Digimon Token, no level, DP 6000, ＜Blocker＞.
//! Created on the field by BT14-018 Goldramon ("[On Play][When Digivolving] … Play 1 [Umon of Blue
//! Thunder] (Digimon/Yellow/6000 DP/＜Blocker＞) Token.").
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the
//! field, and can't be a deck/digivolution/link card. Created by `Op::CreateToken` (registry key
//! "BT14-UmonOfBlueThunder"); NOT a deck-legal card. Q2386: tokens have no play cost / level. ＜Blocker＞
//! is a printed `Property` (§16-5).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-UmonOfBlueThunder",
    name: "蒼雷のウモン",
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn token_has_blocker_and_no_level_or_cost() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(inst(1, &["BT14-UmonOfBlueThunder"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
        assert!(CARD.token, "is a token (§4-21)");
        assert!(!(CARD.level).exists());
        assert!(!(CARD.play_cost).exists());
    }
}
