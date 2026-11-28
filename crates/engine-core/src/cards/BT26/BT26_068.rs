//! BT26-068 Devimon / デビモン — digimon; purple; Lv.4; DP 6000; play cost 6.
//! Form: 成熟期; Attribute: ウィルス種; Traits: 堕天使型 / イリアス / TS.
//! Digivolve: [{"colors": ["purple"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2
//! [On Play] [When Digivolving] If your hand has 5 or fewer cards, both players ＜Draw 2＞.[All Turns] [Once Per Turn] When effects add to your opponent's hand, by trashing 1 card in your hand, your opponent trashes 1 card in their hand.
//! inherited_effect (en): [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.3:コスト2
//! 【登場時】【進化時】自分の手札が5枚以下なら、お互いは≪2ドロー≫。【お互いのターン】[ターン1回]相手の手札が効果で増えたとき、自分の手札1枚を破棄することで、相手は自身の手札1枚を破棄する。
//! inherited_effect (ja): 【アタック時】[ターン1回]≪1ドロー≫し、自分の手札1枚を破棄する。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.3:消耗值2【登場時】【進化時】若我方手牌在5張卡片以下，雙方《2抽》。【雙方回合】［每回合1次］對方的手牌因效果增加時，廢除我方手牌1張，對方廢除自身手牌1張。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］《1抽》、廢除我方手牌1張。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.3：费用2
//! 【登场时】【进化时】若我方持有的手牌不多于5张，则双方《抽2张卡》。
//! 【双方的回合】[每回合1次]当对方的手牌因效果而增加时，则可丢弃我方的1张手牌，且对方丢弃其1张手牌。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。
//! security_effect (zh-Hans): none
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_068::*;
fn both_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.hand_len(ctx.controller) > 5 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 2,
        },
        Op::Draw {
            player: 1 - ctx.controller,
            n: 2,
        },
    ]))
}
static RESPONSE: EffectStage = EffectStage::If {
    condition: |ctx, _| matches!(&ctx.event,Event::CardAddedToHand{player,count} if *player!=ctx.controller&&*count>0),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &HAND,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let opp = 1 - ctx.controller;
            let count = usize::from(ctx.game.hand_len(opp) > 0) as u8;
            if count == 0 {
                return Ok(Outcome::Nothing);
            }
            let indices =
                ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, count, count, &OPPONENT)?;
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: opp,
                indices,
            }]))
        }),
    }),
};
pub static CARD: CardDef = CardDef {
    number: "BT26-068",
    name: "デビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::FALLEN_ANGEL, TypeTrait::ILIAD, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(3),
            cost: 2,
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
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If your hand has 5 or fewer cards, both players ＜Draw 2＞.",
                "【登場時】【進化時】自分の手札が5枚以下なら、お互いは≪2ドロー≫。",
                "【登場時】【進化時】若我方手牌在5張卡片以下，雙方《2抽》。",
                "【登场时】【进化时】若我方持有的手牌不多于5张，则双方《抽2张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects add to your opponent's hand, by trashing 1 card in your hand, your opponent trashes 1 card in their hand.",
                "【お互いのターン】[ターン1回]相手の手札が効果で増えたとき、自分の手札1枚を破棄することで、相手は自身の手札1枚を破棄する。",
                "【雙方回合】［每回合1次］對方的手牌因效果增加時，廢除我方手牌1張，對方廢除自身手牌1張。",
                "【双方的回合】[每回合1次]当对方的手牌因效果而增加时，则可丢弃我方的1张手牌，且对方丢弃其1张手牌。",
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
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターン1回]≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【攻擊時】［每回合1次］《1抽》、廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| both_draw(ctx),
            },
        ),
        Effect::staged(
            When::OpponentCardAddedToHand,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &RESPONSE,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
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
            colors: &[Color::Purple],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = body("T539-068-FILL", 3, 1000);
    static HOST: CardDef = body("T539-068-HOST", 5, 7000);
    static SEC: CardDef = CardDef {
        number: "T539-068-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static DRAW: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..body("T539-068-DRAW", 5, 7000)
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
    fn finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) -> Vec<Pid> {
        let mut choosers = vec![];
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            choosers.push(d.chooser);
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
        choosers
    }
    #[test]
    fn actual_play_and_evolution_check_hand_cap_then_both_players_draw() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for starting in [5, 6, 7] {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[seat]
                        .hand
                        .extend(vec![FILL.number.into(); starting]);
                    if evolve {
                        g.players[seat].battle = vec![Instance::new(1, vec![FILL.number.into()])];
                    }
                    let mut e = Engine::new(g, &r);
                    let action = if evolve {
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }
                    } else {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, false);
                    let drew = starting + usize::from(evolve) <= 5;
                    assert_eq!(
                        e.committed().players[seat].hand.len(),
                        starting + usize::from(evolve) + 2 * usize::from(drew)
                    );
                    assert_eq!(
                        e.committed().players[1 - seat].hand.len(),
                        2 * usize::from(drew)
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        12 - usize::from(evolve) - 2 * usize::from(drew)
                    );
                }
            }
        }
    }
    #[test]
    fn opponent_effect_hand_add_requires_own_payment_lets_opponent_choose_and_is_once_per_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC, &DRAW]);
        for seat in 0..2 {
            for own_hand in [0, 1] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![DRAW.number.into()]),
                        Instance::new(2, vec![CARD.number.into()]),
                    ];
                    g.players[seat].hand = vec![FILL.number.into(); own_hand];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                    let chosen = finish(&mut e, &r, step, accept);
                    let paid = own_hand > 0 && accept;
                    assert_eq!(
                        e.committed().players[seat].hand.len(),
                        own_hand - usize::from(paid)
                    );
                    assert_eq!(
                        e.committed().players[1 - seat].hand.len(),
                        usize::from(!paid)
                    );
                    if paid {
                        assert!(chosen.contains(&(1 - seat)));
                    }
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                    finish(&mut e, &r, step, accept);
                    assert_eq!(
                        e.committed().players[1 - seat].hand.len(),
                        1 + usize::from(!paid)
                    );
                }
            }
        }
    }
    #[test]
    fn inherited_attack_draw_then_trash_runs_from_the_buried_source() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC, &HOST]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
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
            assert_eq!(e.committed().players[seat].hand.len(), 0);
            assert_eq!(e.committed().players[seat].deck.len(), 11);
            assert_eq!(e.committed().players[seat].trash.len(), 1);
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
        }
    }
}
