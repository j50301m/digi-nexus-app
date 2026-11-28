//! BT26-093 Reina Sakuya / 咲夜レーナ — tamer; black; play cost 3.
//! Form: None; Attribute: None; Traits: グローイングドーン / ビートブレイク.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] By placing 1 [BEATBREAK] trait card from your hand face down under this Tamer, ＜Draw 1＞ and gain 1 memory.[All Turns] When a Digimon attacks, by suspending this Tamer, place the top card of your deck face down under this Tamer. After, 1 of your [BEATBREAK] trait Digimon gains ＜Collision＞ and ＜Blocker＞ for the turn.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】自分の手札から、特徴「ビートブレイク」を持つカード1枚をこのテイマーの下に裏向きで置くことで、≪1ドロー≫、メモリー+1。【お互いのターン】デジモンがアタックしたとき、このテイマーをレストさせることで、自分のデッキの上から1枚をこのテイマーの下に裏向きで置く。さらに、ターン終了まで、特徴「ビートブレイク」を持つ自分のデジモン1体は≪衝突≫と≪ブロッカー≫を得る。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】從我方手牌中，將1張擁有「覺醒節拍」特徵的卡片背面朝上放置在此馴獸師下面，《1抽》、記憶體+1。【雙方回合】數碼寶貝攻擊時，使此馴獸師休息，從我方卡組上面將1張卡片背面朝上放置在此馴獸師下面。而且，在回合結束前，我方1隻擁有「覺醒節拍」特徵的數碼寶貝獲得《衝突》和《格擋》。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“觉醒节拍”特征的卡牌正面朝下置于此驯兽师最下方，并《抽1张卡》，且内存值+1。
//! 【双方的回合】当数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并将我方卡组最上方的1张卡牌正面朝下置于此驯兽师最下方。接着，直到回合结束为止，我方1只拥有“觉醒节拍”特征的数码宝贝获得《冲突》和《阻挡者》效果。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7151, Q7152, Q7153, Q7154, Q7155.
use crate::card_query::catalog::bt26_093 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_093::*;
static STORE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&HAND),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(|d| query::STORE_BB.matches(&d)),
        card_prompt: &HAND,
        host: CostPlacementHost::This,
        cards: CostTamerCards::HandFaceDown,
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
static GRANT: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Then {
        run: |ctx, _| {
            Ok(ctx
                .self_iid
                .clone()
                .into_iter()
                .map(|tamer| Op::PlaceUnderTamerFacedownFromDeckTop { tamer })
                .collect())
        },
        next: &EffectStage::Process(|ctx, _| {
            Ok(ctx
                .pick_digimon_prompt(
                    Filter::your_digimon().with_trait(&query::GRANT_BB),
                    false,
                    &TARGET,
                )?
                .map_or(Outcome::Nothing, |iid| {
                    Outcome::Sequence(vec![
                        Op::GrantKeyword {
                            targets: vec![iid.clone()],
                            keyword: Kw::Collision,
                            duration: Duration::ThisTurn,
                        },
                        Op::GrantKeyword {
                            targets: vec![iid],
                            keyword: Kw::Blocker,
                            duration: Duration::ThisTurn,
                        },
                    ])
                }))
        }),
    },
});

