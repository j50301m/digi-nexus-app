//! BT1-034 Ikkakumon（イッカクモン） — Blue Lv.4 Digimon, DP 5000, play cost 5, Champion, [Sea Beast], Vaccine.
//! Digivolve: Lv.3 Blue, cost 2.
//! Effect: (none)
//! Inherited: [Your Turn] This Digimon can't be blocked by your opponent's Digimon with no
//!            digivolution cards.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-034",
    name: "イッカクモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
    persistent: &[Persistent {
        // [Your Turn] the carrier can't be blocked by no-digivolution-cards opponent Digimon.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(
                Restriction::UnblockableByNoDigivolutionCards,
            )],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 blue attacker carrying Ikkakumon as its digivolution card (the inherited box is live).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The bare Blocker (no digivolution cards) can't block the Ikkakumon-carrier; only the
    // Blocker WITH a digivolution card is offered. (Revert the block-step filter → both offered.)
    #[test]
    fn no_digivolution_blocker_cannot_block() {
        let reg = Registry::new(vec![&CARD, &TOP, &BLOCKER, &EGG, &SEC]);
        let mut g = Game::new();
        g.turn = 0; // the carrier's controller's turn — [Your Turn] active
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT1-034", "T-TOP"])); // attacker, Ikkakumon inherited
        g.players[1].battle.push(inst(20, &["T-BLK"])); // bare Blocker → excluded
        g.players[1].battle.push(inst(21, &["T-EGG", "T-BLK"])); // Blocker w/ a digivolution card
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("block decision").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(
                    options,
                    &vec![21],
                    "only the Blocker with digivolution cards is offered"
                );
            }
            other => panic!("expected the block ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle); // decline the block
    }

    // On the OPPONENT's turn the [Your Turn] restriction is inactive: a bare Blocker can block.
    #[test]
    fn bare_blocker_blocks_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &TOP, &BLOCKER, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // the carrier's OPPONENT's turn — restriction inactive
        g.phase = Phase::Main;
        g.turn_count = 2;
        // p1 attacks; p0's carrier (with Ikkakumon) is a potential bare Blocker target — but the
        // restriction is p0's [Your Turn], so off-turn the attacker faces a normal block window.
        g.players[1].battle.push(inst(1, &["T-TOP"])); // p1 attacker
        g.players[0].battle.push(inst(20, &["BT1-034", "T-BLK"])); // p0 bare Blocker (Ikkakumon under)
        g.players[0].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // p0's bare Blocker (iid 20) is offered normally — Ikkakumon's restriction only binds an
        // ATTACKER on p0's turn, not p0's blockers defending on p1's turn.
        match e.decision().expect("block decision").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert!(options.contains(&20)),
            other => panic!("expected the block ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
    }
}
