//! [KoHagurumon]（コハグルモン） Token — Black Digimon Token, no level, DP 1000, ＜Blocker＞＜Decoy (Black)＞,
//!   "[Your Turn] This Digimon can't attack." Created on the field by BT16-052 Hagurumon (X Antibody)
//!   ("[When Digivolving] You may play 1 [KoHagurumon] Token.").

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT16-KoHagurumon",
    name: "コハグルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    dp: CardNumber::new(1000),
    token: true,
    properties: &[
        Property::Blocker,
        Property::Decoy {
            colors: &[Color::Black],
            traits: &[],
        },
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::RecipientConditional {
            condition: |_| true,
            grants: &[NonKeywordModifier::Restrict(Restriction::Attack)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The token has ＜Blocker＞ and, on its controller's turn, the ＜can't attack＞ restriction.
    #[test]
    fn token_blocker_and_cant_attack_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0; // the token owner's turn
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT16-KoHagurumon"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "token has ＜Blocker＞"
        );
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "[Your Turn] the token can't attack"
        );
    }

    // On the OPPONENT's turn the ＜can't attack＞ restriction is not active (it's a [Your Turn] clause).
    #[test]
    fn cant_attack_inactive_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (token belongs to p0)
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT16-KoHagurumon"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the [Your Turn] can't-attack restriction is off on the opponent's turn"
        );
    }
}
