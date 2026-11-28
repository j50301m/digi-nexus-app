//! EX4-071 Ame-no-Ohabari（天之尾羽張） — Option / Purple / play cost 4.
//! [Effect]
//!   [Main] By deleting 1 of your Digimon, delete 1 of your opponent's Digimon whose level is less
//!     than or equal. If one of your Digimon with [Ravemon] in its name was deleted by this effect,
//!     at the next end of your opponent's turn, play 1 [Ravemon] from your trash without paying the
//!     cost.
//! [Security] [Security] Delete 1 of your opponent's Digimon with the lowest level.
//! (no official Q&A)

use crate::card_query::catalog::ex4_071 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_071::MAIN_GATE;

use crate::decision::prompt::catalog::ex4_071::DELETE_PICK;
use crate::decision::prompt::catalog::ex4_071::SAC_PICK;
use crate::decision::prompt::catalog::ex4_071::SEC_PICK;

static MAIN_EFFECT_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
        read: Some(DeletedFactKind::Level),
        prompt: &SAC_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let Some(target) = paid.field_target(0) else {
            return Ok(Outcome::Nothing);
        };
        let Some(facts) = paid.applied().departed_card(target) else {
            return Ok(Outcome::Nothing);
        };
        let level = facts.level();
        let was_ravemon = facts.matches_name(&query::NAME_CONTAINS_1);
        let mut ops = Vec::new();
        // "delete 1 of your opponent's Digimon whose level is less than or equal" (to the
        // sacrificed Digimon's printed level) — picked on the post-cost board.

        if level.exists()
            && let Some(opp) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(level),
                false,
                &DELETE_PICK,
            )?
        {
            ops.push(Op::Delete { iid: opp });
        }
        // "If one of your Digimon with [Ravemon] in its name was deleted by this effect" — the
        // paid sacrifice.
        if was_ravemon {
            ops.push(Op::ScheduleFuturePlay {
                card: "レイヴモン".to_string(),
                from_zones: vec![Zone::Trash],
                mandatory: true,
            });
        }
        Ok(ops_or_nothing(ops))
    }),
});

