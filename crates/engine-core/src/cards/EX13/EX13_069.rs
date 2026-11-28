//! EX13-069 Rina Shinomiya / 四ノ宮リナ — tamer; blue; Lv.None; DP None; play cost 3.
//! Form: None; Attribute: None; Traits: CS.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] If you have a Digimon with [Veemon] or [Veedramon] in its name, gain 1 memory.[Your Turn] When any of your Digimon unsuspend, by suspending this Tamer, ＜Draw 1＞. After, 1 of your Digimon may digivolve into a Digimon card with [Veedramon] in its name in the hand with the cost reduced by 2.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】名称に「ブイモン」/「ブイドラモン」を含む自分のデジモンがいるなら、メモリー+1。【自分のターン】自分のデジモンがアクティブになったとき、このテイマーをレストさせることで、≪1ドロー≫。さらに、自分のデジモン1体を手札の名称に「ブイドラモン」を含むデジモンカードに支払うコスト-2で進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】若場上存在我方名稱包含「V仔獸」/「V龍獸」的數碼寶貝，記憶體+1。【我方回合】我方數碼寶貝為活動狀態時，使此馴獸師休息，《1抽》。而且，我方1隻數碼寶貝可以耗費消耗值-2進化成手牌中名稱包含「V龍獸」的數碼寶貝卡。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】若我方场上存在名称中包含“V仔兽”/“V龙兽”的数码宝贝，则内存值+1。
//! ※名称中包含“XV兽”的数码宝贝也作为效果对象
//! 【我方的回合】当我方的数码宝贝转换为活跃状态时，可将此驯兽师转换为休息状态，并《抽1张卡》。接着，可以将我方1只数码宝贝以需支付的费用-2进化成手牌中的名称中包含“V龙兽”的数码宝贝卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7437, Q7438, Q7439.
use crate::card_query::catalog::ex13_069 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_069::*;

fn evolve(ctx: &Ctx) -> RunResult {
    common::digivolve_one_from_hand_step(
        ctx,
        Payment::PrintedCost { discount: 2 },
        &crate::effect_evolution::catalog::ex13_069::RESPECT,
        |c| c.is_digimon_card() && c.matches_name(&query::EVOLVE),
        &EVOLVE,
        &HOST,
        &EVOLVE,
    )
}

