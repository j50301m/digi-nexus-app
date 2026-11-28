//! BT9-011 Growlmon (X Antibody)（グラウモンX抗体） — Red Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Dark Dragon]/[X Antibody], Virus.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Growlmon]
//! Inherited: [Your Turn] Add 1000 to the maximum DP you can choose with DP-based deletion effects.
//! Security: (none)
//! Q1801/Q1802: multiple maximum increases stack; live-DP references do not increase.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-011",
    name: "グラウモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("グラウモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON, crate::TypeTrait::X_ANTIBODY],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 1000,
                scope: DpDeletionCapScope::YourEffects,
            }],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GROWLMON: CardDef = CardDef {
        number: "T-GROWL",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M1 PROVIDER: buried as a digivolution card, on the controller's turn → +1000 cap bonus.
    #[test]
    fn provider_grants_cap_bonus_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &GROWLMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT9-011", "T-GROWL"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.iter().any(|m| matches!(
                m,
                Modifier::DpDeletionCapBonus {
                    amount: 1000,
                    scope: DpDeletionCapScope::YourEffects
                }
            )),
            "buried Growlmon X grants +1000 on the controller's turn"
        );
        g.turn = 1;
        let mods_opp = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods_opp
                .iter()
                .any(|m| matches!(m, Modifier::DpDeletionCapBonus { .. })),
            "[Your Turn] only — nothing on the opponent's turn"
        );
    }

    // The special line digivolves from a [Growlmon] for 0.
    #[test]
    fn special_line_digivolves_from_growlmon_for_zero() {
        let reg = Registry::new(vec![&CARD, &GROWLMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GROWL"]));
        g.players[0].hand = vec!["BT9-011".into()];
        g.players[0].deck = vec!["T-GROWL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5, "[Digivolve] 0 from [Growlmon] — no cost");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT9-011")
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes the DP-deletion cap
    /// bonus (proven via `collect_modifiers` above), so the fold lands a `MOD\tBT9-011` record.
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
        let reg = Registry::new(vec![&CARD, &GROWLMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT9-011", "T-GROWL"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .iter()
                .any(|m| matches!(
                    m,
                    Modifier::DpDeletionCapBonus {
                        amount: 1000,
                        scope: DpDeletionCapScope::YourEffects
                    }
                ))
        ); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
