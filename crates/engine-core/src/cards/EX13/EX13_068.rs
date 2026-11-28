//! EX13-068 Takato Matsuki / 松田啓人 — tamer; red; Lv.None; DP None; play cost 4.
//! Form: None; Attribute: None; Traits: .
//! Digivolve: [].
//! effect (en): [Start of Your Turn] If you have 2 or less memory, set it to 3.[Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 [Takato Matsuki] from your hand without paying the cost. After, if you don't have a Digimon, you may play 1 [Guilmon] from your trash without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のターン開始時】メモリーが2以下なら、3にする。【自分のメインフェイズ開始時】このテイマーをデッキの下に戻すことで、自分の手札から、「松田啓人」1枚をコストを支払わず登場できる。さらに、自分のデジモンがいないなら、自分のトラッシュから、「ギルモン」1枚をコストを支払わず登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方回合開始時】若記憶體在2以下，增加至3。【我方主要階段開始時】將此馴獸師放回卡組下面，從我方手牌中，1張「松田啟人」不需耗費消耗值即可登場。而且，若場上不存在我方的數碼寶貝，從我方廢卡區中，1張「基爾獸」不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的回合开始时】若内存值不多于2，则将内存值变为3。
//! 【我方的主要阶段开始时】可将此驯兽师放回到卡组最下方，并可以从我方的手牌中，不支付费用登场1张“松田启人”。接着，若我方的场上不存在数码宝贝，则可以从我方的废弃区中，不支付费用登场1张“基尔兽”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7436.
use crate::card_query::catalog::ex13_068 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_068::*;

