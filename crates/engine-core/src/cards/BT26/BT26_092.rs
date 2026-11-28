//! BT26-092 Shota Kuroi / 黒井翔太 — tamer; black; play cost 3.
//! Form: None; Attribute: None; Traits: TS.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] By trashing 1 [TS] trait card from your hand, ＜Draw 1＞ and gain 1 memory.[Opponent's Turn] When one of your opponent's Digimon attacks, by returning 1 of your [TS] trait Tamers to the bottom of the deck, you may change the attack target to 1 of your Digimon with the [TS] trait.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】自分の手札から、特徴「TS」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。【相手のターン】相手のデジモンがアタックしたとき、特徴「TS」を持つ自分のテイマー1体をデッキの下に戻すことで、アタックの対象を特徴「TS」を持つ自分のデジモン1体に変更できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】從我方手牌中，廢除1張擁有「TS」特徵的卡片，《1抽》、記憶體+1。【對方回合】對方數碼寶貝攻擊時，將我方1隻擁有「TS」特徵的馴獸師放回卡組下面，即可將攻擊對象變更為我方1隻擁有「TS」特徵的數碼寶貝。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“TS”特征的卡牌，并《抽1张卡》，且内存值+1。
//! 【对方的回合】当对方的数码宝贝进行攻击时，可将我方场上1张拥有“TS”特征的驯兽师放回到卡组最下方，并可以将攻击对象变更为我方1只拥有“TS”特征的数码宝贝。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7149, Q7150.
use crate::card_query::catalog::bt26_092 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_092::*;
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
static REDIRECT: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN),
    payment: CostPlan::One(CostPart::ReturnFieldToDeckBottom {
        may_decline: false,
        candidates: |ctx| {
            ctx.game
                .battle(ctx.controller)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid())
                        .is_some_and(|d| d.is_tamer() && query::RETURN_TS.matches(&d))
                })
                .map(|i| i.iid())
                .collect()
        },
        prompt: &RETURN,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_from_iids_or_none_prompt(
                ctx.all_digimons(Filter::your_digimon().with_trait(&query::TARGET_TS)),
                1,
                &TARGET,
            )?
            .first()
            .cloned()
            .map_or(Outcome::Nothing, |target| {
                Outcome::Sequence(vec![Op::SwitchAttackTarget {
                    target: AttackTarget::Digimon(target),
                }])
            }))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-092",
    name: "黒井翔太",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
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
                "[Start of Your Main Phase] By trashing 1 [TS] trait card from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴「TS」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「TS」特徵的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“TS”特征的卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When one of your opponent's Digimon attacks, by returning 1 of your [TS] trait Tamers to the bottom of the deck, you may change the attack target to 1 of your Digimon with the [TS] trait.",
                "【相手のターン】相手のデジモンがアタックしたとき、特徴「TS」を持つ自分のテイマー1体をデッキの下に戻すことで、アタックの対象を特徴「TS」を持つ自分のデジモン1体に変更できる。",
                "【對方回合】對方數碼寶貝攻擊時，將我方1隻擁有「TS」特徵的馴獸師放回卡組下面，即可將攻擊對象變更為我方1隻擁有「TS」特徵的數碼寶貝。",
                "【对方的回合】当对方的数码宝贝进行攻击时，可将我方场上1张拥有“TS”特征的驯兽师放回到卡组最下方，并可以将攻击对象变更为我方1只拥有“TS”特征的数码宝贝。",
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
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &REDIRECT,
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
        ..body("T539-092-FILL", 3, 1000)
    };
    static TS: CardDef = CardDef {
        traits: &[TypeTrait::TS],
        ..body("T539-092-TS", 4, 7000)
    };
    static ATTACKER: CardDef = CardDef {
        ..body("T539-092-ATTACKER", 4, 4000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-092-SEC",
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
    fn main_start_requires_matching_hand_payment_before_draw_memory_and_security_plays_free() {
        let r = Registry::new(vec![&CARD, &FILL, &TS, &SEC]);
        for seat in 0..2 {
            for qualified in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.phase = Phase::Breeding;
                    g.memory = if seat == 0 { 2 } else { -2 };
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[seat].hand =
                        vec![if qualified { TS.number } else { FILL.number }.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                    finish(&mut e, &r, step, accept);
                    let paid = qualified && accept;
                    assert_eq!(e.committed().players[seat].hand.len(), 1);
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        12 - usize::from(paid)
                    );
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            2 + i32::from(paid)
                        } else {
                            -2 - i32::from(paid)
                        }
                    );
                }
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
    #[test]
    fn opponent_attack_can_return_this_tamer_and_finish_redirect_after_its_source_leaves() {
        let r = Registry::new(vec![&CARD, &FILL, &TS, &ATTACKER, &SEC]);
        for seat in 0..2 {
            for target in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(1 - seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into()]),
                        Instance::new(2, vec![if target { TS.number } else { FILL.number }.into()]),
                    ];
                    g.players[1 - seat].battle =
                        vec![Instance::new(20, vec![ATTACKER.number.into()])];
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 20,
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    finish(&mut e, &r, step, accept);
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1),
                        !accept
                    );
                    assert_eq!(
                        e.committed().players[seat].security.len(),
                        if target && accept { 5 } else { 4 }
                    );
                    assert_eq!(
                        e.committed().players[1 - seat].battle.is_empty(),
                        target && accept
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
