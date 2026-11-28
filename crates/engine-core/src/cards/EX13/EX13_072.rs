//! EX13-072 Kota Domoto / 堂本コータ — tamer; black; Lv.None; DP None; play cost 4.
//! Form: None; Attribute: None; Traits: クロニクル.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] By trashing 1 [Chronicle] trait card from your hand, ＜Draw 1＞ and gain 1 memory.[Your Turn] When one of your [Chronicle] trait Digimon attacks, by suspending this Tamer, you may use 1 [X Antibody] or 1 Option card with the [Chronicle] trait from your hand with the cost reduced by 1.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】自分の手札から、特徴「クロニクル」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。【自分のターン】特徴「クロニクル」を持つ自分のデジモンがアタックしたとき、このテイマーをレストさせることで、自分の手札から、「X抗体」か特徴「クロニクル」を持つオプションカード1枚を支払うコスト-1で使用できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】從我方手牌中，廢除1張擁有「編年史」特徵的卡片，《1抽》、記憶體+1。【我方回合】我方擁有「編年史」特徵的數碼寶貝攻擊時，使此馴獸師休息，從我方手牌中，1張「X抗體」或擁有「編年史」特徵的行動卡耗費消耗值-1即可使用。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“Chronicle”特征的卡牌，并《抽1张卡》，且内存值+1。
//! 【我方的回合】当我方拥有“Chronicle”特征的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，以需支付的费用-1使用1张“X抗体”或拥有“Chronicle”特征的选项卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7451.
use crate::card_query::catalog::ex13_072 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_072::*;

