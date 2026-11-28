//! BT26-104 Kunlun / コンロン — tamer; white; play cost 5.
//! Form: None; Attribute: None; Traits: シャンバラ / SW / TB / TS.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] Gain 1 memory.[On Play] By trashing 1 [Shambala] trait card from your hand, ＜Draw 2＞.[End of Your Turn] If you have a Digimon with the [Tentei Hachibushu] trait, by suspending this Tamer, you may use 1 Option card with the [Shambala] trait from your hand without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】メモリー+1。【登場時】自分の手札から、特徴「シャンバラ」を持つカード1枚を破棄することで、≪2ドロー≫。【自分のターン終了時】特徴「天帝八武衆」を持つ自分のデジモンがいるなら、このテイマーをレストさせることで、自分の手札から、特徴「シャンバラ」を持つオプションカード1枚をコストを支払わず使用できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】記憶體+1。【登場時】從我方手牌中，廢除1張擁有「香巴拉」特徵的卡片，《2抽》。【我方回合結束時】若場上存在我方擁有「天帝八武眾」特徵的數碼寶貝，使此馴獸師休息，從我方手牌中，1張擁有「香巴拉」特徵的行動卡不需耗費消耗值即可使用。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】内存值+1。
//! 【登场时】可从我方的手牌中，丢弃1张拥有“香巴拉”特征的卡牌，并《抽2张卡》。
//! 【我方的回合结束时】若我方场上存在拥有“天帝八武众”特征的数码宝贝，则可将此驯兽师转换为休息状态，并可以从我方的手牌中，不支付费用使用1张拥有“香巴拉”特征的选项卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7190.
use crate::card_query::catalog::bt26_104 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_104::*;
static DRAW: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&HAND),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| query::DRAW_SHAMBALA.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }]))
    }),
});
static USE: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        !ctx.all_digimons(Filter::your_digimon().with_trait(&query::TB))
            .is_empty()
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops = vec![];
            free_option_use_step(
                ctx,
                FreeOptionSources::Hand,
                &mut ops,
                |d| query::USE_SHAMBALA.matches(&d),
                &OPTION,
            )?;
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT26-104",
    name: "コンロン",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(5),
    traits: &[
        TypeTrait::SHAMBALA,
        TypeTrait::SW,
        TypeTrait::TB,
        TypeTrait::TS,
    ],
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
                "[Start of Your Main Phase] Gain 1 memory.",
                "【自分のメインフェイズ開始時】メモリー+1。",
                "【我方主要階段開始時】記憶體+1。",
                "【我方的主要阶段开始时】内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 [Shambala] trait card from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、特徴「シャンバラ」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張擁有「香巴拉」特徵的卡片，《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张拥有“香巴拉”特征的卡牌，并《抽2张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] If you have a Digimon with the [Tentei Hachibushu] trait, by suspending this Tamer, you may use 1 Option card with the [Shambala] trait from your hand without paying the cost.",
                "【自分のターン終了時】特徴「天帝八武衆」を持つ自分のデジモンがいるなら、このテイマーをレストさせることで、自分の手札から、特徴「シャンバラ」を持つオプションカード1枚をコストを支払わず使用できる。",
                "【我方回合結束時】若場上存在我方擁有「天帝八武眾」特徵的數碼寶貝，使此馴獸師休息，從我方手牌中，1張擁有「香巴拉」特徵的行動卡不需耗費消耗值即可使用。",
                "【我方的回合结束时】若我方场上存在拥有“天帝八武众”特征的数码宝贝，则可将此驯兽师转换为休息状态，并可以从我方的手牌中，不支付费用使用1张拥有“香巴拉”特征的选项卡牌。",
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
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DRAW,
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &USE,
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
    use crate::state_selection_test_support::{answer, input};
    const fn body(n: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number: n,
            name: n,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-104-FILL", 3, 1000)
    };
    static TB: CardDef = CardDef {
        traits: &[TypeTrait::TENTEI_HACHIBUSHU],
        ..body("T539-104-TB", 5, 7000)
    };
    static HAND: CardDef = CardDef {
        traits: &[TypeTrait::SHAMBALA],
        ..body("T539-104-HAND", 3, 3000)
    };
    static OPTION: CardDef = CardDef {
        number: "T539-104-OPTION",
        card_type: CardType::Option,
        colors: &[Color::White],
        traits: &[TypeTrait::SHAMBALA],
        play_cost: CardNumber::new(8),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-104-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_main_start_gains_one_memory_and_play_or_security_requires_real_shambala_hand_cost() {
        let r = Registry::new(vec![&CARD, &FILL, &HAND, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.phase = Phase::Breeding;
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.memory = if seat == 0 { 2 } else { -2 };
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::AdvancePhase));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().memory, if seat == 0 { 3 } else { -3 });
            for security in [false, true] {
                for qualified in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(if security { 1 - seat } else { seat });
                        g.players[seat].hand =
                            vec![if qualified { HAND.number } else { FILL.number }.into()];
                        let action = if security {
                            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
                            g.players[1 - seat].battle =
                                vec![Instance::new(20, vec![FILL.number.into()])];
                            Action::Attack {
                                attacker: 20,
                                target: crate::AttackTargetData::Player,
                            }
                        } else {
                            g.players[seat].hand.insert(0, CARD.number.into());
                            Action::PlayFromHand {
                                player: seat,
                                idx: 0,
                            }
                        };
                        let mut e = Engine::new(g, &r);
                        let step = input(&mut e, &r, Ok(action));
                        finish(&mut e, &r, step, accept);
                        assert!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                        );
                        assert_eq!(
                            e.committed().players[seat].hand.len(),
                            1 + usize::from(qualified && accept)
                        );
                        assert_eq!(
                            e.committed().players[seat].deck.len(),
                            12 - 2 * usize::from(qualified && accept)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn end_turn_requires_the_tb_ally_and_unsuspended_tamer_then_uses_the_hand_option_free() {
        let r = Registry::new(vec![&CARD, &FILL, &TB, &OPTION, &SEC]);
        for seat in 0..2 {
            for ally in [false, true] {
                for suspended in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![CARD.number.into()]).with_suspended(suspended),
                            Instance::new(
                                2,
                                vec![if ally { TB.number } else { FILL.number }.into()],
                            ),
                        ];
                        g.players[seat].hand = vec![OPTION.number.into()];
                        let mut e = Engine::new(g, &r);
                        let step = input(&mut e, &r, Ok(Action::Pass));
                        finish(&mut e, &r, step, accept);
                        let used = ally && !suspended && accept;
                        assert_eq!(
                            e.committed().players[seat]
                                .hand
                                .iter()
                                .any(|c| c.as_str() == OPTION.number),
                            !used
                        );
                        assert_eq!(
                            e.committed().players[seat].deck.len(),
                            12 - usize::from(used)
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .unwrap()
                                .suspended,
                            suspended || used
                        );
                        assert_eq!(e.committed().memory, if seat == 0 { -3 } else { 3 });
                    }
                }
            }
        }
    }
}
