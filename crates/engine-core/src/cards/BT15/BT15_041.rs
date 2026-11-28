//! BT15-041 Babamon（ババモン） — Digimon / Yellow·Green / Lv.6 / DP 10000 / play 10 /
//!   digivolve Yellow·Green Lv.5 cost 3 / Mega / Vaccine / [Ancient].
//! [Effect]
//!   [On Play] [On Deletion] 1 of your opponent's Digimon gets -6000 DP until the end of their turn.
//!   [End of Opponent's Turn] By deleting this Digimon, you may play 1 [Rosemon] or [Jijimon] from
//!     your hand without paying the cost. Then, activate the [When Digivolving] effects of the Digimon
//!     this effect played.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - digivolve: the printed Yellow·Green Lv.5 cost-3 line (a two-colour OR → two single-colour lines).
//!
//! - effect[0]/[1] `[On Play]`/`[On Deletion]` (same run): 1 opponent Digimon -6000 DP until the end
//!   of their turn (forced when a target exists, skipped when none).
//!
//! References: §15-7.

use crate::card_query::catalog::bt15_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_041::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt15_041::PLAY_GATE;
use crate::decision::prompt::catalog::bt15_041::PLAY_PICK;

/// "a [Rosemon] or [Jijimon]" Digimon card (name-contains, alias-aware).
fn rosemon_or_jijimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_ROSEMON.matches(&d) || query::NAME_EXACT_2.matches(&d))
}

fn on_play_or_deletion(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -6000,
        duration: common::until_their_turn_end(ctx),
    }]))
}

