//! [Pipe Fox]（管狐） Token — Yellow Digimon Token, no level, DP 6000, ＜Blocker＞. Created by
//! BT19-040 Sakuyamon ("[Your Turn][Once Per Turn] When you use Option cards with a use cost
//! of 2 or more, play 1 [Pipe Fox] Token. (Digimon/yellow/6000 DP/＜Blocker＞)").
//!
//! §4-21 token: `token: true`, so it leaves the GAME (not the trash) when it leaves the field,
//! and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken`
//! (registry key "BT19-PipeFox"); it is NOT a deck-legal card and has no printed level.
//! ＜Blocker＞ (§16-5) is a printed [`Property`].

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT19-PipeFox",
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

    #[test]
    fn pipe_fox_is_a_6000_blocker_token() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT19-PipeFox".to_string()]));
        assert!(CARD.token, "token leaves the game, not the trash");
        assert_eq!(CARD.dp, 6000);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }
}
