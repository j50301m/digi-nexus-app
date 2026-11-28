//! BT16-089 Arukenimon & Mummymon（アルケニモン＆マミーモン） — Tamer / Purple / play cost 4.
//! [Effect]
//!   [Your Turn] When [Arukenimon] or [Mummymon] would be played from your hand, by deleting this
//!     Tamer, reduce the play cost by 3.
//!   [On Deletion] You may play 1 level 5 or lower Digimon card with [Myotismon] in its text from your
//!     trash without paying the cost. At the next end of your opponent's turn, delete it.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q2683 — the Digimon played by [On Deletion] IS deleted at the end of the opponent's turn even
//!   if it digivolved. Q5534 — it is deleted ONLY at the end of the opponent's FIRST turn after it is
//!   played (a later prevention stops it being deleted on subsequent turns). Q5535 — that delete and
//!   any end-of-turn-triggered effect resolve simultaneously (turn player chooses the order).

use crate::card_query::catalog::bt16_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_089::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_089::REDUCE_GATE;

/// "[Arukenimon] or [Mummymon]" in the would-be-played card's name (alias-aware).
fn arukenimon_or_mummymon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_2.matches(&d)
}

/// "[Myotismon] in its text" (Q5846), ANDed with the printed Lv.5-or-lower gate.
fn myotismon_text_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt16_089::TEXT_MYOTISMON.matches(&d)
        && d.printed_level().matches(|lv| lv <= 5)
}

static WHEN_NAMED_PLAYED_REDUCE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller
            || !own_play_matches(ctx, Some(PlayedFrom::Hand), arukenimon_or_mummymon)
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REDUCE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(3)),
    }),
};