static DRAW_EVOLVE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::then_sequence(
            vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }],
            |ctx, _| evolve(ctx),
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX13-069",
    name: "四ノ宮リナ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::CS],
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
                "[Start of Your Main Phase] If you have a Digimon with [Veemon] or [Veedramon] in its name, gain 1 memory.",
                "【自分のメインフェイズ開始時】名称に「ブイモン」/「ブイドラモン」を含む自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方名稱包含「V仔獸」/「V龍獸」的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在名称中包含“V仔兽”/“V龙兽”的数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon unsuspend, by suspending this Tamer, ＜Draw 1＞. After, 1 of your Digimon may digivolve into a Digimon card with [Veedramon] in its name in the hand with the cost reduced by 2.",
                "【自分のターン】自分のデジモンがアクティブになったとき、このテイマーをレストさせることで、≪1ドロー≫。さらに、自分のデジモン1体を手札の名称に「ブイドラモン」を含むデジモンカードに支払うコスト-2で進化できる。",
                "【我方回合】我方數碼寶貝為活動狀態時，使此馴獸師休息，《1抽》。而且，我方1隻數碼寶貝可以耗費消耗值-2進化成手牌中名稱包含「V龍獸」的數碼寶貝卡。",
                "【我方的回合】当我方的数码宝贝转换为活跃状态时，可将此驯兽师转换为休息状态，并《抽1张卡》。接着，可以将我方1只数码宝贝以需支付的费用-2进化成手牌中的名称中包含“V龙兽”的数码宝贝卡牌。",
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
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        if ctx.all_digimons(Filter::your_digimon()).iter().any(|iid| {
                            ctx.matches_name(iid, &query::VEEMON)
                                || ctx.matches_name(iid, &query::VEEDRAMON)
                        }) {
                            Outcome::Sequence(vec![Op::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            }])
                        } else {
                            Outcome::Nothing
                        },
                    )
                },
            },
        ),
        Effect::staged(
            When::WhenUnsuspended,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::Unsuspended{members}if members.iter().any(|m|m.facts.owner==ctx.controller&&m.facts.is_digimon)),
                )),
                stages: &DRAW_EVOLVE,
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
    fn settle<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
        evolve: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if !evolve
                && matches!(decision.kind, DecisionKind::Optional { .. })
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseDigimon { .. } | DecisionKind::ChooseCards { .. }
                )
                && decision
                    .prompt
                    .effect_ref
                    .as_ref()
                    .is_some_and(|f| f.card == CARD.number && f.id == "main-2")
            {
                Answer::Optional(None)
            } else if decision.prompt.intent == PickIntent::Block {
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

    const SMALL: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T541-069-SMALL", "ブイモン", 3)
    };
    const HOST: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T541-069-HOST", "Other host", 4)
    };
    static WRONG_HOST: CardDef = CardDef {
        number: "T541-069-WRONG-HOST",
        colors: &[Color::Red],
        ..HOST
    };
    static WRONG_NAME: CardDef = CardDef {
        number: "T541-069-WRONG-NAME",
        name: "Other",
        ..SMALL
    };
    static VEE_NAME: CardDef = CardDef {
        number: "T541-069-VEE-NAME",
        name: "エアロブイドラモン",
        ..SMALL
    };
    const EVOLVE5: CardDef = CardDef {
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T541-069-EVOLVE5", "エアロブイドラモン", 5)
    };
    static WRONG_EVOLVE: CardDef = CardDef {
        number: "T541-069-WRONG-EVOLVE",
        name: "Other",
        ..EVOLVE5
    };
    static RESET: CardDef = CardDef {
        number: "T541-069-RESET",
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
                        ctx.all_digimons(Filter::any_digimon().max_level(3).suspended(true))
                            .into_iter()
                            .map(|iid| Op::Unsuspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn real_main_start_reads_the_current_own_veemon_or_veedramon_name_and_own_turn() {
        for candidate in [&SMALL, &VEE_NAME, &WRONG_NAME] {
            let registry = Registry::new(vec![&CARD, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                for own in [false, true] {
                    for own_digi in [false, true] {
                        let actor = if own { seat } else { 1 - seat };
                        let mut g = setup(actor);
                        g.phase = Phase::Breeding;
                        g.memory = if actor == 0 { 5 } else { -5 };
                        g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                        g.players[if own_digi { seat } else { 1 - seat }]
                            .battle
                            .push(Instance::new(1, vec![candidate.number.into()]));
                        let mut e = Engine::new(g, &registry);
                        let step = input(&mut e, &registry, Ok(Action::AdvancePhase));
                        settle(&mut e, &registry, step, false, false);
                        assert_eq!(
                            crate::memory_from(e.committed(), seat),
                            (if own { 5 } else { -5 })
                                + i32::from(
                                    own && own_digi && candidate.number != WRONG_NAME.number
                                )
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn real_unsuspend_pays_then_draws_before_another_eligible_host_can_evolve_and_respects_discount_prohibition()
     {
        let blocker = &crate::cards::card_bt5_021::CARD;
        for source in [&HOST, &WRONG_HOST] {
            for destination in [&EVOLVE5, &WRONG_EVOLVE] {
                let registry = Registry::new(vec![
                    &CARD,
                    &SMALL,
                    source,
                    destination,
                    &RESET,
                    blocker,
                    &FILL,
                    &SEC,
                ]);
                for seat in 0..2 {
                    for own in [false, true] {
                        for rested in [false, true] {
                            for no_discount in [false, true] {
                                for accept in [false, true] {
                                    for evo in [false, true] {
                                        let actor = if own { seat } else { 1 - seat };
                                        let mut g = setup(actor);
                                        g.players[seat].battle = vec![
                                            Instance::new(1, vec![SMALL.number.into()])
                                                .with_suspended(true),
                                            Instance::new(2, vec![source.number.into()]),
                                            Instance::new(9, vec![CARD.number.into()])
                                                .with_suspended(rested),
                                        ];
                                        g.players[actor]
                                            .battle
                                            .push(Instance::new(8, vec![RESET.number.into()]));
                                        g.players[seat].hand = vec![destination.number.into()];
                                        if no_discount {
                                            g.players[1 - seat].battle.push(Instance::new(
                                                20,
                                                vec![blocker.number.into()],
                                            ))
                                        }
                                        let mut e = Engine::new(g, &registry);
                                        let step = input(
                                            &mut e,
                                            &registry,
                                            Ok(Action::ActivateMain { iid: 8 }),
                                        );
                                        settle(&mut e, &registry, step, accept, evo);
                                        let paid = own && !rested && accept;
                                        let evolved = paid
                                            && evo
                                            && source.number == HOST.number
                                            && destination.number == EVOLVE5.number;
                                        assert_eq!(
                                            e.committed().players[seat]
                                                .battle
                                                .iter()
                                                .find(|i| i.iid == 2)
                                                .unwrap()
                                                .stack()
                                                .len(),
                                            if evolved { 2 } else { 1 }
                                        );
                                        assert_eq!(
                                            e.committed().players[seat].deck.len(),
                                            24 - usize::from(paid) - usize::from(evolved),
                                            "seat{seat} own{own} rested{rested} no_discount{no_discount} accept{accept} evo{evo} source{} destination{}",
                                            source.number,
                                            destination.number
                                        );
                                        assert_eq!(
                                            crate::memory_from(e.committed(), seat),
                                            (if own { 10 } else { -10 })
                                                - if evolved {
                                                    if no_discount { 3 } else { 1 }
                                                } else {
                                                    0
                                                }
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
            }
        }
    }
    const EVOLVE4: CardDef = CardDef {
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        colors: &[Color::Blue],
        ..body("T541-069-EVOLVE4", "ブイドラモン", 4)
    };
    static EVOLVE6_COST4: CardDef = CardDef {
        number: "T541-069-NEXT",
        colors: &[Color::Blue],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..body("T541-069-NEXT", "エアロブイドラモン", 5)
    };
    #[test]
    fn q7439_two_rinas_resolve_two_complete_evolutions_in_order_without_combining_the_discounts() {
        let registry = Registry::new(vec![
            &CARD,
            &SMALL,
            &EVOLVE4,
            &EVOLVE6_COST4,
            &RESET,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![SMALL.number.into()]).with_suspended(true),
                Instance::new(9, vec![CARD.number.into()]),
                Instance::new(10, vec![CARD.number.into()]),
                Instance::new(8, vec![RESET.number.into()]),
            ];
            g.players[seat].hand = vec![EVOLVE4.number.into(), EVOLVE6_COST4.number.into()];
            let mut e = Engine::new(g, &registry);
            let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 8 }));
            settle(&mut e, &registry, step, true, true);
            let host = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap();
            assert_eq!(host.stack().len(), 3);
            assert_eq!(
                host.stack_top().map(String::as_str),
                Some(EVOLVE6_COST4.number)
            );
            assert_eq!(crate::memory_from(e.committed(), seat), 7);
            assert_eq!(e.committed().players[seat].deck.len(), 20);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .filter(|i| i.iid == 9 || i.iid == 10)
                    .all(|i| i.suspended)
            );
        }
    }
    #[test]
    fn a_real_security_attack_plays_this_tamer_without_paying() {
        let registry = Registry::new(vec![&CARD, &SMALL, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![SMALL.number.into()])];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            settle(&mut e, &registry, step, true, true);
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