fn security(ctx: &Ctx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    // The lowest printed level (a level-less Digimon is dropped from the compare).
    let levels: Vec<(Iid, CardNumber<u8>)> = ids
        .into_iter()
        .map(|i| {
            (
                i.clone(),
                top_card_def(ctx.game, ctx.registry, i)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level()),
            )
        })
        .collect();
    let min = CardNumber::lowest(levels.iter().map(|(_, l)| *l));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    };
    let tied: Vec<Iid> = levels
        .into_iter()
        .filter(|(_, l)| *l == min)
        .map(|(i, _)| i)
        .collect();
    let target = match tied.as_slice() {
        [only] => only.clone(),
        _ => match ctx
            .pick_from_iids_prompt(tied, 1, 1, &SEC_PICK)?
            .into_iter()
            .next()
        {
            Some(t) => t,
            None => return Ok(Outcome::Nothing),
        },
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-071",
    name: "天之尾羽張",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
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
                "[Security] Delete 1 of your opponent’s Digimon with the lowest level.",
                "【セキュリティ】最もLv.の低い相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻Lv.最低的數碼寶貝。",
                "【安防】消灭对方1只Lv.最低的数码宝贝。",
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
                "[Main] By deleting 1 of your Digimon, delete 1 of your opponent's Digimon whose level is less than or equal. If one of your Digimon with [Ravemon] in its name was deleted by this effect, at the next end of your opponent’s turn, play 1 [Ravemon] from your trash without paying the cost.",
                "【メイン】自分のデジモン1体を消滅させることで、消滅させたデジモンのLv.以下の相手のデジモン1体を消滅させる。この効果で名称に「レイヴモン」を含む自分のデジモンが消滅していたなら、次の相手のターン終了時に自分のトラッシュから、「レイヴモン」1枚をコストを支払わずに登場させる。",
                "【主要】消滅我方1隻其他的數碼寶貝，並消滅對方1隻Lv.低於已消滅數碼寶貝的數碼寶貝。若以此效果消滅我方名稱包含「鴉神獸」的數碼寶貝，在下一個對方回合結束時，從我方廢卡區中，1張「鴉神獸」不需耗費消耗值即可登場。",
                "【主要】可消灭我方的1只数码宝贝，并消灭对方1只Lv.不高于被消灭数码宝贝Lv.的数码宝贝。若通过此效果消灭了我方名称中包含“渡鸦兽”的数码宝贝，则在下个对方的回合结束时，从我方的废弃区中不支付费用登场1张“渡鸦兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_EFFECT_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RAVEMON: CardDef = CardDef {
        number: "T-RAVE",
        name: "レイヴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: sacrifice your Lv.6 [Ravemon] → delete an opponent Lv≤6, and schedule a future [Ravemon].
    // A ＜Evade＞ [Ravemon]: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADE_RAVEMON: CardDef = CardDef {
        number: "T-ERAV",
        name: "レイヴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your Digimon" cost was not
    // executed ⇒ NO opponent deletion AND no scheduled [Ravemon] play (nothing "was deleted by
    // this effect").
    #[test]
    fn an_evaded_sacrifice_withholds_the_deletion_and_the_schedule() {
        let reg = Registry::new(vec![&CARD, &EVADE_RAVEMON, &RAVEMON, &OPP5, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-071".into()];
        g.players[0].battle.push(inst(1, "T-ERAV"));
        g.players[0].trash = vec!["T-RAVE".into()];
        g.players[1].battle.push(inst(10, "T-O5"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&1) {
                        e.answer_choice(Answer::Iids(vec![1]))
                    } else {
                        panic!("no victim may be asked when the cost went unpaid")
                    }
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the ＜Evade＞ offer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the opponent Digimon survives"
        );
        assert!(
            c.pending_future_play.is_empty(),
            "nothing was deleted by this effect ⇒ no [Ravemon] play was scheduled"
        );
    }

    #[test]
    fn the_ravemon_condition_reads_the_name_at_actual_deletion() {
        const CHANGE_NAME: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let iid = ctx.self_iid.clone().unwrap();
                let name = if ctx.matches_name(&iid, &crate::NameRef::test_contains("レイヴモン"))
                {
                    "アグモン"
                } else {
                    "レイヴモン"
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::OverrideCardInfo {
                        targets: vec![iid],
                        name: Some(crate::NameOverride::test_name(name)),
                        colors: vec![],
                        base_dp: None,
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        };
        static BECOMES_RAVEMON: CardDef = CardDef {
            number: "T-GAIN-NAME",
            name: "アグモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            effects: &[Effect::new(When::WouldBeDeletedSelf, CHANGE_NAME)],
            ..CardDef::EMPTY
        };
        static LOSES_RAVEMON: CardDef = CardDef {
            number: "T-LOSE-NAME",
            name: "レイヴモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            effects: &[Effect::new(When::WouldBeDeletedSelf, CHANGE_NAME)],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &BECOMES_RAVEMON,
            &LOSES_RAVEMON,
            &RAVEMON,
            &OPP5,
        ]);
        for (card, schedules) in [("T-GAIN-NAME", true), ("T-LOSE-NAME", false)] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 4;
            game.memory = 8;
            game.next_iid = 20;
            game.players[0].hand = vec!["EX4-071".into()];
            game.players[0].battle.push(inst(1, card));
            game.players[0].trash = vec!["T-RAVE".into()];
            game.players[1].battle.push(inst(10, "T-O5"));
            let mut engine = Engine::new(game, &reg);
            let mut result = engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                result = match engine.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        engine.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        engine.answer_choice(Answer::Iids(vec![if options.contains(&1) {
                            1
                        } else {
                            10
                        }]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        engine.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert!(engine.committed().players[0].battle.is_empty());
            assert!(engine.committed().players[1].battle.is_empty());
            assert_eq!(
                !engine.committed().pending_future_play.is_empty(),
                schedules,
                "{card}"
            );
        }
    }

    #[test]
    fn sacrifice_ravemon_deletes_and_schedules() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &OPP5, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-071".into()];
        g.players[0].battle.push(inst(1, "T-RAVE")); // your Lv.6 Ravemon (the sacrifice + colour req)
        g.players[0].trash = vec!["T-RAVE".into()]; // a Ravemon to recur later
        g.players[1].battle.push(inst(10, "T-O5")); // Lv.5 ≤ 6 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&1) {
                        e.answer_choice(Answer::Iids(vec![1])) // sacrifice your Ravemon
                    } else {
                        e.answer_choice(Answer::Iids(vec![10])) // delete the opp Lv.5
                    }
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the activation gate
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "your Ravemon was sacrificed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opp Lv.5 was deleted"
        );
        assert!(
            c.pending_future_play.iter().all(|fp| fp.mandatory),
            "「登場させる」: the scheduled play is not a may"
        );
        assert!(
            !c.pending_future_play.is_empty(),
            "a future [Ravemon] play was scheduled"
        );
    }

    // §15-7-2: your [Ravemon] sacrifice has ＜Evade＞ and you evade — the cost was not
    // paid, so neither the opponent delete nor the [Ravemon] recursion happens (the pick of the
    // opponent target is never even offered).
    #[test]
    fn evaded_sacrifice_pays_nothing() {
        static EVADE_RAVE: CardDef = CardDef {
            number: "T-EVRAVE",
            name: "レイヴモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            properties: &[Property::Evade],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EVADE_RAVE, &RAVEMON, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-071".into()];
        g.players[0].battle.push(inst(1, "T-EVRAVE")); // your unsuspended ＜Evade＞ Ravemon
        g.players[0].trash = vec!["T-RAVE".into()];
        g.players[1].battle.push(inst(10, "T-O5"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut opp_pick_offered = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&1) {
                        e.answer_choice(Answer::Iids(vec![1])) // the sacrifice pick
                    } else {
                        opp_pick_offered = true;
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // ＜Evade＞: yes, suspend
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let rave = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Ravemon evaded and stayed");
        assert!(rave.suspended, "＜Evade＞ suspended it");
        assert!(
            !opp_pick_offered,
            "the unpaid cost offers no opponent target"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no opponent Digimon was deleted"
        );
        assert!(
            c.pending_future_play.is_empty(),
            "no [Ravemon] was deleted by this effect ⇒ nothing scheduled"
        );
    }

    // [Security]: the defender (p1) reveals this card; its [Security] deletes the ATTACKER's (p1's
    // opponent = p0's) lowest-level Digimon.
    #[test]
    fn security_deletes_attackers_lowest_level() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, "T-O5")); // p0 attacker (Lv.5)
        g.players[0].battle.push(inst(2, "T-O3")); // p0 non-attacker (Lv.3 — the lowest)
        g.players[1].security = vec!["EX4-071".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the attacker-side lowest-level (Lv.3) was deleted by the [Security]"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Lv.5 attacker survives"
        );
    }

    // §15-7-4: declining the gate deletes nothing on either side.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &OPP5, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-071".into()];
        g.players[0].battle.push(inst(1, "T-RAVE"));
        g.players[0].trash = vec!["T-RAVE".into()];
        g.players[1].battle.push(inst(10, "T-O5"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "no sacrifice was made"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no opponent Digimon was deleted"
        );
        assert!(
            c.pending_future_play.is_empty(),
            "nothing was deleted by this effect ⇒ nothing scheduled"
        );
    }
}
