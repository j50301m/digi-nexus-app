//! BT26-096 Kosuke Misono / 御園公介 — tamer; purple; play cost 4.
//! Form: None; Attribute: None; Traits: TS.
//! Digivolve: [].
//! effect (en): [Start of Your Turn] If you have 2 or less memory, set it to 3.[Main] By returning this Tamer to the bottom of the deck, you may play 1 Digimon card with [Chronomon] in its text or 1 Tamer card with the [TS] trait from your hand or trash with the cost reduced by 2.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のターン開始時】メモリーが2以下なら、3にする。【メイン】このテイマーをデッキの下に戻すことで、自分の手札/トラッシュから、「クロノモン」の記述があるデジモンカードか特徴「TS」を持つテイマーカード1枚を支払うコスト-2で登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方回合開始時】若記憶體在2以下，增加至3。【主要】將此馴獸師放回卡組下面，從我方手牌/廢卡區中，1張有記載「柯羅諾獸」的數碼寶貝卡或擁有「TS」特徵的馴獸師卡耗費消耗值-2即可登場。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的回合开始时】若内存值不多于2，则将内存值变为3。
//! 【主要】可将此驯兽师放回到卡组的最下方，并可以从我方的手牌/废弃区中，以需支付的费用-2登场1张记述有“时空兽”的数码宝贝卡牌或1张拥有“TS”特征的驯兽师卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7165, Q7166, Q7167, Q7168.
use crate::card_query::catalog::bt26_096 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_096::*;
static PLAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN),
    payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut candidates = vec![];
        for (zone, cards) in [
            (Zone::Hand, ctx.game.own_hand()),
            (Zone::Trash, ctx.game.trash(ctx.controller)),
        ] {
            for (index, card) in cards.iter().enumerate() {
                if ctx.registry.get(card).is_some_and(|d| {
                    (d.is_digimon_card() && query::CHRONO.matches(&d))
                        || (d.is_tamer_card() && query::TS.matches(&d))
                }) {
                    candidates.push((zone, index, card.clone()))
                }
            }
        }
        if candidates.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let cards = candidates.iter().map(|(_, _, id)| id.clone()).collect();
        let zones = candidates
            .iter()
            .map(|(z, _, _)| {
                if matches!(z, Zone::Hand) {
                    CardZone::Hand
                } else {
                    CardZone::Trash
                }
            })
            .collect();
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_zoned_prompt(cards, zones, 0, 1, &TARGET),
        )?;
        Ok(picks.first().and_then(|i| candidates.get(*i)).map_or(
            Outcome::Nothing,
            |(zone, index, _)| {
                Outcome::Sequence(vec![Op::PlayCardFromZone {
                    player: ctx.controller,
                    zone: *zone,
                    index: *index,
                    payment: Payment::PrintedCost { discount: 2 },
                    trigger_on_play: true,
                    enters_suspended: false,
                    then_grant: None,
                }])
            },
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-096",
    name: "御園公介",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::TS],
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
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By returning this Tamer to the bottom of the deck, you may play 1 Digimon card with [Chronomon] in its text or 1 Tamer card with the [TS] trait from your hand or trash with the cost reduced by 2.",
                "【メイン】このテイマーをデッキの下に戻すことで、自分の手札/トラッシュから、「クロノモン」の記述があるデジモンカードか特徴「TS」を持つテイマーカード1枚を支払うコスト-2で登場できる。",
                "【主要】將此馴獸師放回卡組下面，從我方手牌/廢卡區中，1張有記載「柯羅諾獸」的數碼寶貝卡或擁有「TS」特徵的馴獸師卡耗費消耗值-2即可登場。",
                "【主要】可将此驯兽师放回到卡组的最下方，并可以从我方的手牌/废弃区中，以需支付的费用-2登场1张记述有“时空兽”的数码宝贝卡牌或1张拥有“TS”特征的驯兽师卡牌。",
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
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY,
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
        ..body("T539-096-FILL", 3, 1000)
    };
    static TARGET: CardDef = CardDef {
        number: "T539-096-TARGET",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::TS],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static CHRONO: CardDef = CardDef {
        name: "クロノモン",
        play_cost: CardNumber::new(5),
        ..body("T539-096-CHRONO", 3, 3000)
    };
    static WRONG: CardDef = CardDef {
        traits: &[TypeTrait::TS],
        play_cost: CardNumber::new(5),
        ..body("T539-096-WRONG", 3, 3000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-096-SEC",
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
    fn main_returns_this_tamer_before_playing_the_correct_type_from_either_zone_at_minus_two() {
        let r = Registry::new(vec![&CARD, &FILL, &TARGET, &CHRONO, &WRONG, &SEC]);
        for seat in 0..2 {
            for trash in [false, true] {
                for n in [TARGET.number, CHRONO.number, WRONG.number] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                        if trash {
                            g.players[seat].trash = vec![n.into()]
                        } else {
                            g.players[seat].hand = vec![n.into()]
                        }
                        let mut e = Engine::new(g, &r);
                        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                        finish(&mut e, &r, step, accept);
                        let played = accept && n != WRONG.number;
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1),
                            !accept
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == n)),
                            played
                        );
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 {
                                10 - 3 * i32::from(played)
                            } else {
                                -10 + 3 * i32::from(played)
                            }
                        );
                        if accept {
                            assert_eq!(
                                e.committed().players[seat]
                                    .deck
                                    .first()
                                    .map(|c| c.number().as_str()),
                                Some(CARD.number)
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn q7167_and_q7168_real_reduction_and_effect_play_blockers_keep_the_return_cost_paid() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &TARGET,
            &CHRONO,
            &crate::cards::card_st12_03::CARD,
            &crate::cards::card_bt9_047::CARD,
            &SEC,
        ]);
        for seat in 0..2 {
            for block in ["ST12-03", "BT9-047"] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![block.into()])];
                g.players[seat].hand = vec![CHRONO.number.into()];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                finish(&mut e, &r, step, true);
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1)
                );
                let played = block == "ST12-03";
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == CHRONO.number)),
                    played
                );
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        10 - 5 * i32::from(played)
                    } else {
                        -10 + 5 * i32::from(played)
                    }
                );
            }
        }
    }
    #[test]
    fn actual_turn_start_sets_low_memory_to_three_and_security_plays_the_tamer_free() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().turn, seat);
            assert_eq!(e.committed().memory, if seat == 0 { 3 } else { -3 });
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
    #[test]
    fn real_handover_sets_two_to_three_but_preserves_three_and_four_memory() {
        static FEE12: CardDef = CardDef {
            number: "T539-096-HANDOVER12",
            card_type: CardType::Tamer,
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static FEE13: CardDef = CardDef {
            number: "T539-096-HANDOVER13",
            play_cost: CardNumber::new(13),
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        static FEE14: CardDef = CardDef {
            number: "T539-096-HANDOVER14",
            play_cost: CardNumber::new(14),
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let r = Registry::new(vec![&CARD, &FILL, &SEC, &FEE12, &FEE13, &FEE14]);
        for seat in 0..2 {
            for (fee, expected) in [(&FEE12, 3), (&FEE13, 3), (&FEE14, 4)] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[1 - seat].hand = vec![fee.number.into()];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: 1 - seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().turn, seat);
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 { expected } else { -expected }
                );
            }
        }
    }
}
