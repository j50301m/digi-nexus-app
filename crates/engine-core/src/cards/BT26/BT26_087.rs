//! BT26-087 Toya Kuga / 久我橙矢 — tamer; red; play cost 3.
//! Form: None; Attribute: None; Traits: TS.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] By returning 1 [TS] trait Digimon card from your trash to the bottom of the deck, gain 1 memory. After, you may return 1 [Giant Slayer] from your trash to the hand.[On Play] By trashing 1 [TS] trait card from your hand, ＜Draw 2＞.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】自分のトラッシュから、特徴「TS」を持つデジモンカード1枚をデッキの下に戻すことで、メモリー+1。さらに、自分のトラッシュから、「巨神兵器」1枚を手札に戻せる。【登場時】自分の手札から、特徴「TS」を持つカード1枚を破棄することで、≪2ドロー≫。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】從我方廢卡區中，將1張擁有「TS」特徵的數碼寶貝卡放回卡組下面，記憶體+1。而且，從我方廢卡區中，可將1張「巨神兵器」放回手牌。【登場時】從我方手牌中，廢除1張擁有「TS」特徵的卡片，《2抽》。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】可从我方的废弃区中，将1张拥有“TS”特征的数码宝贝卡牌放回到卡组最下方，并使内存值+1。接着，可以从我方的废弃区中，将1张“巨神兵器”放回到手牌中。
//! 【登场时】可从我方的手牌中，丢弃1张拥有“TS”特征的卡牌，并《抽2张卡》。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7134.
use crate::card_query::catalog::bt26_087 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_087::*;
static START: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        opponent: false,
        accept: |d| d.is_digimon_card() && query::RETURN_TS.matches(&d),
        count: CostCardCount::Exact(1),
        auto_all: false,
        prompt: &RETURN,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Then {
        run: |ctx, _| {
            Ok(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }])
        },
        next: &EffectStage::Process(|ctx, _| {
            let candidates = ctx
                .game
                .trash(ctx.controller)
                .iter()
                .enumerate()
                .filter(|(_, id)| {
                    ctx.registry
                        .get(id)
                        .is_some_and(|d| query::GIANT.matches(&d))
                })
                .map(|(i, id)| (i, id.clone()))
                .collect::<Vec<_>>();
            let picks = ctx.pick_from_cards_prompt(
                candidates.iter().map(|(_, id)| id.clone()).collect(),
                0,
                1,
                &RECOVER,
            )?;
            let indices = picks
                .into_iter()
                .filter_map(|i| candidates.get(i).map(|(i, _)| *i))
                .collect();
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: ctx.controller,
                zone: CardZone::Trash,
                indices,
            }]))
        }),
    },
});
static DRAW: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&HAND),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| query::DRAW_TS.matches(&d),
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

pub static CARD: CardDef = CardDef {
    number: "BT26-087",
    name: "久我橙矢",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
                "[Start of Your Main Phase] By returning 1 [TS] trait Digimon card from your trash to the bottom of the deck, gain 1 memory. After, you may return 1 [Giant Slayer] from your trash to the hand.",
                "【自分のメインフェイズ開始時】自分のトラッシュから、特徴「TS」を持つデジモンカード1枚をデッキの下に戻すことで、メモリー+1。さらに、自分のトラッシュから、「巨神兵器」1枚を手札に戻せる。",
                "【我方主要階段開始時】從我方廢卡區中，將1張擁有「TS」特徵的數碼寶貝卡放回卡組下面，記憶體+1。而且，從我方廢卡區中，可將1張「巨神兵器」放回手牌。",
                "【我方的主要阶段开始时】可从我方的废弃区中，将1张拥有“TS”特征的数码宝贝卡牌放回到卡组最下方，并使内存值+1。接着，可以从我方的废弃区中，将1张“巨神兵器”放回到手牌中。",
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
                "[On Play] By trashing 1 [TS] trait card from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、特徴「TS」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張擁有「TS」特徵的卡片，《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张拥有“TS”特征的卡牌，并《抽2张卡》。",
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
                stages: &START,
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
        ..body("T539-087-FILL", 3, 1000)
    };
    static TS: CardDef = CardDef {
        traits: &[TypeTrait::TS],
        ..body("T539-087-TS", 3, 3000)
    };
    static GIANT: CardDef = CardDef {
        number: "T539-087-GIANT",
        name: "巨神兵器",
        card_type: CardType::Digimon,
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-087-SEC",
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
    fn main_start_returns_qualified_trash_card_before_memory_and_optional_giant_recovery() {
        let r = Registry::new(vec![&CARD, &FILL, &TS, &GIANT, &SEC]);
        for seat in 0..2 {
            for qualified in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.phase = Phase::Breeding;
                    g.memory = if seat == 0 { 2 } else { -2 };
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[seat].trash = vec![
                        if qualified { TS.number } else { FILL.number }.into(),
                        GIANT.number.into(),
                    ];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                    finish(&mut e, &r, step, accept);
                    let paid = qualified && accept;
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            2 + i32::from(paid)
                        } else {
                            -2 - i32::from(paid)
                        }
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .hand
                            .iter()
                            .any(|c| c.as_str() == GIANT.number),
                        paid
                    );
                    if paid {
                        assert_eq!(
                            e.committed().players[seat]
                                .deck
                                .first()
                                .map(|c| c.number().as_str()),
                            Some(TS.number)
                        )
                    }
                }
            }
        }
    }
    #[test]
    fn actual_play_trashes_only_ts_before_drawing_two_and_security_plays_for_free() {
        let r = Registry::new(vec![&CARD, &FILL, &TS, &SEC]);
        for seat in 0..2 {
            for security in [false, true] {
                for qualified in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(if security { 1 - seat } else { seat });
                        g.players[seat].hand =
                            vec![if qualified { TS.number } else { FILL.number }.into()];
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
                        let paid = qualified && accept;
                        assert_eq!(
                            e.committed().players[seat].hand.len(),
                            1 + usize::from(paid)
                        );
                        assert_eq!(
                            e.committed().players[seat].deck.len(),
                            12 - 2 * usize::from(paid)
                        );
                        if !security {
                            assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 })
                        }
                    }
                }
            }
        }
    }
}
