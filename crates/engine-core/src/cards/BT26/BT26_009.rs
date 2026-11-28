//! BT26-009 Hyokomon / ヒョコモン — digimon; red; Lv.3; DP 2000; play cost 3.
//! Form: 成長期; Attribute: ワクチン種; Traits: ヒナ鳥型 / イリアス / TS.
//! Digivolve: [{"colors": ["red"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0
//! [Start of Your Main Phase] By trashing 1 card with [Chronomon] in its text or the [Shaman] trait from your hand, ＜Draw 1＞ and gain 1 memory.
//! inherited_effect (en): [When Attacking] [Once Per Turn] ＜Draw 1＞. Then, if your hand has 6 or more cards, return 1 card in your hand to the bottom of the deck.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.2:コスト0
//! 【自分のメインフェイズ開始時】自分の手札から、「クロノモン」の記述があるか特徴「神人型」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。
//! inherited_effect (ja): 【アタック時】[ターン1回]≪1ドロー≫。その後、自分の手札が6枚以上なら、自分の手札1枚をデッキの下に戻す。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.2:消耗值0【我方主要階段開始時】從我方手牌中，廢除1張有記載「柯羅諾獸」或擁有「神人型」特徵的卡片，《1抽》、記憶體+1。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］《1抽》。之後，若我方手牌在6張卡片以上，將我方1張手牌放回卡組下面。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.2：费用0
//! 【我方的主要阶段开始时】可从我方的手牌中，丢弃1张记述有“时空兽”或拥有“神人型”特征的卡牌，并《抽1张卡》，且内存值+1。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]《抽1张卡》。此后，若我方持有6张或更多的手牌，则将我方的1张手牌放回到卡组最下方。
//! security_effect (zh-Hans): none
//! Q&A: Q6963.
use crate::card_query::catalog::bt26_009 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_009::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| query::CHRONOMON.matches(&d) || query::SHAMAN.matches(&d),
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
fn inherited(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| {
            if ctx.game.hand_len(ctx.controller) < 6 {
                return Ok(Outcome::Nothing);
            }
            Ok(ctx
                .pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 1, 1, &RETURN)?
                .first()
                .map_or(Outcome::Nothing, |i| {
                    Outcome::Sequence(vec![Op::PlaceCardsOnDeckBottom {
                        order: PlacementOrder::Selected,
                        player: ctx.controller,
                        cards: vec![(Zone::Hand, *i)],
                    }])
                }))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "BT26-009",
    name: "ヒョコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::BIRD, TypeTrait::ILIAD, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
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
                "[Start of Your Main Phase] By trashing 1 card with [Chronomon] in its text or the [Shaman] trait from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、「クロノモン」の記述があるか特徴「神人型」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張有記載「柯羅諾獸」或擁有「神人型」特徵的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张记述有“时空兽”或拥有“神人型”特征的卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞. Then, if your hand has 6 or more cards, return 1 card in your hand to the bottom of the deck.",
                "【アタック時】[ターン1回]≪1ドロー≫。その後、自分の手札が6枚以上なら、自分の手札1枚をデッキの下に戻す。",
                "【攻擊時】［每回合1次］《1抽》。之後，若我方手牌在6張卡片以上，將我方1張手牌放回卡組下面。",
                "【攻击时】[每回合1次]《抽1张卡》。此后，若我方持有6张或更多的手牌，则将我方的1张手牌放回到卡组最下方。",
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
                stages: &PAY,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-009-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-009-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::SHAMAN, TypeTrait::TB, TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T538-009-DELETE",
        name: "Delete",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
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
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual pause");
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty(), "{:?}", e.refusals());
    }

    #[test]
    fn main_start_requires_matching_payment_before_draw_and_memory() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE]);
        for seat in 0..2 {
            for matches in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.phase = Phase::Breeding;
                    g.memory = if seat == 0 { 9 } else { -9 };
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[seat].hand =
                        vec![if matches { HOST.number } else { FILL.number }.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                    finish(&mut e, &r, step, accept);
                    let paid = matches && accept;
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            9 + i32::from(paid)
                        } else {
                            -9 - i32::from(paid)
                        }
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        12 - usize::from(paid)
                    );
                    assert_eq!(e.committed().players[seat].hand.len(), 1);
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .any(|card| card.as_str() == HOST.number),
                        paid
                    );
                }
            }
        }
    }
    #[test]
    fn inherited_draw_checks_the_updated_six_card_hand() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE]);
        for seat in 0..2 {
            for before in [4, 5] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    vec![CARD.number.into(), HOST.number.into()],
                )];
                g.players[seat].hand = vec![FILL.number.into(); before];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().players[seat].hand.len(), 5);
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    if before == 5 { 12 } else { 11 }
                );
            }
        }
    }
}
