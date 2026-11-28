//! BT26-065 Falcomon / ファルコモン — digimon; purple; Lv.3; DP 1000; play cost 3.
//! Form: 成長期; Attribute: ワクチン種; Traits: 鳥型 / セイバーズ.
//! Digivolve: [{"colors": ["purple"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[DATA SQUAD] trait: Cost 0
//! [On Play] Reveal the top 3 cards of your deck. Add 1 [Keenan Crier] or card with the [DATA SQUAD] trait and 1 purple card with [Ravemon] in its name or [Avian] or [Bird] in any of its traits among them to the hand. Return the rest to the bottom of the deck.
//! inherited_effect (en): [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.2:コスト0
//! 【登場時】自分のデッキの上から3枚オープンする。その中の「イクト」か特徴「セイバーズ」を持つカード1枚と紫の、名称に「レイヴモン」を含むか特徴に「鳥」を含むカード1枚を手札に加える。残りはデッキの下に戻す。
//! inherited_effect (ja): 【アタック時】[ターン1回]≪1ドロー≫し、自分の手札1枚を破棄する。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.2:消耗值0【登場時】從我方卡組最上面翻開3張卡片。將其中1張「郁人」或擁有「拯救隊」特徵的卡片和1張紫色、名稱包含「鴉神獸」或含有「鳥」特徵的卡片加入手牌。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］《1抽》、廢除我方手牌1張。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.2：费用0
//! 【登场时】翻开我方卡组最上方的3张卡牌。将其中1张“郁人”或拥有“拯救队”特征的卡牌和1张名称中包含“渡鸦兽”或特征中包含“鸟”的紫色卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7088.
use crate::card_query::catalog::bt26_065 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_065::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let first = revealed_offsets_where(&revealed, |d| {
                query::KEENAN.matches(&d) || query::DS.matches(&d)
            });
            let second = revealed_offsets_where(&revealed, |d| {
                d.has_color(Color::Purple)
                    && (query::RAVEMON.matches(&d) || query::BIRD.matches(&d))
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: FIRST_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(FIRST_GROUP.clone()),
                            eligible: joint_first_role_cands(&first, &second),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: SECOND_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(SECOND_GROUP.clone()),
                            eligible: second,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut taken = sets.into_iter().flatten().collect::<Vec<_>>();
            taken.sort_unstable();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(taken)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-065",
    name: "ファルコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::AVIAN, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Keenan Crier] or card with the [DATA SQUAD] trait and 1 purple card with [Ravemon] in its name or [Avian] or [Bird] in any of its traits among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「イクト」か特徴「セイバーズ」を持つカード1枚と紫の、名称に「レイヴモン」を含むか特徴に「鳥」を含むカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張「郁人」或擁有「拯救隊」特徵的卡片和1張紫色、名稱包含「鴉神獸」或含有「鳥」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张“郁人”或拥有“拯救队”特征的卡牌和1张名称中包含“渡鸦兽”或特征中包含“鸟”的紫色卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターン1回]≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【攻擊時】［每回合1次］《1抽》、廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
    ],
    effects: &[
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
    static FILL: CardDef = CardDef {
        number: "T539-065-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FIRST: CardDef = CardDef {
        number: "T539-065-FIRST",
        name: "First role",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        traits: &[TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static SECOND: CardDef = CardDef {
        number: "T539-065-SECOND",
        name: "レイヴモンX",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        traits: &[TypeTrait::GIANT_BIRD],
        ..CardDef::EMPTY
    };
    static OVERLAP: CardDef = CardDef {
        number: "T539-065-OVERLAP",
        name: "レイヴモンX",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        traits: &[TypeTrait::DATA_SQUAD, TypeTrait::GIANT_BIRD],
        ..CardDef::EMPTY
    };
    static WRONG_COLOR: CardDef = CardDef {
        number: "T539-065-WRONG",
        name: "レイヴモンX",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        traits: &[TypeTrait::GIANT_BIRD],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T539-065-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    static READY: CardDef = CardDef {
        number: "T539-065-READY",
        name: "Ready",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Unsuspend {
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
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual pause");
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &d.kind {
                greedy_role_answer(roles)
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
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_play_adds_distinct_roles_and_returns_all_unselected_cards() {
        let r = Registry::new(vec![&CARD, &FILL, &FIRST, &SECOND, &OVERLAP, &WRONG_COLOR]);
        for seat in 0..2 {
            for overlap in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].deck[11] = FIRST.number.into();
                g.players[seat].deck[10] = if overlap {
                    OVERLAP.number.into()
                } else {
                    SECOND.number.into()
                };
                g.players[seat].deck[9] = FILL.number.into();
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step);
                assert_eq!(e.committed().players[seat].hand.len(), 2);
                assert!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .any(|c| c == FIRST.number)
                );
                assert!(e.committed().players[seat].hand.iter().any(|c| c
                    == if overlap {
                        OVERLAP.number
                    } else {
                        SECOND.number
                    }));
                assert_eq!(e.committed().players[seat].deck.len(), 10);
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(CARD.number)
                );
                assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
            }
        }
    }
    #[test]
    fn one_overlapping_card_cannot_be_added_twice_and_ineligible_cards_are_returned() {
        let r = Registry::new(vec![&CARD, &FILL, &FIRST, &SECOND, &OVERLAP, &WRONG_COLOR]);
        for seat in 0..2 {
            for top in [FILL.number, OVERLAP.number, WRONG_COLOR.number] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].deck[11] = top.into();
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step);
                let added = top == OVERLAP.number || false;
                assert_eq!(e.committed().players[seat].hand.len(), usize::from(added));
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    12 - usize::from(added)
                );
                if added {
                    assert_eq!(e.committed().players[seat].hand[0], top);
                }
            }
        }
    }
    #[test]
    fn actual_inherited_attacks_draw_then_trash_only_once_and_top_card_does_not() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &READY]);
        for seat in 0..2 {
            for inherited in [false, true] {
                let mut g = setup(seat);
                g.players[1 - seat].security = vec![SecCard::down(READY.number.into()); 5];
                g.players[seat].hand = vec![FILL.number.into()];
                g.players[seat].battle = vec![
                    Instance::new(
                        1,
                        if inherited {
                            vec![CARD.number.into(), HOST.number.into()]
                        } else {
                            vec![CARD.number.into()]
                        },
                    ),
                    Instance::new(2, vec![READY.number.into()]),
                ];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step);
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    12 - usize::from(inherited)
                );
                assert_eq!(
                    e.committed().players[seat].trash.len(),
                    usize::from(inherited)
                );
                assert_eq!(e.committed().players[seat].hand.len(), 1);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                finish(&mut e, &r, step);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step);
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    12 - usize::from(inherited)
                );
                assert_eq!(
                    e.committed().players[seat].trash.len(),
                    usize::from(inherited)
                );
                assert_eq!(e.committed().players[1 - seat].security.len(), 3);
            }
        }
    }
}
