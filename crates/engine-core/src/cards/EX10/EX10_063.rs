//! EX10-063 Close（クローズ） — Tamer / Black / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1
//!     [Close] from your hand without paying the cost. Then, if you don't have a Digimon, you may play
//!     1 [Sunarizamon] from your trash without paying the cost.
//!   [All Turns] When effects trash any of your [Mineral] or [Rock] trait Digimon's digivolution
//!     cards, by suspending this Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q5173, Q5743, §15-7.

use crate::card_query::catalog::ex10_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_063::RETURN_GATE;
use crate::decision::prompt::catalog::ex10_063::SUSPEND_GATE;

/// The `[Start of Your Main Phase]` [Close]-from-hand play candidate (by name).
fn close_card(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// The "then" [Sunarizamon]-from-trash play candidate (by name).
fn sunarizamon_card(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_2.matches(&d)
}

fn play_sunari(ctx: &Ctx, p: Pid) -> RunResult {
    let has_digimon = ctx
        .game
        .battle(p)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon()));
    if has_digimon {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones(ctx, &[Zone::Trash], sunarizamon_card)
}

/// effect[0] `[Start of Your Main Phase]`: by returning this Tamer to the deck bottom, play 1 [Close]
/// from hand for free; then if you have no Digimon, play 1 [Sunarizamon] from trash for free.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Start of YOUR Main Phase]
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-4: paying the return cost is the player's choice, so the gate is the run's first
        // question. §15-7-5: whether a [Close] sits in hand to play is not part of the cost, so it is
        // read in the continuation.

        // The cost: return this Tamer to the deck bottom (Q5173 — the "then" plays ride this cost).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            Ok(
                match play_one_card_from_zones(ctx, &[Zone::Hand], close_card)? {
                    Outcome::Sequence(ops) => {
                        Outcome::then_sequence(ops, move |ctx, _| play_sunari(ctx, p))
                    }
                    Outcome::Nothing => play_sunari(ctx, p)?,
                    other => other,
                },
            )
        }),
    }),
};

fn own_mineral_rock_source_trashed(ctx: &Ctx) -> bool {
    matches!(&ctx.event, Event::DigivolutionCardTrashed { hosts }
        if hosts.iter().any(|(_, facts)| facts.owner == ctx.controller
            && (facts.matches_trait(&query::TRAIT_EXACT_3) || facts.matches_trait(&query::TRAIT_EXACT_4))))
}

