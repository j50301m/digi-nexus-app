//! BT4-004 Budmon（バドモン） — Green Digi-Egg, Lv.2, In-Training, [Vegetation].
//! Effect: [Your Turn] While this Digimon has ＜Digi-Burst＞, it gets +1000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1151.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-004",
    name: "バドモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::VEGETATION],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| pctx.this_card().is_some_and(|d| has_digiburst(&d)),
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A host carrying ＜Digi-Burst 2＞ (the detected icon).
    static BURSTER: CardDef = CardDef {
        number: "T-BURST",
        name: "Bursermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::DigiBurst(2)],
        ..CardDef::EMPTY
    };
    // A host WITHOUT ＜Digi-Burst＞.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn buffs_host_with_digi_burst_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &BURSTER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-004", "T-BURST"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "5000 + 1000 (host has ＜Digi-Burst＞, your turn)"
        );
    }

    #[test]
    fn no_buff_without_digi_burst() {
        let reg = Registry::new(vec![&CARD, &BURSTER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-004", "T-PLAIN"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "host has no ＜Digi-Burst＞"
        );
    }

    #[test]
    fn no_buff_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &BURSTER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-004", "T-BURST"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "[Your Turn] effect is inactive on the opponent's turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT4-004` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BURSTER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT4-004", "T-BURST"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
