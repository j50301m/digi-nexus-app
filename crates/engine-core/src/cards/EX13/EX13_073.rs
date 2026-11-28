//! EX13-073 Tai Kamiya & Matt Ishida / 八神太一＆石田ヤマト — tamer; black / purple; Lv.None; DP None; play cost 4.
//! Form: None; Attribute: None; Traits: アドベンチャー.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] If you have an [ADVENTURE] trait Digimon, gain 1 memory.[Your Turn] When your [ADVENTURE] trait Digimon or Tamers are played, by suspending this Tamer, ＜Draw 1＞ and trash 1 card in your hand.[All Turns] All of your level 5 or higher [ADVENTURE] trait Digimon gain ＜Rush＞ and ＜Blocker＞.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】特徴「アドベンチャー」を持つ自分のデジモンがいるなら、メモリー+1。【自分のターン】特徴「アドベンチャー」を持つ自分のデジモン/テイマーが登場したとき、このテイマーをレストさせることで、≪1ドロー≫し、自分の手札1枚を破棄する。【お互いのターン】特徴「アドベンチャー」を持つLv.5以上の自分のデジモン全ては≪速攻≫と≪ブロッカー≫を得る。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】若場上存在我方擁有「大冒險」特徵的數碼寶貝，記憶體+1。【我方回合】我方擁有「大冒險」特徵的數碼寶貝/馴獸師登場時，使此馴獸師休息，《1抽》、廢除我方手牌1張。【雙方回合】我方擁有「大冒險」特徵Lv.5以上的數碼寶貝全體獲得《速攻》和《格擋》。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】若我方场上存在拥有“大冒险”特征的数码宝贝，则内存值+1。
//! 【我方的回合】当我方拥有“大冒险”特征的数码宝贝/驯兽师登场时，可将此驯兽师转换为休息状态，并《抽1张卡》，且丢弃我方的1张手牌。
//! 【双方的回合】我方所有拥有“大冒险”特征且Lv.5或更高等级的数码宝贝获得《速攻》和《阻挡者》效果。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7452.
use crate::card_query::catalog::ex13_073 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_073::*;

static PLAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| common::draw_one_then_trash_one(ctx)),
});
static PLAYED: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: Some(EffectCondition::AtTrigger(|ctx| {
        ctx.event.plays().iter().any(|p| {
            p.player == ctx.controller
                && (p.is_digimon || p.is_tamer)
                && p.facts
                    .as_ref()
                    .is_some_and(|f| f.matches_trait(&query::PLAYED))
        })
    })),
    stages: &PLAY_STAGE,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-073",
    name: "八神太一＆石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::ADVENTURE],
    effect_texts: &[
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
                "[Start of Your Main Phase] If you have an [ADVENTURE] trait Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴「アドベンチャー」を持つ自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方擁有「大冒險」特徵的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在拥有“大冒险”特征的数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your [ADVENTURE] trait Digimon or Tamers are played, by suspending this Tamer, ＜Draw 1＞ and trash 1 card in your hand.",
                "【自分のターン】特徴「アドベンチャー」を持つ自分のデジモン/テイマーが登場したとき、このテイマーをレストさせることで、≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【我方回合】我方擁有「大冒險」特徵的數碼寶貝/馴獸師登場時，使此馴獸師休息，《1抽》、廢除我方手牌1張。",
                "【我方的回合】当我方拥有“大冒险”特征的数码宝贝/驯兽师登场时，可将此驯兽师转换为休息状态，并《抽1张卡》，且丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-3",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] All of your level 5 or higher [ADVENTURE] trait Digimon gain ＜Rush＞ and ＜Blocker＞.",
                "【お互いのターン】特徴「アドベンチャー」を持つLv.5以上の自分のデジモン全ては≪速攻≫と≪ブロッカー≫を得る。",
                "【雙方回合】我方擁有「大冒險」特徵Lv.5以上的數碼寶貝全體獲得《速攻》和《格擋》。",
                "【双方的回合】我方所有拥有“大冒险”特征且Lv.5或更高等级的数码宝贝获得《速攻》和《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[3],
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
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        if ctx
                            .all_digimons(Filter::your_digimon().with_trait(&query::MAIN))
                            .is_empty()
                        {
                            Outcome::Nothing
                        } else {
                            Outcome::Sequence(vec![Op::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            }])
                        },
                    )
                },
            },
        ),
        PLAYED.at(When::WhenPlayed),
        PLAYED.at(When::WhenTamerPlayed),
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|c| {
            c.is_digimon() && c.is_level_at_least(5) && query::AURA.matches(c)
        }),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Rush),
                Modifier::Keyword(Property::Blocker),
            ],
        },
    }],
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
            } else if let DecisionKind::ChooseCards { options, .. } = decision.kind.selection_kind()
            {
                Answer::Indices(vec![
                    options.iter().position(|c| c == FILL.number).unwrap_or(0),
                ])
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    const ADV: CardDef = CardDef {
        colors: &[Color::Black],
        traits: &[TypeTrait::ADVENTURE],
        play_cost: CardNumber::new(0),
        ..body("T541-073-ADV", "Adventure", 5)
    };
    static LOW: CardDef = CardDef {
        number: "T541-073-LOW",
        level: CardNumber::new(4),
        ..ADV
    };
    static WRONG: CardDef = CardDef {
        number: "T541-073-WRONG",
        traits: &[],
        ..ADV
    };
    static TAMER: CardDef = CardDef {
        number: "T541-073-TAMER",
        card_type: CardType::Tamer,
        dp: CardNumber::ABSENT,
        ..ADV
    };
    static OPTION: CardDef = CardDef {
        number: "T541-073-OPTION",
        card_type: CardType::Option,
        dp: CardNumber::ABSENT,
        level: CardNumber::ABSENT,
        ..ADV
    };
    static RESET: CardDef = CardDef {
        number: "T541-073-RESET",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.game
                            .battle(ctx.controller)
                            .filter(|i| i.suspended())
                            .filter(|i| {
                                top_card_def(ctx.game, ctx.registry, i.iid())
                                    .is_some_and(|c| c.is_tamer())
                            })
                            .map(|i| Op::Unsuspend { iid: i.iid() })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_main_start_requires_an_own_adventure_digimon_and_the_owners_main_phase() {
        for candidate in [&ADV, &LOW, &WRONG, &TAMER] {
            let registry = Registry::new(vec![&CARD, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                for own_turn in [false, true] {
                    for own_target in [false, true] {
                        let actor = if own_turn { seat } else { 1 - seat };
                        let mut g = setup(actor);
                        g.phase = Phase::Breeding;
                        g.memory = if actor == 0 { 5 } else { -5 };
                        g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                        g.players[if own_target { seat } else { 1 - seat }]
                            .battle
                            .push(Instance::new(1, vec![candidate.number.into()]));
                        let mut e = Engine::new(g, &registry);
                        let step = input(&mut e, &registry, Ok(Action::AdvancePhase));
                        finish(&mut e, &registry, step, false);
                        let gained = own_turn
                            && own_target
                            && candidate.card_type == CardType::Digimon
                            && candidate.number != WRONG.number;
                        assert_eq!(
                            crate::memory_from(e.committed(), seat),
                            (if own_turn { 5 } else { -5 }) + i32::from(gained)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn actual_own_digimon_or_tamer_play_can_pay_then_draw_and_trash_but_options_and_wrong_traits_do_not()
     {
        for candidate in [&ADV, &LOW, &WRONG, &TAMER, &OPTION] {
            let registry = Registry::new(vec![&CARD, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                for own in [false, true] {
                    for rested in [false, true] {
                        for accept in [false, true] {
                            let actor = if own { seat } else { 1 - seat };
                            let mut g = setup(actor);
                            g.players[seat].battle = vec![
                                Instance::new(9, vec![CARD.number.into()]).with_suspended(rested),
                            ];
                            g.players[actor].hand = vec![candidate.number.into()];
                            if candidate.card_type == CardType::Option && !own {
                                g.players[actor].battle.push(
                                    Instance::new(8, vec![CARD.number.into()]).with_suspended(true),
                                );
                            }
                            let mut e = Engine::new(g, &registry);
                            let action = if candidate.card_type == CardType::Option {
                                Action::UseOption {
                                    player: actor,
                                    hand_idx: 0,
                                }
                            } else {
                                Action::PlayFromHand {
                                    player: actor,
                                    idx: 0,
                                }
                            };
                            let step = input(&mut e, &registry, Ok(action));
                            finish(&mut e, &registry, step, accept);
                            let paid = own
                                && !rested
                                && accept
                                && candidate.number != WRONG.number
                                && candidate.card_type != CardType::Option;
                            assert_eq!(
                                e.committed().players[seat].deck.len(),
                                24 - usize::from(paid)
                            );
                            assert_eq!(
                                e.committed().players[seat]
                                    .trash
                                    .iter()
                                    .filter(|c| c.as_str() == FILL.number)
                                    .count(),
                                usize::from(paid)
                            );
                            assert_eq!(
                                e.committed().players[seat]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 9)
                                    .unwrap()
                                    .suspended,
                                rested || paid
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn q7452_self_play_also_can_pay_and_an_unsuspended_tamer_can_trigger_again_in_the_same_turn() {
        let registry = Registry::new(vec![&CARD, &ADV, &RESET, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut e, &registry, step, true);
            assert!(e.committed().players[seat].battle[0].suspended);
            assert_eq!(e.committed().players[seat].deck.len(), 23);
            assert_eq!(e.committed().players[seat].trash.len(), 1);
            assert_eq!(crate::memory_from(e.committed(), seat), 6);
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(9, vec![CARD.number.into()]),
                Instance::new(8, vec![RESET.number.into()]),
            ];
            g.players[seat].hand = vec![ADV.number.into(); 3];
            let mut e = Engine::new(g, &registry);
            for _ in 0..2 {
                let step = input(
                    &mut e,
                    &registry,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &registry, step, true);
            }
            assert_eq!(e.committed().players[seat].deck.len(), 23);
            let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 8 }));
            finish(&mut e, &registry, step, true);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut e, &registry, step, true);
            assert_eq!(e.committed().players[seat].deck.len(), 22);
        }
    }
    static WEAK: CardDef = CardDef {
        dp: CardNumber::new(2000),
        ..body("T541-073-WEAK", "Weak", 3)
    };
    static READY: CardDef = CardDef {
        number: "T541-073-READY",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::opponent_digimon().min_level(5))
                            .into_iter()
                            .map(|iid| Op::Unsuspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static REMOVE: CardDef = CardDef {
        number: "T541-073-REMOVE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.game
                            .battle(1 - ctx.controller)
                            .filter(|i| {
                                top_card_def(ctx.game, ctx.registry, i.iid())
                                    .is_some_and(|c| c.is_tamer())
                            })
                            .map(|i| Op::ReturnToHand { iid: i.iid() })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn the_aura_grants_rush_for_a_real_fresh_attack_and_blocker_on_the_other_turn_then_ends_when_the_source_leaves()
     {
        let registry = Registry::new(vec![
            &CARD, &ADV, &LOW, &WRONG, &TAMER, &WEAK, &READY, &REMOVE, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(9, vec![CARD.number.into()]),
                Instance::new(2, vec![LOW.number.into()]),
                Instance::new(3, vec![WRONG.number.into()]),
                Instance::new(4, vec![TAMER.number.into()]),
            ];
            g.players[seat].hand = vec![ADV.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![WEAK.number.into()]),
                Instance::new(7, vec![READY.number.into()]),
                Instance::new(8, vec![REMOVE.number.into()]),
            ];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut e, &registry, step, false);
            let child = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some(ADV.number))
                .unwrap()
                .iid;
            for iid in [2, 3, 4] {
                assert!(!crate::has_keyword(
                    e.committed(),
                    &registry,
                    iid,
                    Property::Rush
                ));
            }
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: child,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &registry, step, false);
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            let step = input(&mut e, &registry, Ok(Action::Pass));
            finish(&mut e, &registry, step, false);
            assert!(crate::has_keyword(
                e.committed(),
                &registry,
                child,
                Property::Blocker
            ));
            let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 7 }));
            finish(&mut e, &registry, step, false);
            let mut step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            let mut blocked = false;
            for _ in 0..32 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let choice = if d.prompt.intent == PickIntent::Block {
                    blocked = true;
                    Answer::Iids(vec![child])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &registry, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(blocked);
            assert_eq!(e.committed().players[seat].security.len(), 5);
            let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 8 }));
            finish(&mut e, &registry, step, false);
            for kw in [Property::Rush, Property::Blocker] {
                assert!(!crate::has_keyword(e.committed(), &registry, child, kw));
            }
        }
    }
    #[test]
    fn real_security_play_can_trigger_its_own_draw_and_trash_only_on_the_owners_turn() {
        let registry = Registry::new(vec![&CARD, &ADV, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![ADV.number.into()])];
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
            assert_eq!(e.committed().players[seat].battle.len(), 1);
            assert!(!e.committed().players[seat].battle[0].suspended);
            assert_eq!(e.committed().players[seat].deck.len(), 24);
        }
    }
}
