//! BT8-018 Marsmon（マルスモン） — Red Digimon, Lv.6, DP 11000, play cost 12, Mega, [Shaman]/[Olympos XII], Vaccine.
//! Digivolve: Red Lv.5: Cost 3.
//! Effect: [Your Turn] This Digimon can also attack your opponent's unsuspended Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT8-018",
    name: "マルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::OLYMPOS_XII],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An UNSUSPENDED opponent Digimon (normally an illegal §11-2-7-1 target).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn]: Marsmon (11000) may attack an UNSUSPENDED 4000 opponent Digimon and deletes it.
    #[test]
    fn attacks_unsuspended_opponent_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT8-018"], false)); // 11000
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // UNSUSPENDED 4000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the unsuspended foe was attacked and deleted (Marsmon's [Your Turn] permission)"
        );
    }

    // The permission is [Your Turn] — on the opponent's turn the modifier is off (the grant only
    // matters during the controller's own attacks anyway, but assert the gate so a TurnScope slip is
    // caught).
    #[test]
    fn permission_is_your_turn_only() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT8-018"], false));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "the permission is live on your turn"
        );
        g.turn = 1; // opponent's turn
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
            "the permission lapses on the opponent's turn ([Your Turn] gate)"
        );
    }
}
