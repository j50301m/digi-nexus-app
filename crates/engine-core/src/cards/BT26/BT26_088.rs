//! BT26-088 Hiroko Sagisaka / 鷺坂ヒロコ — tamer; red; play cost 4.
//! Form: None; Attribute: None; Traits: TS.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.[Your Turn] When any [Boss] or [TS] trait Digimon cards would be played, by suspending this Tamer, reduce the cost by 1. If you have no Digimon, instead reduce the cost by 2.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。【自分のターン】特徴「バンチョー」/「TS」を持つデジモンカードが登場するとき、このテイマーをレストさせることで、支払うコスト-1。自分のデジモンがいないなら、代わりに支払うコスト-2。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。【我方回合】擁有「番長」/「TS」特徵的數碼寶貝卡登場時，使此馴獸師休息，耗費的消耗值-1。若場上不存在我方的數碼寶貝，則替換成耗費的消耗值-2。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。
//! 【我方的回合】当拥有“番长”/“TS”特征的数码宝贝卡牌将要登场时，可将此驯兽师转换为休息状态，并使需支付的费用-1。若我方的场上不存在数码宝贝，则改为需支付的费用-2。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7135, Q7136.
use crate::card_query::catalog::bt26_088 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_088::*;
static DISCOUNT: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.event.single_play().is_some_and(|(_, card)| {
            ctx.registry.get(card).is_some_and(|d| {
                d.is_digimon_card() && (query::BOSS.matches(&d) || query::TS.matches(&d))
            })
        })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|ctx, _| {
            Replace::ReducePlayCost(if ctx.all_digimons(Filter::your_digimon()).is_empty() {
                2
            } else {
                1
            })
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT26-088",
    name: "鷺坂ヒロコ",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::TS],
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[Your Turn] When any [Boss] or [TS] trait Digimon cards would be played, by suspending this Tamer, reduce the cost by 1. If you have no Digimon, instead reduce the cost by 2.",
                "【自分のターン】特徴「バンチョー」/「TS」を持つデジモンカードが登場するとき、このテイマーをレストさせることで、支払うコスト-1。自分のデジモンがいないなら、代わりに支払うコスト-2。",
                "【我方回合】擁有「番長」/「TS」特徵的數碼寶貝卡登場時，使此馴獸師休息，耗費的消耗值-1。若場上不存在我方的數碼寶貝，則替換成耗費的消耗值-2。",
                "【我方的回合】当拥有“番长”/“TS”特征的数码宝贝卡牌将要登场时，可将此驯兽师转换为休息状态，并使需支付的费用-1。若我方的场上不存在数码宝贝，则改为需支付的费用-2。",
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
                    Ok(if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
                        Outcome::Nothing
                    } else {
                        Outcome::Sequence(vec![Op::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        }])
                    })
                },
            },
        ),
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DISCOUNT,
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
        ..body("T539-088-FILL", 3, 1000)
    };
    static TS: CardDef = CardDef {
        traits: &[TypeTrait::TS],
        play_cost: CardNumber::new(6),
        ..body("T539-088-TS", 4, 5000)
    };
    static BOSS: CardDef = CardDef {
        traits: &[TypeTrait::BOSS],
        play_cost: CardNumber::new(6),
        ..body("T539-088-BOSS", 4, 5000)
    };
    static WRONG: CardDef = CardDef {
        play_cost: CardNumber::new(6),
        ..body("T539-088-WRONG", 4, 5000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-088-SEC",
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
            let a = if let DecisionKind::ChooseReaction { options } = d.kind.selection_kind() {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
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
    fn q7136_two_tamers_pay_independently_and_empty_field_replaces_each_one_with_two() {
        let r = Registry::new(vec![&CARD, &FILL, &TS, &BOSS, &WRONG, &SEC]);
        for seat in 0..2 {
            for existing in [false, true] {
                for n in [TS.number, BOSS.number, WRONG.number] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![CARD.number.into()]),
                            Instance::new(2, vec![CARD.number.into()]),
                        ];
                        if existing {
                            g.players[seat]
                                .battle
                                .push(Instance::new(3, vec![FILL.number.into()]))
                        }
                        g.players[seat].hand = vec![n.into()];
                        let mut e = Engine::new(g, &r);
                        let step = input(
                            &mut e,
                            &r,
                            Ok(Action::PlayFromHand {
                                player: seat,
                                idx: 0,
                            }),
                        );
                        finish(&mut e, &r, step, accept);
                        let paid = accept && n != WRONG.number;
                        let discount = if paid {
                            if existing { 2 } else { 4 }
                        } else {
                            0
                        };
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 {
                                4 + discount
                            } else {
                                -4 - discount
                            }
                        );
                        for id in [1, 2] {
                            assert_eq!(
                                e.committed().players[seat]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == id)
                                    .unwrap()
                                    .suspended,
                                paid
                            )
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn main_start_requires_an_opposing_digimon_and_security_plays_this_tamer_free() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for enemy in [false, true] {
                let mut g = setup(seat);
                g.phase = Phase::Breeding;
                g.memory = if seat == 0 { 2 } else { -2 };
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                if enemy {
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])]
                }
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        2 + i32::from(enemy)
                    } else {
                        -2 - i32::from(enemy)
                    }
                );
            }
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == CARD.number))
            );
        }
    }
}
