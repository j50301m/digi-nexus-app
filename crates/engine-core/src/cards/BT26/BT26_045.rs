//! BT26-045 GranKuwagamon / グランクワガーモン — digimon; green; Lv.6; DP 11000; play cost 11.
//! Form: 究極体; Attribute: フリー; Traits: 昆虫型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["green"], "cost": 3, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Insectoid]/[TS] trait: Cost 3
//! When this card would be played, if your hand has fewer cards than your opponent's, reduce the cost by 4.[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 level 4 or lower [Insectoid] or [Titan] trait Digimon card from your hand without paying the cost.[Your Turn] All of your [Insectoid] or [Titan] trait Digimon gain ＜Alliance＞, ＜Piercing＞ and ＜Vortex＞.
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「昆虫型」/「TS」を持つLv.5:コスト3
//! このカードが登場するとき、自分の手札が相手より少ないなら、支払うコスト-4。【登場時】【進化時】【アタック時】[ターン1回]自分の手札から、特徴「昆虫型」/「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わず登場できる。【自分のターン】特徴「昆虫型」/「タイタン族」を持つ自分のデジモン全ては≪連携≫と≪貫通≫と≪ヴォルテクス≫を得る。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「昆蟲型」/「TS」特徵Lv.5:消耗值3這張卡片登場時，若我方手牌張數比對方少，耗費的消耗值-4。【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌中，1張擁有「昆蟲型」/「泰坦族」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。【我方回合】我方全數擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝獲得《聯手》和《貫通》和《渦旋》。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“昆虫型”/“TS”特征的Lv.5：费用3
//! 当此卡牌将要登场时，若我方持有的手牌少于对方，则需支付的费用-4。
//! 【登场时】【进化时】【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张拥有“昆虫型”/“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌。
//! 【我方的回合】我方所有拥有“昆虫型”/“泰坦族”特征的数码宝贝获得《联协》《贯通》和《旋风》效果。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7036, Q7037, Q7038.
use crate::card_query::catalog::bt26_045 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_045::*;
fn discount(ctx: &Ctx) -> RunResult {
    let Some((p, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *p != ctx.controller
        || card.as_str() != CARD.number
        || ctx.game.hand_len(ctx.controller) >= ctx.game.hand_len(1 - ctx.controller)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(4)))
}
fn play(ctx: &ActivationCtx) -> RunResult {
    Ok(ops_or_nothing(
        pick_free_play_from_zones_gated(
            ctx,
            &[Zone::Hand],
            |d| {
                d.is_digimon_card()
                    && d.printed_level().at_most(4)
                    && (query::INSECT.matches(&d) || query::TITAN.matches(&d))
            },
            &PLAY,
        )?
        .into_iter()
        .collect(),
    ))
}
fn family(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && (query::AURA_INSECT.matches(d) || query::AURA_TITAN.matches(d))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-045",
    name: "グランクワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    form: Form::Mega,
    attribute: Attribute::Free,
    traits: &[TypeTrait::INSECTOID, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["昆虫型"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if your hand has fewer cards than your opponent's, reduce the cost by 4.",
                "このカードが登場するとき、自分の手札が相手より少ないなら、支払うコスト-4。",
                "這張卡片登場時，若我方手牌張數比對方少，耗費的消耗值-4。",
                "当此卡牌将要登场时，若我方持有的手牌少于对方，则需支付的费用-4。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 level 4 or lower [Insectoid] or [Titan] trait Digimon card from your hand without paying the cost.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分の手札から、特徴「昆虫型」/「タイタン族」を持つLv.4以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌中，1張擁有「昆蟲型」/「泰坦族」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张拥有“昆虫型”/“泰坦族”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "aura",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] All of your [Insectoid] or [Titan] trait Digimon gain ＜Alliance＞, ＜Piercing＞ and ＜Vortex＞.",
                "【自分のターン】特徴「昆虫型」/「タイタン族」を持つ自分のデジモン全ては≪連携≫と≪貫通≫と≪ヴォルテクス≫を得る。",
                "【我方回合】我方全數擁有「昆蟲型」/「泰坦族」特徵的數碼寶貝獲得《聯手》和《貫通》和《渦旋》。",
                "【我方的回合】我方所有拥有“昆虫型”/“泰坦族”特征的数码宝贝获得《联协》《贯通》和《旋风》效果。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| discount(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: play,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(family),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Alliance),
                Modifier::Keyword(Property::Piercing),
                Modifier::Keyword(Property::Vortex),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-045-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-045-HOST",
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
        number: "T538-045-DELETE",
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
            let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static INSECT: CardDef = CardDef {
        number: "T538-045-INSECT",
        name: "Insect",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    #[test]
    fn play_discount_reads_the_hand_including_the_declared_card_and_aura_has_own_turn_scope() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &INSECT]);
        for seat in 0..2 {
            for fewer in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].hand = vec![FILL.number.into(); if fewer { 2 } else { 1 }];
                g.players[seat].battle = vec![Instance::new(1, vec![INSECT.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, false);
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        if fewer { 3 } else { -1 }
                    } else {
                        if fewer { -3 } else { 1 }
                    }
                );
                assert_eq!(
                    crate::has_keyword(e.game(), &r, 1, Property::Alliance),
                    fewer
                );
                if fewer {
                    for kw in [Property::Alliance, Property::Piercing, Property::Vortex] {
                        assert!(crate::has_keyword(e.game(), &r, 1, kw));
                    }
                    let step = input(&mut e, &r, Ok(Action::Pass));
                    finish(&mut e, &r, step, false);
                    assert!(!crate::has_keyword(e.game(), &r, 1, Property::Alliance));
                }
            }
        }
    }
    #[test]
    fn on_play_free_play_checks_both_type_and_level() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &INSECT]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand =
                vec![CARD.number.into(), INSECT.number.into(), HOST.number.into()];
            g.players[1 - seat].hand = vec![FILL.number.into(); 4];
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
            assert_eq!(e.committed().players[seat].battle.len(), 2);
            assert_eq!(e.committed().players[seat].hand[0], HOST.number);
            assert_eq!(e.committed().memory, if seat == 0 { 3 } else { -3 });
        }
    }
    #[test]
    fn aura_alliance_can_pay_the_just_played_insect_and_piercing_checks_twice() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &INSECT]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].hand = vec![INSECT.number.into()];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![HOST.number.into()]).with_suspended(true)];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(20),
                }),
            );
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("real attack effect or Alliance");
                let requested = match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                        options
                            .iter()
                            .position(|o| o.effect_ref.as_ref().is_some_and(|r| r.id == "main-2"))
                            .unwrap_or(0) as i32,
                    ),
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&100) => {
                        Answer::Iids(vec![100])
                    }
                    _ => crate::card_test_choices::first_complete_selection(&d.kind),
                };
                step = answer(&mut e, &r, requested);
            }
            assert_eq!(step, StepResult::Idle);
            let ally = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.iid == 100)
                .expect("actual free-played insect");
            assert!(
                ally.played_this_turn && ally.suspended,
                "Q7038: newly played ally actually paid Alliance"
            );
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert_eq!(
                e.committed().players[1 - seat].security.len(),
                3,
                "Alliance +1 and actual granted Piercing after the field battle"
            );
        }
    }
    #[test]
    fn aura_vortex_allows_a_new_insect_to_attack_at_turn_end() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &INSECT]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]).with_suspended(true),
                Instance::new(2, vec![INSECT.number.into()]).with_played_this_turn(true),
            ];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![FILL.number.into()]).with_suspended(true)];
            let mut e = Engine::new(g, &r);
            let mut step = input(&mut e, &r, Ok(Action::Pass));
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("actual Vortex");
                let requested = match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                        options
                            .iter()
                            .position(|o| o.iid == Some(2))
                            .expect("new insect's actual Vortex") as i32,
                    ),
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                        Answer::Iids(vec![20])
                    }
                    DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![]),
                    _ => crate::card_test_choices::first_complete_selection(&d.kind),
                };
                step = answer(&mut e, &r, requested);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("new insect")
                    .suspended
            );
            assert_eq!(e.committed().turn, 1 - seat);
        }
    }
    static FIFTH_SOURCE: CardDef = CardDef {
        number: "T538-045-FIFTH-SOURCE",
        name: "Fifth level source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        traits: &[TypeTrait::INSECTOID, TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };

    #[test]
    fn actual_evolution_then_attack_free_plays_only_once_from_the_shared_frame() {
        let r = Registry::new(vec![&CARD, &FILL, &FIFTH_SOURCE, &INSECT]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![FIFTH_SOURCE.number.into()])];
            g.players[seat].hand = vec![
                CARD.number.into(),
                INSECT.number.into(),
                INSECT.number.into(),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].battle.len(), 2);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].battle.len(), 2);
            assert_eq!(
                e.committed().players[seat]
                    .hand
                    .iter()
                    .filter(|c| c.as_str() == INSECT.number)
                    .count(),
                1,
                "an eligible second card is not played at the later attack timing"
            );
        }
    }
}