static DRAW: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, c| query::TRASH.matches(&c),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST_CARD,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 1,
            },
            Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    }),
});
static USE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut ops = Vec::new();
        common::play_or_use_discounted_step(
            ctx,
            &mut ops,
            common::PlayUsePermission::UseOnly,
            |c| {
                c.is_option_card()
                    && (c.matches_option_name(&query::X) || query::OPTION.matches(&c))
            },
            1,
            &OPTION,
        )?;
        Ok(ops_or_nothing(ops))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX13-072",
    name: "堂本コータ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::CHRONICLE],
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
                "[Start of Your Main Phase] By trashing 1 [Chronicle] trait card from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴「クロニクル」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「編年史」特徵的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“Chronicle”特征的卡牌，并《抽1张卡》，且内存值+1。",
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
                "[Your Turn] When one of your [Chronicle] trait Digimon attacks, by suspending this Tamer, you may use 1 [X Antibody] or 1 Option card with the [Chronicle] trait from your hand with the cost reduced by 1.",
                "【自分のターン】特徴「クロニクル」を持つ自分のデジモンがアタックしたとき、このテイマーをレストさせることで、自分の手札から、「X抗体」か特徴「クロニクル」を持つオプションカード1枚を支払うコスト-1で使用できる。",
                "【我方回合】我方擁有「編年史」特徵的數碼寶貝攻擊時，使此馴獸師休息，從我方手牌中，1張「X抗體」或擁有「編年史」特徵的行動卡耗費消耗值-1即可使用。",
                "【我方的回合】当我方拥有“Chronicle”特征的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，以需支付的费用-1使用1张“X抗体”或拥有“Chronicle”特征的选项卡牌。",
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
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DRAW,
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::Attacking{facts:Some(f),..}if f.owner==ctx.controller&&f.is_digimon&&f.matches_trait(&query::ATTACK)),
                )),
                stages: &USE,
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

    const CHR: CardDef = CardDef {
        colors: &[Color::Black],
        traits: &[TypeTrait::CHRONICLE],
        ..body("T541-072-CHR", "Chronicle", 3)
    };
    static WRONG: CardDef = CardDef {
        number: "T541-072-WRONG",
        traits: &[],
        ..CHR
    };
    static CHR_TAMER: CardDef = CardDef {
        number: "T541-072-CHR-TAMER",
        card_type: CardType::Tamer,
        ..CHR
    };
    static CHR_OPTION: CardDef = CardDef {
        number: "T541-072-CHR-OPTION",
        card_type: CardType::Option,
        ..CHR
    };
    #[test]
    fn actual_main_start_pays_one_chronicle_card_of_any_type_before_drawing_and_gaining_memory() {
        for candidate in [&CHR, &CHR_TAMER, &CHR_OPTION, &WRONG] {
            let registry = Registry::new(vec![&CARD, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                for own in [false, true] {
                    for accept in [false, true] {
                        let actor = if own { seat } else { 1 - seat };
                        let mut g = setup(actor);
                        g.phase = Phase::Breeding;
                        g.memory = if actor == 0 { 5 } else { -5 };
                        g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                        g.players[seat].hand = vec![candidate.number.into()];
                        let mut e = Engine::new(g, &registry);
                        let step = input(&mut e, &registry, Ok(Action::AdvancePhase));
                        finish(&mut e, &registry, step, accept);
                        let paid = own && accept && candidate.number != WRONG.number;
                        assert_eq!(
                            e.committed().players[seat].deck.len(),
                            24 - usize::from(paid)
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .trash
                                .iter()
                                .filter(|c| c.as_str() == candidate.number)
                                .count(),
                            usize::from(paid)
                        );
                        assert_eq!(
                            crate::memory_from(e.committed(), seat),
                            (if own { 5 } else { -5 }) + i32::from(paid)
                        );
                    }
                }
            }
        }
    }
    const USE: EffectProgram = EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        },
    };
    const OPTION: CardDef = CardDef {
        number: "T541-072-OPTION",
        name: "Other",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::CHRONICLE],
        effects: &[Effect::option_use(USE)],
        ..CardDef::EMPTY
    };
    static X: CardDef = CardDef {
        number: "T541-072-X",
        name: "X抗体",
        traits: &[],
        ..OPTION
    };
    static RED: CardDef = CardDef {
        number: "T541-072-RED",
        colors: &[Color::Red],
        ..OPTION
    };
    static WRONG_OPTION: CardDef = CardDef {
        number: "T541-072-WRONG-OPTION",
        traits: &[],
        ..OPTION
    };
    const DUAL: CardDef = CardDef {
        number: "T541-072-DUAL",
        name: "Wrong",
        properties: &[Property::ArtsDigivolve],
        dual: Some(DualSide {
            name: "X抗体",
            colors: &[Color::Black],
            use_cost: CardNumber::new(3),
            option_effect: &[Effect::option_use(USE)],
        }),
        ..body("T541-072-DUAL", "Wrong", 6)
    };
    static WRONG_DUAL: CardDef = CardDef {
        number: "T541-072-WRONG-DUAL",
        name: "X抗体",
        dual: Some(DualSide {
            name: "Wrong",
            colors: &[Color::Black],
            use_cost: CardNumber::new(3),
            option_effect: &[Effect::option_use(USE)],
        }),
        ..DUAL
    };
    static ATTACK: CardDef = CardDef {
        number: "T541-072-ATTACK",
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
                        ctx.all_digimons(Filter::any_digimon().max_level(3))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|attacker| Op::ForceAttack {
                                attacker,
                                end_of_turn: false,
                                suspend: true,
                                digimon_only: false,
                            })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_attack_pays_then_uses_only_a_color_legal_option_reading_the_correct_dual_name_and_one_discount()
     {
        for (candidate, eligible) in [
            (&OPTION, true),
            (&X, true),
            (&RED, false),
            (&WRONG_OPTION, false),
            (&DUAL, true),
            (&WRONG_DUAL, false),
            (&CHR_TAMER, false),
        ] {
            for attacker in [&CHR, &WRONG] {
                let registry =
                    Registry::new(vec![&CARD, candidate, attacker, &ATTACK, &FILL, &SEC]);
                for seat in 0..2 {
                    for own in [false, true] {
                        for rested in [false, true] {
                            for accept in [false, true] {
                                let actor = if own { seat } else { 1 - seat };
                                let mut g = setup(actor);
                                g.memory = if actor == 0 { 5 } else { -5 };
                                g.players[seat].battle = vec![
                                    Instance::new(1, vec![attacker.number.into()]),
                                    Instance::new(9, vec![CARD.number.into()])
                                        .with_suspended(rested),
                                ];
                                g.players[actor]
                                    .battle
                                    .push(Instance::new(8, vec![ATTACK.number.into()]));
                                g.players[seat].hand = vec![candidate.number.into()];
                                let mut e = Engine::new(g, &registry);
                                let step =
                                    input(&mut e, &registry, Ok(Action::ActivateMain { iid: 8 }));
                                finish(&mut e, &registry, step, accept);
                                let paid =
                                    own && !rested && accept && attacker.number == CHR.number;
                                let used = paid && eligible;
                                assert_eq!(
                                    e.committed().players[seat].deck.len(),
                                    24 - usize::from(used)
                                );
                                assert_eq!(
                                    e.committed().players[seat]
                                        .hand
                                        .iter()
                                        .filter(|c| c.as_str() == candidate.number)
                                        .count(),
                                    usize::from(!used)
                                );
                                assert_eq!(
                                    e.committed().players[seat]
                                        .trash
                                        .iter()
                                        .filter(|c| c.as_str() == candidate.number)
                                        .count(),
                                    usize::from(used)
                                );
                                assert_eq!(
                                    crate::memory_from(e.committed(), seat),
                                    (if own { 5 } else { -5 }) - if used { 2 } else { 0 }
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
    #[test]
    fn q7451_two_tamers_resolve_two_separate_option_uses_instead_of_combining_the_discounts() {
        let registry = Registry::new(vec![&CARD, &CHR, &OPTION, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.memory = if seat == 0 { 5 } else { -5 };
            g.players[seat].battle = vec![
                Instance::new(1, vec![CHR.number.into()]),
                Instance::new(9, vec![CARD.number.into()]),
                Instance::new(10, vec![CARD.number.into()]),
            ];
            g.players[seat].hand = vec![OPTION.number.into(); 2];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &registry, step, true);
            assert_eq!(crate::memory_from(e.committed(), seat), 1);
            assert_eq!(e.committed().players[seat].deck.len(), 22);
            assert_eq!(e.committed().players[seat].hand, [FILL.number, FILL.number]);
            assert_eq!(
                e.committed().players[seat]
                    .trash
                    .iter()
                    .filter(|c| c.as_str() == OPTION.number)
                    .count(),
                2
            );
        }
    }
    #[test]
    fn a_real_security_attack_plays_this_tamer_without_paying() {
        let registry = Registry::new(vec![&CARD, &CHR, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![CHR.number.into()])];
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
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(crate::memory_from(e.committed(), 1 - seat), 10);
        }
    }
}