fn on_deletion_play_myotismon(ctx: &ActivationCtx) -> RunResult {
    let play = play_one_card_from_zones_gated(ctx, &[Zone::Trash], myotismon_text_le5, &PLAY_GATE)?;
    let Outcome::Sequence(play_ops) = play else {
        return Ok(play); // no candidate / declined → nothing played, no rider
    };
    if play_ops.is_empty() {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::then_sequence(play_ops, move |ctx, applied| {
        let Some(played_iid) = applied.played().first().cloned() else {
            return Ok(Outcome::Nothing); // the play was blocked — nothing entered, nothing is deleted
        };
        Ok(Outcome::Sequence(vec![Op::ScheduleFutureLeave {
            repeat: false,
            iid: played_iid,
            when_turn_count: ctx.game.turn_count(),
            kind: FutureLeaveKind::Delete,
            at: FutureLeaveAt::OpponentTurnEnd,
        }]))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-089",
    name: "アルケニモン＆マミーモン",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 5 or lower Digimon card with [Myotismon] in its text from your trash without paying the cost. At the next end of your opponent’s turn, delete it.",
                "【消滅時】自分のトラッシュから、「ヴァンデモン」の記述があるLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを消滅させる。",
                "【消滅時】從我方廢卡區中，1張有記載「吸血魔獸」Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。在下一個對方回合結束時，消滅該數碼寶貝。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张记述有“吸血魔兽”且等级不高于Lv.5的数码宝贝卡牌。当下个对方的回合结束时，消灭该数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When [Arukenimon] or [Mummymon] would be played from your hand, by deleting this Tamer, reduce the play cost by 3.",
                "【自分のターン】自分の手札から、「アルケニモン」/「マミーモン」が登場するとき、このテイマーを消滅させることで、支払う登場コスト-3。",
                "【我方回合】從我方手牌中，「亞基利獸」/「木乃伊獸」即將登場時，消滅此馴獸師，耗費登場消耗值-3。",
                "【我方的回合】当将要从我方的手牌中登场“阿剌克涅兽”/“木乃伊兽”时，可消灭此驯兽师，并使需支付的登场费用-3。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_NAMED_PLAYED_REDUCE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_myotismon(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The named card being played (cost 5) — name contains "Arukenimon".
    static ARUKENIMON: CardDef = CardDef {
        number: "T-ARUK",
        name: "アルケニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-named Digimon (cost 5) — must NOT open the reduce window.
    static PLAIN5: CardDef = CardDef {
        number: "T-PL5",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.5 [Myotismon]-text (by name) Digimon in trash — the [On Deletion] play target.
    static MYOTISMON: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Myotismon]-name Digimon — too high (the ≤5 gate excludes it).
    static VENOM6: CardDef = CardDef {
        number: "T-VEN6",
        name: "ヴェノムヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    // [Your Turn] WouldBePlayed([Arukenimon]): yes → delete the Tamer, pay 5 - 3 = 2. Deleting the
    // Tamer fires its [On Deletion] (play a [Myotismon] from trash for free).
    #[test]
    fn reduce_then_on_deletion_plays_myotismon() {
        let reg = Registry::new(vec![&CARD, &ARUKENIMON, &MYOTISMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // deep on p0's side so paying never flips the turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(5, "BT16-089")); // the Tamer (the reducer)
        g.players[0].hand = vec!["T-ARUK".into()];
        g.players[0].trash = vec!["T-MYO".into()]; // a Lv.5 [Myotismon]-text to replay on deletion
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "paid 5 - 3 = 2 memory");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the Tamer was deleted (the cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ARUK")),
            "the [Arukenimon] was played (cost reduced)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MYO")),
            "the [On Deletion] played a [Myotismon] from trash for free"
        );
    }

    // [Your Turn] WouldBePlayed: declining the gate pays the full cost and the Tamer stays.
    #[test]
    fn decline_pays_full_cost_tamer_stays() {
        let reg = Registry::new(vec![&CARD, &ARUKENIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(5, "BT16-089"));
        g.players[0].hand = vec!["T-ARUK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5, "full cost paid (no reduction)");
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the Tamer was not deleted"
        );
    }

    // [Your Turn] negative: a non-[Arukenimon]/[Mummymon] play does NOT open the reduce window.
    #[test]
    fn non_named_play_no_window() {
        let reg = Registry::new(vec![&CARD, &PLAIN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(5, "BT16-089"));
        g.players[0].hand = vec!["T-PL5".into()];
        let mut e = Engine::new(g, &reg);
        // No decision is raised for the WouldBePlayed (the card name doesn't match) → straight play.
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5, "full cost (no reduction window)");
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the Tamer is still in play"
        );
    }

    // [On Deletion]: a Lv.6 [Myotismon] in trash is too high → the ≤5 gate offers nothing.
    #[test]
    fn on_deletion_excludes_level_six() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(5, "BT16-089"));
        g.players[0].trash = vec!["T-VEN6".into()]; // Lv.6 → excluded
        // Delete the Tamer directly via a tiny driver effect.
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(5),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg2 = Registry::new(vec![&CARD, &VENOM6, &KILLER]);
        g.players[0].battle.push(inst(6, "T-KILL"));
        let mut e = Engine::new(g, &reg2);
        let mut r = e.act(Action::ActivateMain { iid: 6 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the Tamer was deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEN6")),
            "a Lv.6 [Myotismon] is not playable (≤5 gate) → nothing played"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-VEN6"),
            "the Lv.6 stayed in trash"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FILL"));
        g.players[0].security = vec!["BT16-089".into()];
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-089")),
            "the Tamer was played from security for free"
        );
    }

    // The [On Deletion] from-trash play is BLOCKED (BT23-014's from-trash lock), so the
    // [Myotismon] stays in the trash and the "delete it at the next end of your opponent's turn"
    // rider schedules nothing. The forecast it replaces would have aimed that delete at the
    // [Arukenimon] this same action plays.
    #[test]
    fn a_blocked_from_trash_play_schedules_no_delete() {
        let reg = Registry::new(vec![&CARD, &ARUKENIMON, &MYOTISMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.cant_play_from_trash_by_effect = Some(0);
        g.players[0].battle.push(inst(5, "BT16-089"));
        g.players[0].hand = vec!["T-ARUK".into()];
        g.players[0].trash = vec!["T-MYO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MYO"),
            "the from-trash lock blocked the play — the [Myotismon] stayed in the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ARUK")),
            "the [Arukenimon] this action played is on the board — and must not be the delete target"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "nothing was played by the [On Deletion] box, so nothing is scheduled: {:?}",
            c.pending_future_leaves
        );
    }

    fn real_opponent_turn() -> Game {
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.turn_count = 6;
        game.memory = -10;
        game.next_iid = 50;
        game.players[0].battle.push(inst(5, CARD.number));
        game.players[0].trash = vec!["BT2-075".into()];
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 12];
            player.security = vec!["ST1-03".into(); 5];
        }
        game
    }

    fn real_schedule_action<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        action: Action,
        accept_lucemon_security_trash: bool,
    ) -> Vec<crate::ClientEvent> {
        use crate::decision::prompt::catalog::{bt5_112, bt19_043};

        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action),
            "the diagnostic must use a legal player action: {action:?}"
        );
        let mut step = engine.act(action);
        let mut events = Vec::new();
        for _ in 0..40 {
            for completed in engine.completed_steps() {
                events.extend(completed.events.iter().cloned());
            }
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
                *engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
                return events;
            }
            let decision = engine.decision().unwrap().clone();
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if decision.prompt.label.as_ref() == Some(bt19_043::OPP_TRASH_GATE.text()) {
                        assert_eq!(decision.chooser, 0);
                        assert!(!engine.game().players[0].security.is_empty());
                        Answer::Bool(accept_lucemon_security_trash)
                    } else {
                        assert_eq!(decision.prompt.label.as_ref(), Some(PLAY_GATE.text()));
                        assert_eq!(decision.chooser, 0);
                        Answer::Bool(true)
                    }
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        decision.prompt.label.as_ref() == Some(bt19_043::DELETE_PROMPT.text())
                            || decision.prompt.label.as_ref() == Some(bt5_112::DELETE_TAMER.text())
                    );
                    assert_eq!(decision.chooser, 1);
                    assert_eq!(options, &[5]);
                    Answer::Iids(vec![5])
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(decision.chooser, 0);
                    let index = options.iter().position(|card| card == "BT2-075").unwrap();
                    Answer::Indices(vec![index])
                }
                other => panic!("unexpected diagnostic decision: {other:?}"),
            };
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            *engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
            assert_eq!(
                serde_json::to_value(engine.decision().unwrap()).unwrap(),
                serde_json::to_value(&decision).unwrap(),
                "save/load must reproduce the same legal choice"
            );
            step = engine.resume(decision.kind.selected_answer(answer));
        }
        panic!("real-card diagnostic did not finish");
    }

    fn assert_real_myotismon_played(
        engine: &Engine<'_>,
        events: &[crate::ClientEvent],
    ) -> crate::Iid {
        let game = engine.committed();
        assert!(!game.players[0].battle.iter().any(|card| card.iid == 5));
        let played = game.players[0]
            .battle
            .iter()
            .find(|card| card.stack_top().map(String::as_str) == Some("BT2-075"))
            .unwrap();
        assert!(events.iter().any(|event| matches!(
            event,
            crate::ClientEvent::Played { card, .. }
                if card.card.as_deref() == Some("BT2-075") && card.iid == Some(played.iid)
        )));
        assert!(
            !game.players[0]
                .trash
                .iter()
                .any(|card| card.number() == "BT2-075")
        );
        played.iid
    }

    fn scheduled_deletion_count(events: &[crate::ClientEvent], iid: crate::Iid) -> usize {
        events
            .iter()
            .filter(|event| {
                matches!(
                    event,
                    crate::ClientEvent::Deleted { card, cause: Cause::Effect, by, .. }
                        if card.iid == Some(iid)
                            && card.card.as_deref() == Some("BT2-075")
                            && by.as_deref() == Some(CARD.number)
                )
            })
            .count()
    }

    fn assert_real_scheduled_deletion(
        engine: &Engine<'_>,
        events: &[crate::ClientEvent],
        iid: crate::Iid,
    ) {
        let game = engine.committed();
        assert!(
            !game.players[0].battle.iter().any(|card| card.iid == iid),
            "Q5534: the first opponent end reached after the play must delete Myotismon"
        );
        assert_eq!(
            game.players[0]
                .trash
                .iter()
                .filter(|card| card.number() == "BT2-075")
                .count(),
            1
        );
        assert_eq!(scheduled_deletion_count(events, iid), 1);
        assert!(game.pending_future_leaves.is_empty());
    }

    #[test]
    fn future_leave_probe_mid_opponent_turn_real_digivolution() {
        let registry = crate::card_registry();
        let mut game = real_opponent_turn();
        game.players[1].battle.push(inst(10, "ST6-13"));
        game.players[1].hand = vec!["BT5-112".into()];
        let mut engine = Engine::new(game, &registry);
        let mut events = real_schedule_action(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10,
            },
            true,
        );
        assert_eq!(engine.committed().turn, 1);
        assert_eq!(engine.committed().turn_count, 6);
        let played = assert_real_myotismon_played(&engine, &events);
        assert_eq!(scheduled_deletion_count(&events, played), 0);

        events.extend(real_schedule_action(
            &mut engine,
            &registry,
            Action::Pass,
            true,
        ));
        assert_eq!(engine.committed().turn_count, 7);
        assert_real_scheduled_deletion(&engine, &events, played);
        events.extend(real_schedule_action(
            &mut engine,
            &registry,
            Action::Pass,
            true,
        ));
        events.extend(real_schedule_action(
            &mut engine,
            &registry,
            Action::Pass,
            true,
        ));
        assert_eq!(scheduled_deletion_count(&events, played), 1);
    }

    #[test]
    fn future_leave_probe_after_end_collection_real_lucemon() {
        let registry = crate::card_registry();
        let mut game = real_opponent_turn();
        game.players[1].battle.push(inst(10, "BT19-043"));
        let mut engine = Engine::new(game, &registry);
        let mut events = real_schedule_action(&mut engine, &registry, Action::Pass, false);
        assert_eq!(engine.committed().turn_count, 7);
        assert_eq!(engine.committed().turn, 0);
        let played = assert_real_myotismon_played(&engine, &events);
        assert_eq!(scheduled_deletion_count(&events, played), 0);

        events.extend(real_schedule_action(
            &mut engine,
            &registry,
            Action::Pass,
            true,
        ));
        assert_eq!(engine.committed().turn_count, 8);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|card| card.iid == played)
        );
        let security_before = engine.committed().players[0].security.len();
        events.extend(real_schedule_action(
            &mut engine,
            &registry,
            Action::Pass,
            true,
        ));
        assert_eq!(engine.committed().turn_count, 9);
        assert_eq!(
            engine.committed().players[0].security.len(),
            security_before - 1
        );
        assert_real_scheduled_deletion(&engine, &events, played);
        events.extend(real_schedule_action(
            &mut engine,
            &registry,
            Action::Pass,
            true,
        ));
        events.extend(real_schedule_action(
            &mut engine,
            &registry,
            Action::Pass,
            true,
        ));
        assert_eq!(scheduled_deletion_count(&events, played), 1);
    }
}