static END_OF_OPPONENT_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // "you may play 1 [Rosemon] or [Jijimon] from your hand without paying the cost."
            // §15-8-3-7: the hand is read after the delete was paid.
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(rosemon_or_jijimon))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&choice) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&(hand_index, _)) = cands.get(choice) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayCardFromZone {
                    player: p,
                    zone: Zone::Hand,
                    index: hand_index,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }],
                // "Then, activate the [When Digivolving] effects of the Digimon this effect
                // played" — read the played instance's real iid off the report (Q1494), so a
                // blocked play activates nothing.
                |_ctx, applied| {
                    Ok(match applied.played().first() {
                        Some(played_iid) => Outcome::Sequence(vec![Op::ActivateEffectBox {
                            target_iid: played_iid.clone(),
                            invocation: EffectInvocation {
                                as_this_effect: None,

                                all_boxes: true,
                                under_card: None,
                                optional: false,
                            },
                            when: When::WhenDigivolving,
                            include_under: false,
                            only_bottom: false,
                            only_top_under: false,
                        }]),
                        None => Outcome::Nothing,
                    })
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-041",
    name: "ババモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] 1 of your opponent's Digimon gets -6000 DP until the end of their turn.",
                "【登場時】【消滅時】相手のターン終了まで、相手のデジモン1体をDP-6000。",
                "【登場時】【消滅時】在對方回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【登场时】【消灭时】直到对方的回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] By deleting this Digimon, you may play 1 [Rosemon] or [Jijimon] from your hand without paying the cost. Then, activate the [When Digivolving] effects of the Digimon this effect played.",
                "【相手のターン終了時】このデジモンを消滅させることで、自分の手札から、「ロゼモン」/「ジジモン」1枚をコストを支払わずに登場できる。その後、この効果で登場したデジモンの【進化時】効果を発揮する。",
                "【對方回合結束時】消滅此數碼寶貝，從我方手牌中，1張「薔薇獸」/「公公獸」不需耗費消耗值即可登場。之後，以此效果登場的數碼寶貝發揮【進化時】效果。",
                "【对方的回合结束时】可消灭此数码宝贝，并可以从我方的手牌中，不支付费用登场1张“蔷薇兽”/“公公兽”。此后，通过此效果登场的数码宝贝发动其【进化时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_deletion(ctx),
            },
        ),
        Effect::staged(
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_OPPONENT_TURN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Rosemon] Digimon with a [When Digivolving] that suspends an opponent (so we can assert the
    // gained [When Digivolving] actually fired off the play).
    static ROSEMON: CardDef = CardDef {
        number: "T-ROSE",
        name: "ロゼモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // Suspend 1 opponent Digimon (a visible mark that the box fired).
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::opponent_digimon(),
                        false,
                        &DEBUFF_PICK,
                    )? {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                                iid,
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: 1 opponent Digimon -6000 DP.
    #[test]
    fn on_play_debuffs_6000() {
        let reg = Registry::new(vec![&CARD, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-041".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // 11000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            5000,
            "11000 - 6000"
        );
    }

    // [End of Opponent's Turn]: delete self → play a [Rosemon] free → its [When Digivolving] fires.
    // §15-7-2: Babamon can't be deleted by effects ⇒ the "by deleting this Digimon" cost
    // was not executed ⇒ NO [Rosemon] is played (and no [When Digivolving] activation follows).
    #[test]
    fn an_undeletable_self_withholds_the_free_play() {
        let reg = Registry::new(vec![&CARD, &ROSEMON, &OPP_D]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 50;
        let mut me = inst(1, &["BT15-041"]);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(me);
        g.players[0].hand = vec!["T-ROSE".into()];
        g.players[0].deck = vec!["T-OPPD".into(); 2];
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the self-delete cost was blocked"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ROSE".to_string()),
            "§15-7-2: the cost was not executed ⇒ the [Rosemon] is still in hand"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| !i.suspended),
            "nothing was played ⇒ no [When Digivolving] activation"
        );
    }

    #[test]
    fn eot_delete_self_plays_rosemon_and_activates_when_digivolving() {
        let reg = Registry::new(vec![&CARD, &ROSEMON, &OPP_D]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (p1's turn) → [End of Opponent's Turn] dispatched to p0
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-041"])); // Babamon
        g.players[0].hand = vec!["T-ROSE".into()];
        g.players[0].deck = vec!["T-OPPD".into(); 2]; // §8-1-3 not needed for a play, but harmless
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // the opponent target for both debuff + suspend
        // p1 ends their turn → EOT triggers.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // p1 Main → end of turn
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the delete-self gate
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play T-ROSE
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9])) // the Rosemon [When Digivolving] suspend target
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Babamon was deleted (the cost).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Babamon deleted as the cost"
        );
        // Rosemon was played for free.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ROSE")),
            "the [Rosemon] was played free"
        );
        // Its [When Digivolving] fired → the opponent Digimon is suspended.
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "the played Rosemon's [When Digivolving] activated (it suspended the opponent)"
        );
    }

    #[test]
    fn paid_self_deletion_can_decline_play_before_its_deletion_effect() {
        let reg = Registry::new(vec![&CARD, &ROSEMON, &OPP_D]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-041"]));
        g.players[0].hand = vec!["T-ROSE".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, max: 1, .. }
        ));
        assert!(e.game().players[0].battle.is_empty());
        assert_eq!(crate::effective_dp(e.game(), &reg, 9), 11000);
        let mut e = Engine::restore(e.snapshot(), &reg);
        let mut r = e.answer_choice(Answer::Indices(vec![]));
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, vec!["T-ROSE"]);
        assert_eq!(e.committed().players[0].trash, vec!["BT15-041"]);
        assert!(
            e.events().iter().any(|event| matches!(event,
            ClientEvent::DpChanged { card, to: Some(5000) } if card.iid == Some(9))),
            "the pending OnDeletion debuff resolves after declining the play"
        );
        // The opponent's turn then ends, expiring that turn-limited debuff.
        assert_eq!(crate::effective_dp(e.committed(), &reg, 9), 11000);
        assert!(!e.committed().players[1].battle[0].suspended);
    }

    // §15-7-5: deleting this Digimon is always payable, so the gate is offered with no
    // [Rosemon]/[Jijimon] in hand — answering yes really deletes Babamon and plays nothing.
    #[test]
    fn the_delete_gate_is_offered_with_no_rosemon_or_jijimon_in_hand() {
        let reg = Registry::new(vec![&CARD, &ROSEMON, &OPP_D]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-041"]));
        g.players[0].hand = vec![]; // nothing to play
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&PLAY_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLAY_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                // The [On Deletion] -6000 DP pick that the paid cost itself triggers.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the delete-self gate was offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Babamon really was deleted (the cost was paid)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
