//! BT26-099 Training Manual / トレーマニュアル — option; green; play cost 3.
//! Form: None; Attribute: None; Traits: DM.
//! Digivolve: [].
//! effect (en): ＜Use Req. ([DM] trait)＞ (Specified cards let you ignore color requirements.)[Main] Reveal the top 3 cards of your deck. Add 1 [DM] trait card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.[All Turns] When face-down cards are placed in any of your Digimon's digivolution cards, ＜Delay＞.・Any of those Digimon may digivolve into a level 6 or lower [DM] trait Digimon card in the hand without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] Activate this card's [Main] effects.
//! effect (ja): ≪使用条件《特徴「DM」》≫（指定のカードで色条件を無視できる）【メイン】自分のデッキの上から3枚オープンする。その中の特徴「DM」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。【お互いのターン】自分のデジモンの進化元に裏向きのカードが置かれたとき、≪ディレイ≫。・そのデジモンを手札の特徴「DM」を持つLv.6以下のデジモンカードにコストを支払わず進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードの【メイン】効果を発揮する。
//! effect (zh-Hant): 《使用條件《「DM」特徵》》（以指定的卡片可以無視顏色條件）【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「DM」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。【雙方回合】將背面朝上的卡片放置在我方數碼寶貝的進化元時，《延遲》。・該數碼寶貝不需耗費消耗值即可進化成手牌中擁有「DM」特徵Lv.6以下的數碼寶貝卡。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】發揮這張卡片的【主要】效果。
//! effect (zh-Hans): 《使用条件《特征“DM”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“DM”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。
//! 【双方的回合】当我方数码宝贝的进化源中放置正面朝下的卡牌时，《延迟》。
//! ·可以不支付费用将该数码宝贝进化成手牌中拥有“DM”特征且等级不高于Lv.6的数码宝贝卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】发动此卡牌的【主要】效果。
use crate::card_query::catalog::bt26_099 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_099::*;
fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let picks = pick_cards_from_revealed_where(
                ctx,
                &revealed,
                |d| query::SEARCH_DM.matches(d),
                1,
                1,
                &SEARCH,
            )?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(picks)],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}
static HOST: Capture<(), Iid> = Capture::new(
    |ctx, _| {
        let Event::UnderPlaced {
            host, face_down, ..
        } = &ctx.event
        else {
            return Ok(None);
        };
        Ok((*face_down > 0
            && ctx.game.battle(ctx.controller).any(|i| {
                i.iid() == *host
                    && top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
            }))
        .then(|| host.clone()))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, s| {
            let host = s.captured().clone();
            let mode = crate::effect_evolution::catalog::bt26_099::RESPECT.mode();
            let slots = ctx.effect_digivolve_candidates(
                &host,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| {
                    d.is_digimon_card()
                        && d.printed_level().at_most(6)
                        && query::EVOLVE_DM.matches(&d)
                },
            );
            if slots.is_empty() {
                return Ok(Outcome::Nothing);
            }
            ctx.optional_selection(&EVOLVE, |ctx| {
                let cards = slots
                    .iter()
                    .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
                    .collect();
                let Some(hand_index) = ctx
                    .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
                    .first()
                    .and_then(|i| slots.get(*i))
                    .copied()
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index,
                    payment: Payment::WithoutPaying,
                    requirements: mode,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            })
            .map(|o| o.unwrap_or(Outcome::Nothing))
        }),
    }),
);
static DELAY_STAGE: EffectStage = HOST.stage();
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_DM.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-099",
    name: "トレーマニュアル",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::DM],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Reveal the top 3 cards of your deck. Add 1 [DM] trait card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴「DM」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「DM」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“DM”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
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
                "[All Turns] When face-down cards are placed in any of your Digimon's digivolution cards, ＜Delay＞.・Any of those Digimon may digivolve into a level 6 or lower [DM] trait Digimon card in the hand without paying the cost.",
                "【お互いのターン】自分のデジモンの進化元に裏向きのカードが置かれたとき、≪ディレイ≫。・そのデジモンを手札の特徴「DM」を持つLv.6以下のデジモンカードにコストを支払わず進化できる。",
                "【雙方回合】將背面朝上的卡片放置在我方數碼寶貝的進化元時，《延遲》。・該數碼寶貝不需耗費消耗值即可進化成手牌中擁有「DM」特徵Lv.6以下的數碼寶貝卡。",
                "【双方的回合】当我方数码宝贝的进化源中放置正面朝下的卡牌时，《延迟》。\n·可以不支付费用将该数码宝贝进化成手牌中拥有“DM”特征且等级不高于Lv.6的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::staged(
            When::AnyUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_STAGE,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
    ],
    use_requirement: Some(use_requirement),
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
        ..body("T539-099-FILL", 3, 1000)
    };
    static HOST: CardDef = CardDef {
        traits: &[TypeTrait::DM],
        colors: &[Color::Green],
        ..body("T539-099-HOST", 3, 3000)
    };
    static TARGET: CardDef = CardDef {
        traits: &[TypeTrait::DM],
        colors: &[Color::Green],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T539-099-TARGET", 4, 6000)
    };
    static PLACER: CardDef = CardDef {
        number: "T539-099-PLACER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::PlaceFacedownAsDigivolution {
                        player: ctx.controller,
                        host: ctx.game.test_reference(1),
                        source: FacedownSource::DeckTop,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-099-SEC",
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
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                let ids = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&ids, &ids).unwrap())
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a)
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_use_and_security_main_reveal_add_one_then_place_this_card_in_battle() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &SEC]);
        for seat in 0..2 {
            for security in [false, true] {
                let mut g = setup(if security { 1 - seat } else { seat });
                g.players[seat].deck = vec![
                    FILL.number.into(),
                    FILL.number.into(),
                    HOST.number.into(),
                    FILL.number.into(),
                    FILL.number.into(),
                ];
                let action = if security {
                    g.players[seat].security = vec![SecCard::down(CARD.number.into())];
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                    Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }
                } else {
                    g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                    g.players[seat].hand = vec![CARD.number.into()];
                    Action::UseOption {
                        player: seat,
                        hand_idx: 0,
                    }
                };
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].hand,
                    vec![HOST.number.to_owned()]
                );
                assert_eq!(e.committed().players[seat].deck.len(), 4);
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                );
            }
        }
    }
    #[test]
    fn older_placed_delay_pays_this_option_before_free_legal_evolution_and_cannot_activate_same_turn()
     {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TARGET, &PLACER, &SEC]);
        for seat in 0..2 {
            for fresh in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![HOST.number.into()]),
                        Instance::new(2, vec![CARD.number.into()])
                            .with_effect_placement()
                            .with_entered_turn(if fresh { 5 } else { 4 }),
                        Instance::new(3, vec![PLACER.number.into()]),
                    ];
                    g.players[seat].hand = vec![TARGET.number.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
                    finish(&mut e, &r, step, accept);
                    let paid = !fresh && accept;
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 2),
                        !paid
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .stack_top()
                            .map(String::as_str),
                        Some(if paid { TARGET.number } else { HOST.number })
                    );
                    assert_eq!(e.committed().memory, if seat == 0 { 10 } else { -10 });
                }
            }
        }
    }
}
