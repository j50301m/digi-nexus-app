//! BT26-036 Lalamon / ララモン — digimon; green; Lv.3; DP 1000; play cost 3.
//! Form: 成長期; Attribute: データ種; Traits: 植物型 / セイバーズ.
//! Digivolve: [{"colors": ["green"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[DATA SQUAD] trait: Cost 0
//! [When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Vegetation], [Fairy] or [DATA SQUAD] trait or 1 green Tamer card among them to the hand. Return the rest to the bottom of the deck.
//! inherited_effect (en): [When Attacking] [Once Per Turn] You may suspend 1 of your opponent's Digimon.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.2:コスト0
//! 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴「植物型」/「妖精型」/「セイバーズ」を持つカードか緑のテイマーカード1枚を手札に加える。残りはデッキの下に戻す。
//! inherited_effect (ja): 【アタック時】[ターン1回]相手のデジモン1体をレストできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.2:消耗值0【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「植物型」/「妖精型」/「拯救隊」特徵的卡片或綠色馴獸師卡加入手牌。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］可使對方1隻數碼寶貝休息。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.2：费用0
//! 【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“植物型”/“妖精型”/“拯救队”特征的卡牌或1张绿色驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]可以将对方的1只数码宝贝转换为休息状态。
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_036 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_036::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, a| {
            let Some(batch) = a.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let revealed = ctx.revealed(&batch);
            let picks = pick_cards_from_revealed_where(
                ctx,
                &revealed,
                |d| {
                    query::PLANT.matches(&d)
                        || query::FAIRY.matches(&d)
                        || query::DS.matches(&d)
                        || (d.is_tamer_card() && d.has_color(Color::Green))
                },
                1,
                1,
                &SEARCH,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(picks)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
fn suspend(ctx: &ActivationCtx) -> RunResult {
    let candidates = ctx.all_digimons(Filter::opponent_digimon());
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(candidates, 1, 1, &SUSPEND)?
                .into_iter()
                .map(|iid| Op::Suspend { iid })
                .collect(),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "BT26-036",
    name: "ララモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::VEGETATION, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Vegetation], [Fairy] or [DATA SQUAD] trait or 1 green Tamer card among them to the hand. Return the rest to the bottom of the deck.",
                "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴「植物型」/「妖精型」/「セイバーズ」を持つカードか緑のテイマーカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「植物型」/「妖精型」/「拯救隊」特徵的卡片或綠色馴獸師卡加入手牌。其餘卡片放回卡組下面。",
                "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“植物型”/“妖精型”/“拯救队”特征的卡牌或1张绿色驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may suspend 1 of your opponent's Digimon.",
                "【アタック時】[ターン1回]相手のデジモン1体をレストできる。",
                "【攻擊時】［每回合1次］可使對方1隻數碼寶貝休息。",
                "【攻击时】[每回合1次]可以将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: suspend,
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
        number: "T538-036-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-036-HOST",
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
        number: "T538-036-DELETE",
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
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                Answer::Indices(
                    constraints
                        .complete_order(
                            &(0..options.len()).collect::<Vec<_>>(),
                            &(0..options.len()).collect::<Vec<_>>(),
                        )
                        .expect("complete order"),
                )
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static GREEN_TAMER: CardDef = CardDef {
        number: "T538-036-GREEN-TAMER",
        name: "Green Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        ..CardDef::EMPTY
    };
    static PLANT: CardDef = CardDef {
        number: "T538-036-PLANT",
        name: "Plant",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        traits: &[TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    #[test]
    fn mandatory_reveal_adds_one_trait_card_or_green_tamer_and_orders_the_rest() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &GREEN_TAMER, &PLANT]);
        for seat in 0..2 {
            for found in [FILL.number, GREEN_TAMER.number, PLANT.number] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].deck[11] = found.into();
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, true);
                let added = found != FILL.number;
                assert_eq!(e.committed().players[seat].hand.len(), usize::from(added));
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    12 - usize::from(added)
                );
                if added {
                    assert_eq!(e.committed().players[seat].hand[0], found);
                }
            }
        }
    }
    #[test]
    fn inherited_attack_suspends_only_opponent() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &GREEN_TAMER, &PLANT]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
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
            assert!(e.committed().players[1 - seat].battle[0].suspended);
        }
    }

    #[test]
    fn actual_breeding_move_reveals_adds_one_matching_card_and_returns_the_rest() {
        let r = Registry::new(vec![&CARD, &FILL, &GREEN_TAMER, &PLANT]);
        for seat in 0..2 {
            for found in [FILL.number, GREEN_TAMER.number, PLANT.number] {
                let mut g = setup(seat);
                g.phase = Phase::Breeding;
                g.players[seat].breeding = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[seat].deck[11] = found.into();
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                assert_eq!(step, StepResult::AwaitDecision);
                let step = answer(&mut e, &r, Answer::Number(1));
                finish(&mut e, &r, step, true);
                let added = found != FILL.number;
                assert!(e.committed().players[seat].breeding.is_empty());
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(CARD.number)
                );
                assert_eq!(e.committed().players[seat].hand.len(), usize::from(added));
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    12 - usize::from(added)
                );
                if added {
                    assert_eq!(e.committed().players[seat].hand[0], found);
                }
            }
        }
    }
}