const DIGIVOLUTION_CARD_TRASHED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(tamer) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed on an already-suspended / can't-suspend Tamer.
        if is_suspended(ctx.game, &tamer) || ctx.restricted(&tamer, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-063",
    name: "クローズ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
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
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 [Close] from your hand without paying the cost. Then, if you don't have a Digimon, you may play 1 [Sunarizamon] from your trash without paying the cost.",
                "【自分のメインフェイズ開始時】このテイマーをデッキの下に戻すことで、自分の手札から、「クローズ」1枚をコストを支払わずに登場できる。その後、自分のデジモンがいないなら、自分のトラッシュから、「スナリザモン」1枚をコストを支払わずに登場できる。",
                "【我方主要階段開始時】將此馴獸師放回卡組下面，從我方手牌中，1張「克洛茲」不需耗費消耗值即可登場。之後，若場上不存在我方的數碼寶貝，從我方廢卡區中，1張「沙蜥蝪獸」不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】可将此驯兽师放回到卡组的最下方，并可以从我方的手牌中，不支付费用登场1张“克洛兹”。此后，若我方的场上不存在数码宝贝，则可以从我方的废弃区中，不支付费用登场1张“沙蜥蜴兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When effects trash any of your [Mineral] or [Rock] trait Digimon's digivolution cards, by suspending this Tamer, gain 1 memory.",
                "【お互いのターン】特徴に「鉱物型」/「鉱石型」を持つ自分のデジモンの進化元が効果で破棄されたとき、このテイマーをレストさせることで、メモリー+1。",
                "【雙方回合】我方擁有「礦物型」/「礦石型」特徵的數碼寶貝的進化元因效果而被廢除時，使此馴獸師休息，記憶體+1。",
                "【双方的回合】当我方拥有“矿物型”/“矿石型”特征的数码宝贝进化源因效果被丢弃时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::DigivolutionCardTrashed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(own_mineral_rock_source_trashed)),
                stages: &DIGIVOLUTION_CARD_TRASHED_STAGES,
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

    static SUNARI: CardDef = CardDef {
        number: "T-SUNARI",
        name: "スナリザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] trashes iid 5's bottom digivolution card (drives DigivolutionCardTrashed).
    static PEELER: CardDef = CardDef {
        number: "T-PEELER",
        name: "Peelermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(5),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(5),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"リベレイター")
        );
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::StartOf(Phase::Main))
        );
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::DigivolutionCardTrashed)
        );
        assert!(CARD.effects.iter().any(|e| e.when == When::Security));
    }

    // [Start of Your Main Phase]: return this Tamer to the deck bottom, play a [Close] from hand for
    // free; with NO Digimon, also play a [Sunarizamon] from trash for free. Driven as a direct `run`
    // over a paused Ctx (the EX9-069 idiom for a `StartOf(Phase::Main)` box) asserting the ops.
    #[test]
    fn start_of_main_returns_plays_close_then_sunarizamon() {
        let reg = Registry::new(vec![&CARD, &SUNARI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-063"])); // the Close Tamer
        g.players[0].hand = vec!["EX10-063".into()]; // a [Close] to play from hand
        g.players[0].trash = vec!["T-SUNARI".into()]; // a [Sunarizamon] to play (no Digimon on field)
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-063".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[0].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::ReturnToDeckBottom { iid: 1, .. })),
                    "returns this Tamer to the deck bottom (the cost), got {ops:?}"
                );
                // The [Close] from hand + the [Sunarizamon] from trash both play for free.
                let free_plays = ops
                    .iter()
                    .filter(|o| {
                        matches!(
                            o,
                            crate::OpData::PlayCardFromZone {
                                payment: Payment::WithoutPaying,
                                ..
                            }
                        )
                    })
                    .count();
                assert_eq!(
                    free_plays, 2,
                    "plays [Close] (hand) + [Sunarizamon] (trash) for free, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // REVERT-PROOF for Q5173 / the no-Digimon gate: WITH a Digimon on the field, only the [Close]
    // (from hand) plays — the [Sunarizamon]-from-trash "then" clause is skipped.
    #[test]
    fn start_of_main_skips_sunarizamon_when_a_digimon_is_on_field() {
        let reg = Registry::new(vec![&CARD, &SUNARI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-063"]));
        g.players[0].battle.push(inst(2, &["T-SUNARI"])); // a Digimon on the field → skip the trash play
        g.players[0].hand = vec!["EX10-063".into()];
        g.players[0].trash = vec!["T-SUNARI".into()];
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-063".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[0].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::ReturnToDeckBottom { iid: 1, .. }))
                );
                let free_plays = ops
                    .iter()
                    .filter(|o| {
                        matches!(
                            o,
                            crate::OpData::PlayCardFromZone {
                                payment: Payment::WithoutPaying,
                                ..
                            }
                        )
                    })
                    .count();
                assert_eq!(
                    free_plays, 1,
                    "only the [Close] plays; the [Sunarizamon] clause is skipped"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // box #0 [Start of Your Main Phase] (real drive): the phase advance into Main returns the Tamer
    // to the deck bottom and free-plays the [Close] from hand + the [Sunarizamon] from trash.
    #[test]
    fn start_of_main_real_returns_plays_close_then_sunarizamon() {
        let reg = Registry::new(vec![&CARD, &SUNARI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 3;
        g.memory = 0; // both plays are free — memory must not move
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-063"])); // the Close Tamer
        g.players[0].hand = vec!["EX10-063".into()]; // a [Close] to play from hand
        g.players[0].trash = vec!["T-SUNARI".into()]; // a [Sunarizamon] to play (no Digimon on field)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the activating Tamer left the field (the return cost)"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("EX10-063"),
            "it went to the BOTTOM of the deck (index 0)"
        );
        assert!(c.players[0].hand.is_empty(), "the hand [Close] was played");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-063")),
            "a new [Close] Tamer is on the field"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SUNARI")),
            "the [Sunarizamon] was played out of the trash"
        );
        assert!(c.players[0].trash.is_empty());
        assert_eq!(c.memory, 0, "both plays were free");
    }

    #[test]
    fn declining_close_still_offers_the_independent_sunarizamon_tail() {
        let reg = Registry::new(vec![&CARD, &SUNARI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-063"]));
        g.players[0].hand = vec!["EX10-063".into()];
        g.players[0].trash = vec!["T-SUNARI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut cards = 0;
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => {
                    cards += 1;
                    e.answer_choice(Answer::Indices(if cards == 1 { vec![] } else { vec![0] }))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX10-063".to_string()),
            "Close was declined"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SUNARI"))
        );
    }

    // §15-7-5: no [Close] in hand to play, yet the return-cost gate is still offered — and the
    // "Then" [Sunarizamon] clause rides the paid cost all the same (裁決 61 / Q5173).
    #[test]
    fn the_return_gate_is_offered_with_no_close_in_hand() {
        let reg = Registry::new(vec![&CARD, &SUNARI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-063"])); // the Close Tamer
        g.players[0].hand = vec!["T-SUNARI".into()]; // nothing named [Close] in hand
        g.players[0].trash = vec!["T-SUNARI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&RETURN_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid — the Tamer left the field"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("EX10-063"),
            "it went to the bottom of the deck"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SUNARI")),
            "the 'Then' [Sunarizamon] clause still ran off the paid cost"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // box #2 [Security]: a checked [Close] plays itself to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-OPP"])); // the attacker
        g.players[0].security = vec!["EX10-063".into()];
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-063")),
            "the [Security] box played the Tamer for free"
        );
        assert!(c.players[0].security.is_empty(), "the security card left");
    }

    // [All Turns] DigivolutionCardTrashed: when a digivolution card of YOUR Digimon is trashed, by
    // suspending this Tamer, gain 1 memory. (Driven by an opponent Tamer peeling p0's under-card.)
    #[test]
    fn digivolution_trashed_suspends_tamer_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SUNARI, &OPP, &PEELER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (the reactor is [All Turns])
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // P0-view axis: p1 acts
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-063"])); // the Close Tamer (p0's)
        g.players[0].battle.push(inst(5, &["T-OPP", "T-SUNARI"])); // Mineral host; the trashed card has no qualifying trait
        g.players[1].battle.push(inst(9, &["T-PEELER"])); // p1 Tamer that peels p0's dv card
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // suspend-this-Tamer gate: yes
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert!(tamer.suspended, "the Close Tamer suspended as the cost");
        // memory moved +1 in p0's favour (mem is p0-signed): -3 → -2.
        assert_eq!(c.memory, mem_before + 1, "gained 1 memory");
    }

    // REVERT-PROOF: an OPPONENT's digivolution card being trashed does NOT trigger (owner gate).
    #[test]
    fn opponent_digivolution_trashed_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &SUNARI, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-063"]));
        g.players[1].battle.push(inst(2, &[OPP.number]));
        let no: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-063".into()),
            0,
            crate::LiveEvent::DigivolutionCardTrashed {
                hosts: vec![(2, crate::CardAtEvent::capture(&g, &reg, 2).expect("host"))],
            },
            When::DigivolutionCardTrashed,
            None,
            None,
            None,
            &no,
            0,
        );
        assert!(
            !own_mineral_rock_source_trashed(&ctx),
            "an opponent's digivolution-card trash never triggers this box"
        );
    }
}