fn guilmon(ctx: &Ctx) -> RunResult {
    if !ctx.all_digimons(Filter::your_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    let op = common::pick_free_play_from_zones_offered(
        ctx,
        &[Zone::Trash],
        |c| {
            c.matches_name(&query::GUILMON)
                && common::PlayUsePermission::PlayOnly.action_for(c).is_some()
        },
        &GUILMON,
    )?;
    Ok(ops_or_nothing(op.into_iter().collect()))
}
static REPLACE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN),
    payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
    benefit: &EffectStage::Process(|ctx, _| {
        let op = common::pick_free_play_from_zones_offered(
            ctx,
            &[Zone::Hand],
            |c| {
                c.matches_name(&query::TAKATO)
                    && common::PlayUsePermission::PlayOnly.action_for(c).is_some()
            },
            &TAKATO,
        )?;
        if let Some(op) = op {
            Ok(Outcome::then_sequence(vec![op], |ctx, _| guilmon(ctx)))
        } else {
            guilmon(ctx)
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX13-068",
    name: "松田啓人",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】若記憶體在2以下，增加至3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 [Takato Matsuki] from your hand without paying the cost. After, if you don't have a Digimon, you may play 1 [Guilmon] from your trash without paying the cost.",
                "【自分のメインフェイズ開始時】このテイマーをデッキの下に戻すことで、自分の手札から、「松田啓人」1枚をコストを支払わず登場できる。さらに、自分のデジモンがいないなら、自分のトラッシュから、「ギルモン」1枚をコストを支払わず登場できる。",
                "【我方主要階段開始時】將此馴獸師放回卡組下面，從我方手牌中，1張「松田啟人」不需耗費消耗值即可登場。而且，若場上不存在我方的數碼寶貝，從我方廢卡區中，1張「基爾獸」不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】可将此驯兽师放回到卡组最下方，并可以从我方的手牌中，不支付费用登场1张“松田启人”。接着，若我方的场上不存在数码宝贝，则可以从我方的废弃区中，不支付费用登场1张“基尔兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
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
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(if ctx.memory_for(ctx.controller) <= 2 {
                        Outcome::Sequence(vec![Op::SetMemory {
                            player: ctx.controller,
                            value: 3,
                        }])
                    } else {
                        Outcome::Nothing
                    })
                },
            },
        ),
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &REPLACE,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if let DecisionKind::ChooseReaction { options } = decision.kind.selection_kind()
            {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    const TAKATO: CardDef = CardDef {
        number: "T541-068-TAKATO",
        name: "松田啓人",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static WRONG: CardDef = CardDef {
        number: "T541-068-WRONG",
        name: "松田啓人＆ギルモン",
        ..TAKATO
    };
    const GUILMON: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    }]))
                },
            },
        )],
        ..body("T541-068-GUILMON", "ギルモン", 3)
    };
    static OTHER: CardDef = CardDef {
        number: "T541-068-OTHER",
        name: "Other",
        effects: &[],
        ..GUILMON
    };
    static IMMUNE: CardDef = CardDef {
        number: "T541-068-IMMUNE",
        card_type: CardType::Tamer,
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|c| c.is_tamer()),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::ReturnByEffects)],
            },
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn real_own_turn_opening_sets_only_low_memory_to_three_and_never_changes_the_other_players_turn()
     {
        let registry = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for own in [false, true] {
                for memory in [0, 2, 3, 5] {
                    let actor = if own { seat } else { 1 - seat };
                    let mut g = setup(actor);
                    g.phase = Phase::Unsuspend;
                    g.memory = if actor == 0 { memory } else { -memory };
                    g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(Action::AdvancePhase));
                    finish(&mut e, &registry, step, false);
                    assert_eq!(
                        crate::memory_from(e.committed(), seat),
                        if own { memory.max(3) } else { -memory }
                    );
                }
            }
        }
    }
    #[test]
    fn q7436_real_main_start_requires_the_return_payment_before_either_optional_play() {
        let registry = Registry::new(vec![
            &CARD, &TAKATO, &WRONG, &GUILMON, &OTHER, &IMMUNE, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for own in [false, true] {
                for hand in [0, 1, 2] {
                    for digi in [false, true] {
                        for immune in [false, true] {
                            for accept in [false, true] {
                                let actor = if own { seat } else { 1 - seat };
                                let mut g = setup(actor);
                                g.phase = Phase::Breeding;
                                g.memory = if actor == 0 { 5 } else { -5 };
                                g.players[seat].battle =
                                    vec![Instance::new(9, vec![CARD.number.into()])];
                                if digi {
                                    g.players[seat]
                                        .battle
                                        .push(Instance::new(1, vec![OTHER.number.into()]))
                                }
                                if immune {
                                    g.players[seat]
                                        .battle
                                        .push(Instance::new(8, vec![IMMUNE.number.into()]))
                                }
                                if hand != 0 {
                                    g.players[seat].hand = vec![
                                        if hand == 1 {
                                            TAKATO.number
                                        } else {
                                            WRONG.number
                                        }
                                        .into(),
                                    ]
                                }
                                g.players[seat].trash = vec![GUILMON.number.into()];
                                let mut e = Engine::new(g, &registry);
                                let step = input(&mut e, &registry, Ok(Action::AdvancePhase));
                                finish(&mut e, &registry, step, accept);
                                let paid = own && accept && !immune;
                                let takato = paid && hand == 1;
                                let guilmon = paid && !digi;
                                assert_eq!(
                                    e.committed().players[seat]
                                        .battle
                                        .iter()
                                        .any(|i| i.iid == 9),
                                    !paid
                                );
                                assert_eq!(
                                    e.committed().players[seat]
                                        .battle
                                        .iter()
                                        .filter(|i| i.stack_top().map(String::as_str)
                                            == Some(TAKATO.number))
                                        .count(),
                                    usize::from(takato)
                                );
                                assert_eq!(
                                    e.committed().players[seat]
                                        .battle
                                        .iter()
                                        .filter(|i| i.stack_top().map(String::as_str)
                                            == Some(GUILMON.number))
                                        .count(),
                                    usize::from(guilmon)
                                );
                                assert_eq!(
                                    crate::memory_from(e.committed(), seat),
                                    (if own { 5 } else { -5 })
                                        + i32::from(takato)
                                        + 2 * i32::from(guilmon)
                                );
                                assert_eq!(
                                    e.committed().players[seat].deck.len(),
                                    24 + usize::from(paid)
                                );
                                if paid {
                                    assert_eq!(
                                        e.committed().players[seat]
                                            .deck
                                            .first()
                                            .map(|card| card.as_str()),
                                        Some(CARD.number)
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn declining_the_replacement_takato_after_payment_still_allows_guilmon() {
        let registry = Registry::new(vec![&CARD, &TAKATO, &GUILMON, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.phase = Phase::Breeding;
            g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
            g.players[seat].hand = vec![TAKATO.number.into()];
            g.players[seat].trash = vec![GUILMON.number.into()];
            let mut e = Engine::new(g, &registry);
            let mut step = input(&mut e, &registry, Ok(Action::AdvancePhase));
            for _ in 0..48 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let skip = matches!(d.kind.selection_kind(), DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|card| card == TAKATO.number));
                let choice = if skip && matches!(d.kind, DecisionKind::Optional { .. }) {
                    Answer::Optional(None)
                } else if let DecisionKind::ChoosePendingEffect { .. } = d.kind.selection_kind() {
                    Answer::Number(0)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &registry, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(e.committed().players[seat].hand, [TAKATO.number]);
            assert_eq!(e.committed().players[seat].battle.len(), 1);
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(GUILMON.number)
            );
        }
    }
    #[test]
    fn a_real_security_attack_plays_this_tamer_without_paying() {
        let registry = Registry::new(vec![&CARD, &OTHER, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![OTHER.number.into()])];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &registry, step, true);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
            );
            assert_eq!(crate::memory_from(e.committed(), 1 - seat), 10);
        }
    }
}