pub static CARD: CardDef = CardDef {
    number: "BT26-093",
    name: "咲夜レーナ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::GLOWING_DAWN, TypeTrait::BEATBREAK],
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
                "[Start of Your Main Phase] By placing 1 [BEATBREAK] trait card from your hand face down under this Tamer, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴「ビートブレイク」を持つカード1枚をこのテイマーの下に裏向きで置くことで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，將1張擁有「覺醒節拍」特徵的卡片背面朝上放置在此馴獸師下面，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“觉醒节拍”特征的卡牌正面朝下置于此驯兽师最下方，并《抽1张卡》，且内存值+1。",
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
                "[All Turns] When a Digimon attacks, by suspending this Tamer, place the top card of your deck face down under this Tamer. After, 1 of your [BEATBREAK] trait Digimon gains ＜Collision＞ and ＜Blocker＞ for the turn.",
                "【お互いのターン】デジモンがアタックしたとき、このテイマーをレストさせることで、自分のデッキの上から1枚をこのテイマーの下に裏向きで置く。さらに、ターン終了まで、特徴「ビートブレイク」を持つ自分のデジモン1体は≪衝突≫と≪ブロッカー≫を得る。",
                "【雙方回合】數碼寶貝攻擊時，使此馴獸師休息，從我方卡組上面將1張卡片背面朝上放置在此馴獸師下面。而且，在回合結束前，我方1隻擁有「覺醒節拍」特徵的數碼寶貝獲得《衝突》和《格擋》。",
                "【双方的回合】当数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并将我方卡组最上方的1张卡牌正面朝下置于此驯兽师最下方。接着，直到回合结束为止，我方1只拥有“觉醒节拍”特征的数码宝贝获得《冲突》和《阻挡者》效果。",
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
                stages: &STORE,
            },
        ),
        Effect::staged(
            When::WhenAnyDigimonAttacks,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &GRANT,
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
        ..body("T539-093-FILL", 3, 1000)
    };
    static DS: CardDef = CardDef {
        traits: &[TypeTrait::BEATBREAK],
        ..body("T539-093-DS", 4, 7000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-093-SEC",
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
    fn main_start_stores_matching_hand_card_before_draw_and_memory_and_security_plays_free() {
        let r = Registry::new(vec![&CARD, &FILL, &DS, &SEC]);
        for seat in 0..2 {
            for qualified in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.phase = Phase::Breeding;
                    g.memory = if seat == 0 { 2 } else { -2 };
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[seat].hand =
                        vec![if qualified { DS.number } else { FILL.number }.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                    finish(&mut e, &r, step, accept);
                    let paid = qualified && accept;
                    assert_eq!(
                        e.committed().players[seat].battle[0]
                            .stored_facedown()
                            .len(),
                        usize::from(paid)
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        12 - usize::from(paid)
                    );
                    assert_eq!(e.committed().players[seat].hand.len(), 1);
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
    fn any_turn_attack_pays_suspend_before_deck_storage_and_both_keyword_grants() {
        let r = Registry::new(vec![&CARD, &FILL, &DS, &SEC]);
        for seat in 0..2 {
            for own in [false, true] {
                for accept in [false, true] {
                    let active = if own { seat } else { 1 - seat };
                    let mut g = setup(active);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into()]),
                        Instance::new(2, vec![DS.number.into()]),
                    ];
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                    let mut e = Engine::new(g, &r);
                    let mut step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: if own { 2 } else { 20 },
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    for _ in 0..64 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let d = e.decision().unwrap();
                        let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                            Answer::Number(0)
                        } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(None)
                        } else if d.prompt.intent == PickIntent::Block {
                            if matches!(d.kind.selection_kind(),DecisionKind::ChooseDigimon{min,..} if *min>0)
                            {
                                crate::card_test_choices::first_complete_selection(&d.kind)
                            } else {
                                Answer::Iids(vec![])
                            }
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                        step = answer(&mut e, &r, a)
                    }
                    assert_eq!(step, StepResult::Idle);
                    assert_eq!(e.committed().players[seat].battle[0].suspended, accept);
                    assert_eq!(
                        e.committed().players[seat].battle[0]
                            .stored_facedown()
                            .len(),
                        usize::from(accept)
                    );
                    for keyword in [Property::Collision, Property::Blocker] {
                        assert_eq!(crate::has_keyword(e.game(), &r, 2, keyword), accept)
                    }
                    let step = input(&mut e, &r, Ok(Action::Pass));
                    finish(&mut e, &r, step, false);
                    for keyword in [Property::Collision, Property::Blocker] {
                        assert!(!crate::has_keyword(e.game(), &r, 2, keyword))
                    }
                }
            }
        }
    }
}
