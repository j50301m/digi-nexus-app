//! BT5-008 Gaossmon（ガオスモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Virus.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [Your Turn] Your other [Gaossmon] all get +3000 DP.
//!         [Opponent's Turn] Your opponent can't reduce digivolution costs.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1286, Q1287.

use crate::card_query::catalog::bt5_008 as query;
use crate::cards::prelude::*;

fn is_gaossmon(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_1)
}
pub static CARD: CardDef = CardDef {
    number: "BT5-008",
    name: "ガオスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::REPTILE],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourOtherMatching(is_gaossmon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        lock: RuleLock::OpponentDigivolveCostReduction,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn buffs_other_gaossmon_not_self() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["BT5-008"]));
        g.players[0].battle.push(inst(2, &["BT5-008"]));
        g.players[0].battle.push(inst(3, &["T-OTHER"]));
        // iid 1 gets +3000 from iid 2 (NOT itself) → 5000; same for 2; the non-Gaossmon is untouched.
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 3), 2000);
    }

    #[test]
    fn lone_gaossmon_does_not_buff_itself() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT5-008"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "YourOther excludes the source"
        );
    }

    // box2: with Gaossmon on p0's field on P1's turn, p1's digivolve-cost discount is suppressed.
    static DISC3: CardDef = CardDef {
        number: "T-DISC3",
        name: "Discount3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve_cost_mods: &[DigivolveCostMod {
            subject: DigivolveCostSubject::Digimon,
            origin: None,
            active_at: ActiveAt::Top,
            turn: TurnScope::YourTurn,
            delta: 2,
            applies: |_| true,
        }],
        ..CardDef::EMPTY
    };
    static UP4: CardDef = CardDef {
        number: "T-UP4",
        name: "Up4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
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
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn lock_suppresses_opponents_reduction_on_their_turn() {
        let reg = Registry::new(vec![&CARD, &DISC3, &UP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -10; // p0-signed: 10 on p1's side
        g.players[0].battle.push(inst(1, &["BT5-008"])); // Gaossmon: lock live on p1's turn
        g.players[1].battle.push(inst(10, &["T-DISC3"]));
        g.players[1].hand = vec!["T-UP4".into()];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10
            }),
            StepResult::Idle
        );
        // Full printed 3 paid (the -2 discount was locked): -10 → -7. Discounted would be -9.
        assert_eq!(e.committed().memory, -7);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 (the beneficiary, a SEPARATE Gaossmon copy from the source at iid 2) to consult its
    /// modifiers — the persistent contributes +3000 (proven via `effective_dp` above), so the
    /// fold lands a `MOD\tBT5-008` record.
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
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT5-008"])); // beneficiary
        g.players[0].battle.push(inst(2, &["BT5-008"])); // source, stays alive
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +3000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
