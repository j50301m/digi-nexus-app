//! [Amon of Crimson Flame]（紅炎のアモン） Token — Red Digimon Token, no level, DP 6000, ＜Rush＞.
//! Created on the field by BT14-018 Goldramon ("[On Play][When Digivolving] Play 1 [Amon of Crimson
//! Flame] (Digimon/Red/6000 DP/＜Rush＞) Token …").
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the
//! field, and can't be a deck/digivolution/link card. Created by `Op::CreateToken` (registry key
//! "BT14-AmonOfCrimsonFlame"); NOT a deck-legal card. Q2386: tokens have no play cost / level, so
//! they can't be targeted by "play cost X or less" / "level X or higher/lower" effects (the
//! engine's `None` level/cost on the def + the `token` flag give exactly that). ＜Rush＞ is a
//! printed `Property` (§16-15).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT14-AmonOfCrimsonFlame",
    name: "紅炎のアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    dp: CardNumber::new(6000),
    token: true,
    properties: &[Property::Rush],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn token_has_rush_and_no_level_or_cost() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(inst(1, &["BT14-AmonOfCrimsonFlame"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "printed ＜Rush＞"
        );
        assert!(CARD.token, "is a token (§4-21)");
        assert!(!(CARD.level).exists());
        assert!(!(CARD.play_cost).exists());
    }
}
