//! BT8-107 Pandemonium Flame（パンデモニウムフレイム） — Purple Option, play cost 2.
//! Effect: [Main] You may delete 1 of your Digimon to delete 1 of your opponent's unsuspended Digimon
//!         with a level less than or equal to the deleted Digimon's level.
//! Inherited: (none)
//! Security: [Security] Delete 1 of your opponent's unsuspended Digimon.
//!
//! Whole-card ownership. Boxes:
//! - effect[0] `[Main]` (`ActiveAt::Hand`): "you may delete 1 of yours" is an OPTIONAL COST → a
//!   labeled yes/no gate, then (on yes) a MANDATORY labeled pick of one of YOUR Digimon to delete
//!   (`Op::Delete`). Q1788: this part can be done even when there is NO valid opponent target (you
//!   may still delete your own Digimon). The cap for the opponent half is the DELETED Digimon's
//!   printed level, captured BEFORE the delete (snapshot — the card is still on the field when we
//!   read it). Then "delete 1 of your opponent's UNSUSPENDED Digimon with level ≤ that level" — a
//!   single labeled pick over `opponent_digimon().suspended(false).max_level(cap)` → `Op::Delete`.
//!   No own Digimon (or decline) ⇒ no-op.
//! - effect[1] `[Security]`: "delete 1 of your opponent's UNSUSPENDED Digimon" — a single labeled pick
//!   over `opponent_digimon().suspended(false)` → `Op::Delete` (NO self-delete cost, NO level cap).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_107::OPP_DELETE_PICK;
use crate::decision::prompt::catalog::bt8_107::SEC_DELETE_PICK;
use crate::decision::prompt::catalog::bt8_107::SELF_DELETE_GATE;
use crate::decision::prompt::catalog::bt8_107::SELF_DELETE_PICK;

static MAIN_PANDEMONIUM_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SELF_DELETE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
        prompt: &SELF_DELETE_PICK,
        read: Some(DeletedFactKind::Level),
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let cap_level = paid
            .field_target(0)
            .map_or(CardNumber::ABSENT, |iid| paid.applied().deleted_level(iid));
        {
            // "delete 1 of your opponent's UNSUSPENDED Digimon with level ≤ that level"
            // (Q1788: this half may find no target, and the self-delete still happened).

            if !cap_level.exists() {
                return Ok(Outcome::Nothing);
            };
            let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon()
                    .suspended(false)
                    .max_level(cap_level),
                false,
                &OPP_DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
        }
    }),
});

fn security_delete_unsuspended(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SEC_DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-107",
    name: "パンデモニウムフレイム",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's unsuspended Digimon.",
                "【セキュリティ】アクティブ状態の相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻置為活動狀態的數碼寶貝。",
                "【安防】消灭对方1只处于活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may delete 1 of your Digimon to delete 1 of your opponent's unsuspended Digimon with a level less than or equal to the deleted Digimon's level.",
                "【メイン】自分のデジモン1体を消滅させることで、消滅したデジモンのLv.以下のアクティブ状態の相手のデジモン1体を消滅させる。",
                "【主要】消滅我方1隻數碼寶貝，並消滅對方1隻低於已消滅數碼寶貝Lv且活動狀態的數碼寶貝。",
                "【主要】可消灭我方的1只数码宝贝，并消灭对方1只等级不高于被消灭数码宝贝且处于活跃状态的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_PANDEMONIUM_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete_unsuspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Your Lv.5 Digimon (the self-delete cost; cap = 5).
    static MINE5: CardDef = CardDef {
        number: "T-M5",
        name: "Mine5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // Your Lv.3 Digimon (cap = 3).
    static MINE3: CardDef = CardDef {
        number: "T-M3",
        name: "Mine3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Lv.5 unsuspended Digimon.
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // [Main]: delete your Lv.5 (cost) → may delete an opponent's UNSUSPENDED Lv.5 (level 5 ≤ 5).
    #[test]
    fn main_deletes_self_then_equal_level_unsuspended_opponent() {
        let reg = Registry::new(vec![&CARD, &MINE5, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-M5", false)); // your Lv.5 (the cost)
        g.players[0].hand = vec!["BT8-107".into()];
        g.players[1].battle.push(inst(10, "T-O5", false)); // opp Lv.5 unsuspended → eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // delete own (the cost)
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // delete the opponent
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "own Lv.5 deleted (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Lv.5 deleted (5 ≤ 5)"
        );
    }

    // [Main] level-cap: deleting your Lv.3 (cap 3) does NOT make an opponent Lv.5 eligible.
    #[test]
    fn main_level_cap_excludes_higher_level_opponent() {
        let reg = Registry::new(vec![&CARD, &MINE3, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-M3", false)); // Lv.3 cost → cap 3
        g.players[0].hand = vec!["BT8-107".into()];
        g.players[1].battle.push(inst(10, "T-O5", false)); // Lv.5 → NOT ≤ 3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&10),
                        "Lv.5 opponent not eligible under a Lv.3 cap"
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "own Lv.3 still deleted (Q1788)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.5 opponent survives"
        );
    }

    // [Main] Q1788: you may pay the self-delete even with NO valid opponent target.
    #[test]
    fn main_can_self_delete_with_no_opponent() {
        let reg = Registry::new(vec![&CARD, &MINE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-M5", false));
        g.players[0].hand = vec!["BT8-107".into()];
        // opponent has no Digimon at all.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "self-delete allowed with no opponent"
        );
    }

    // [Main]: declining the gate does nothing.
    #[test]
    fn main_decline_does_nothing() {
        let reg = Registry::new(vec![&CARD, &MINE5, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-M5", false));
        g.players[0].hand = vec!["BT8-107".into()];
        g.players[1].battle.push(inst(10, "T-O5", false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                r = e.answer_choice(Answer::Optional(None));
                continue;
            }
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "own Digimon untouched"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent untouched"
        );
    }

    // [Security]: deletes 1 opponent UNSUSPENDED Digimon — a suspended one is NOT a target.
    #[test]
    fn security_deletes_unsuspended_only() {
        let reg = Registry::new(vec![&CARD, &MINE5, &OPP5]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-M5", false)); // p1 attacker
        g.players[0].security = vec!["BT8-107".into()];
        g.players[1].battle.push(inst(10, "T-O5", false)); // unsuspended → eligible
        g.players[1].battle.push(inst(11, "T-O5", true)); // suspended → NOT eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(!options.contains(&11), "suspended opponent not a target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] deleted the unsuspended opponent"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "suspended opponent survives"
        );
    }
}
