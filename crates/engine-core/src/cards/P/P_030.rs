//! P-030 Lobomon（ヴォルフモン） — Blue Digimon, Lv.4, DP 4000, play 5.
//! Hybrid / Variable / 戦士型.
//! Digivolve: Blue Lv.3, cost 2.
//! Effect: [When Digivolving] This Digimon can digivolve into an [AncientGarurumon] in your hand for a memory cost of 1, ignoring its digivolution requirements. If it does, delete this Digimon at the end of the turn.
//! 【進化時】このデジモンを手札の「エンシェントガルルモン」に進化条件を無視して進化コスト1で進化できる。そうしたとき、このターン終了時、このデジモンは消滅する。
//! Inherited: [Your Turn] When digivolving this Digimon into an [AncientGarurumon] in your hand, reduce its digivolution cost by 2.
//! 【自分のターン】このデジモンが手札の「エンシェントガルルモン」に進化するとき、支払う進化コスト-2。
//! Security: none.

use crate::card_query::catalog::p_030 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_030::*;

fn ancient_evolution(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let candidates = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::p_030::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|card| query::TARGET.matches(&card),
    );
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let options = candidates
            .iter()
            .filter_map(|&index| ctx.game.own_hand().get(index).cloned())
            .collect::<Vec<_>>();
        let Some(hand_index) = ctx
            .pick_from_cards_prompt(options, 1, 1, &PICK)?
            .first()
            .and_then(|&index| candidates.get(index))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: me.clone(),
                hand_index,
                payment: Payment::Specified(1),
                requirements: crate::effect_evolution::catalog::p_030::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
            move |_ctx, applied| {
                Ok(if applied.took_effect(0) {
                    Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
                        duration: EndOfTurnDuration::ThisTurn,
                        iid: me,
                    }])
                } else {
                    Outcome::Nothing
                })
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "P-030",
    name: "ヴォルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    attribute: Attribute::Variable,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::WARRIOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] This Digimon can digivolve into an [AncientGarurumon] in your hand for a memory cost of 1, ignoring its digivolution requirements. If it does, delete this Digimon at the end of the turn.",
                "【進化時】このデジモンを手札の「エンシェントガルルモン」に進化条件を無視して進化コスト1で進化できる。そうしたとき、このターン終了時、このデジモンは消滅する。",
                "【進化時】此數碼寶貝可無視手牌中「古代加魯魯獸」的進化條件，以進化消耗值1進化。同時，此回合結束時，消滅此數碼寶貝。",
                "【进化时】此数码宝贝可以无视进化条件，支付1费用进化成手牌中的“古代加鲁鲁兽”。那样做时，当本回合结束时，消灭此数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::DigivolveCostMod(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When digivolving this Digimon into an [AncientGarurumon] in your hand, reduce its digivolution cost by 2.",
                "【自分のターン】このデジモンが手札の「エンシェントガルルモン」に進化するとき、支払う進化コスト-2。",
                "【我方回合】將此數碼寶貝進化為手牌中的「古代加魯魯獸」時，耗費進化消耗值-2。",
                "【我方的回合】当此数码宝贝将要进化成手牌中的“古代加鲁鲁兽”时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: ancient_evolution,
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: Some(DigivolveOrigin::Hand),
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        delta: 2,
        applies: |card| query::COST_TARGET.matches(&card),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 10;
        game.ensure_next_iid(100);
        for side in &mut game.players {
            side.deck = vec!["ST1-03".into(); 12];
            side.security = vec!["ST1-03".into(); 5];
        }
        game
    }
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|card| (*card).into()).collect())
    }
    fn compare(left: &Engine<'_>, right: &Engine<'_>, registry: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.committed(), seat, registry).unwrap())
                    .unwrap(),
                serde_json::to_value(
                    crate::player_view(right.committed(), seat, registry).unwrap()
                )
                .unwrap()
            );
        }
    }
    fn act<'a>(engine: &mut Engine<'a>, registry: &'a Registry, action: Action) -> StepResult {
        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action),
            "action must be legal: {action:?}"
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        let result = engine.act(action.clone());
        assert_eq!(restored.act(action), result);
        compare(engine, &restored, registry);
        *engine = restored;
        result
    }
    fn answer<'a>(engine: &mut Engine<'a>, registry: &'a Registry, raw: Answer) -> StepResult {
        let answer = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            engine.decision().unwrap().kind.selected_answer(raw)
        };
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        let result = engine.resume(answer.clone());
        assert_eq!(restored.resume(answer), result);
        compare(engine, &restored, registry);
        *engine = restored;
        result
    }
    fn finish<'a>(engine: &mut Engine<'a>, registry: &'a Registry, mut step: StepResult) {
        for _ in 0..32 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                }
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from(*min)).collect())
                }
                DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            step = answer(engine, registry, raw);
        }
        panic!("decision sequence did not finish");
    }

    const ANCIENT: &str = "BT4-114";
    fn base(extras: &[&str]) -> Game {
        let mut state = game();
        state.players[0].battle = vec![inst(1, &["ST2-02"])];
        state.players[0].hand = [CARD.number, ANCIENT]
            .into_iter()
            .chain(extras.iter().copied())
            .map(Into::into)
            .collect();
        state
    }
    fn index(engine: &Engine<'_>, number: &str) -> usize {
        engine.committed().players[0]
            .hand
            .iter()
            .position(|card| card == number)
            .unwrap()
    }
    fn begin<'a>(engine: &mut Engine<'a>, registry: &'a Registry, decline: bool) {
        let action = Action::Digivolve {
            player: 0,
            hand_idx: index(engine, CARD.number),
            target: 1,
        };
        let mut step = act(engine, registry, action);
        for _ in 0..32 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let raw = match decision.kind.selection_kind() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, &[ANCIENT]);
                    if decline {
                        if matches!(decision.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(None)
                        } else {
                            Answer::Indices(vec![])
                        }
                    } else {
                        Answer::Indices(vec![0])
                    }
                }
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(!decline),
                DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
                other => panic!("unexpected Ancient processing {other:?}"),
            };
            step = answer(engine, registry, raw);
        }
        finish(engine, registry, step);
    }
    fn to_main<'a>(engine: &mut Engine<'a>, registry: &'a Registry) {
        for _ in 0..8 {
            if engine.committed().phase == Phase::Main {
                return;
            }
            let step = act(engine, registry, Action::AdvancePhase);
            finish(engine, registry, step);
        }
        panic!("main phase not reached");
    }
    fn pass_order<'a>(engine: &mut Engine<'a>, registry: &'a Registry, return_first: bool) {
        let mut step = act(engine, registry, Action::Pass);
        for _ in 0..32 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    let wanted = if return_first { "bottom" } else { "delete" };
                    let choice = options
                        .iter()
                        .position(|option| {
                            option
                                .processing_label
                                .as_ref()
                                .is_some_and(|label| label.en.to_lowercase().contains(wanted))
                        })
                        .unwrap_or(0);
                    Answer::Number(choice as i32)
                }
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from(*min)).collect())
                }
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected end order {other:?}"),
            };
            step = answer(engine, registry, raw);
        }
        finish(engine, registry, step);
    }

    #[test]
    fn fixed_cost_ignores_printed_requirements_and_successful_carrier_is_deleted_this_turn() {
        let registry = crate::card_registry();
        let mut engine = Engine::new(base(&[]), &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
        let incoming = index(&engine, ANCIENT);
        begin(&mut engine, &registry, false);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(ANCIENT)
        );
        assert_eq!(engine.committed().memory, 7);
        let after = serde_json::to_value(engine.committed()).unwrap();
        let stack = after["players"][0]["battle"][0]["stack"]
            .as_array()
            .unwrap();
        assert_eq!(
            stack.last().unwrap()["card"]["identity"]["cid"]
                .as_u64()
                .unwrap(),
            before["players"][0]["hand"][incoming]["identity"]["cid"]
                .as_u64()
                .unwrap()
        );
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == ANCIENT)
        );
    }
    #[test]
    fn decline_and_absent_exact_hand_candidate_do_not_schedule_deletion() {
        let registry = crate::card_registry();
        for absent in [false, true] {
            let mut state = base(&[]);
            if absent {
                state.players[0].hand.retain(|card| card != ANCIENT);
            }
            let mut engine = Engine::new(state, &registry);
            begin(&mut engine, &registry, !absent);
            assert_eq!(
                engine.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            let value = serde_json::to_value(engine.committed()).unwrap();
            assert!(value["pending_eot_deletes"].as_array().unwrap().is_empty());
            let step = act(&mut engine, &registry, Action::Pass);
            finish(&mut engine, &registry, step);
            assert!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
        }
    }
    #[test]
    fn actual_further_digivolution_keeps_deletion_on_current_same_carrier() {
        let registry = crate::card_registry();
        let mut engine = Engine::new(base(&["BT1-084"]), &registry);
        begin(&mut engine, &registry, false);
        let hand_idx = index(&engine, "BT1-084");
        let step = act(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx,
                target: 1,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[0].battle[0].iid, 1);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("BT1-084")
        );
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "BT1-084")
        );
    }
    #[test]
    fn fusion_end_return_and_deletion_accept_both_actual_processing_orders() {
        let registry = crate::card_registry();
        for return_first in [false, true] {
            let mut state = base(&["BT5-109", "BT1-084"]);
            state.players[0].battle.push(inst(9, &["BT1-084"]));
            let mut engine = Engine::new(state, &registry);
            begin(&mut engine, &registry, false);
            let hand_idx = index(&engine, "BT5-109");
            let step = act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx,
                },
            );
            finish(&mut engine, &registry, step);
            let hand_idx = index(&engine, "BT1-084");
            let step = act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx,
                    target: 1,
                },
            );
            finish(&mut engine, &registry, step);
            pass_order(&mut engine, &registry, return_first);
            assert!(
                !engine.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            assert_eq!(
                engine.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == "BT1-084"),
                !return_first
            );
            assert_eq!(
                engine.committed().players[0]
                    .deck
                    .iter()
                    .any(|c| c == "BT1-084"),
                return_first
            );
        }
    }
    #[test]
    fn back_for_revenge_replays_current_ancient_top_as_a_new_carrier() {
        let registry = crate::card_registry();
        let mut state = base(&["BT3-109"]);
        state.players[0].battle.push(inst(9, &["ST6-14"]));
        let mut engine = Engine::new(state, &registry);
        let hand_idx = index(&engine, "BT3-109");
        let mut step = act(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx,
            },
        );
        assert_eq!(step, StepResult::AwaitDecision);
        step = answer(&mut engine, &registry, Answer::Iids(vec![1]));
        finish(&mut engine, &registry, step);
        begin(&mut engine, &registry, false);
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        let replay = engine.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some(ANCIENT))
            .unwrap();
        assert_ne!(replay.iid, 1);
        assert_eq!(replay.stack(), vec![ANCIENT]);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == CARD.number)
        );
    }
    #[test]
    fn inherited_reduction_applies_only_to_this_source_and_exact_ancient_target() {
        let registry = crate::card_registry();
        for (target, target_card, expected_cost) in
            [(1, ANCIENT, 3), (2, ANCIENT, 5), (1, "ST2-11", 4)]
        {
            let mut state = game();
            state.players[0].battle =
                vec![inst(1, &[CARD.number, "BT4-028"]), inst(2, &["BT4-028"])];
            state.players[0].hand = vec![target_card.into()];
            let mut engine = Engine::new(state, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target,
                },
            );
            finish(&mut engine, &registry, step);
            assert_eq!(engine.committed().memory, 10 - expected_cost);
        }
    }

    #[test]
    fn actual_security_de_digivolution_keeps_scheduled_deletion_on_changed_top() {
        let registry = crate::card_registry();
        let mut state = base(&[]);
        state.players[1].security = vec!["ST1-03".into(), "ST5-15".into()];
        let mut engine = Engine::new(state, &registry);
        begin(&mut engine, &registry, false);
        let mut step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: AttackTargetData::Player,
            },
        );
        for _ in 0..32 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let raw = match decision.kind.selection_kind() {
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                DecisionKind::ChooseDigimon { .. } => {
                    if decision.chooser == 1 {
                        Answer::Iids(vec![1])
                    } else {
                        Answer::Iids(vec![])
                    }
                }
                DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected carried peel {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[0].battle[0].iid, 1);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|c| c == CARD.number)
        );
    }

    static LOCK_BASE: CardDef = CardDef {
        number: "T-P30-LOCK",
        name: "Synthetic evolution lock",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |ctx| {
                    ctx.this_card()
                        .is_some_and(|card| card.effective_level() == 4)
                },
                grants: &[Modifier::Restrict(Restriction::Digivolve)],
            },
        }],
        ..CardDef::EMPTY
    };
    static IMMUNE_BASE: CardDef = CardDef {
        number: "T-P30-IMMUNE",
        name: "Synthetic hand-dependent protection",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |ctx| ctx.game.hand_len(ctx.controller) <= 2,
                grants: &[Modifier::Immune(Immunity::DeletionByEffects)],
            },
        }],
        ..CardDef::EMPTY
    };
    static END_TAMER: CardDef = CardDef {
        number: "T-P30-END",
        name: "Synthetic end extension",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![
                        Op::GainMemory {
                            player: ctx.controller,
                            delta: 5,
                        },
                        Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn synthetic_registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&LOCK_BASE, &IMMUNE_BASE, &END_TAMER]);
        Registry::new(cards)
    }
    fn with_base(number: &str, extra_end: bool) -> Game {
        let mut state = base(&[]);
        state.players[0].battle = vec![inst(1, &[number])];
        if extra_end {
            state.players[0].battle.push(inst(9, &[END_TAMER.number]));
        }
        state
    }
    #[test]
    fn synthetic_evolution_lock_never_creates_a_deletion_schedule() {
        let registry = synthetic_registry();
        let mut engine = Engine::new(with_base(LOCK_BASE.number, false), &registry);
        begin(&mut engine, &registry, false);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        let value = serde_json::to_value(engine.committed()).unwrap();
        assert!(value["pending_eot_deletes"].as_array().unwrap().is_empty());
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
    }
    #[test]
    fn synthetic_first_deletion_is_prevented_then_same_turn_end_retries_after_protection_expires() {
        let registry = synthetic_registry();
        let mut engine = Engine::new(with_base(IMMUNE_BASE.number, true), &registry);
        begin(&mut engine, &registry, false);
        let mut step = act(&mut engine, &registry, Action::Pass);
        for _ in 0..32 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                    options
                        .iter()
                        .position(|option| {
                            option
                                .processing_label
                                .as_ref()
                                .is_some_and(|label| label.en.to_lowercase().contains("delete"))
                        })
                        .unwrap_or(0) as i32,
                ),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected retry fixture {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().turn, 0);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert_eq!(engine.committed().players[0].hand.len(), 3);
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().turn, 1);
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
    }
    #[test]
    fn synthetic_prevented_this_turn_deletion_expires_after_real_handoff() {
        let registry = synthetic_registry();
        let mut engine = Engine::new(with_base(IMMUNE_BASE.number, false), &registry);
        begin(&mut engine, &registry, false);
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().turn, 1);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        to_main(&mut engine, &registry);
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().turn, 0);
        to_main(&mut engine, &registry);
        assert_eq!(engine.committed().players[0].hand.len(), 3);
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
    }
}
