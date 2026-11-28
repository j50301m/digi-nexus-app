//! BT26-074 Cerberusmon / ケルベロモン — digimon; purple / black; Lv.5; DP 7000; play cost 7.
//! Form: 完全体; Attribute: ワクチン種; Traits: 魔獣型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["purple", "black"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3
//! [On Play] [When Digivolving] [When Attacking] [Once Per Turn] If it's your turn, by trashing 1 card in your hand, you may use 1 Option card with the [Titan] trait from your trash with the cost reduced by 2.
//! inherited_effect (en): [On Deletion] Delete 1 of your opponent's Digimon with the lowest level.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.4:コスト3
//! 【登場時】【進化時】【アタック時】[ターン1回]自分のターンなら、自分の手札1枚を破棄することで、自分のトラッシュから、特徴「タイタン族」を持つオプションカード1枚を支払うコスト-2で使用できる。
//! inherited_effect (ja): 【消滅時】最もLv.の低い相手のデジモン1体を消滅させる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.4:消耗值3【登場時】【進化時】【攻擊時】［每回合1次］若是我方回合，廢除我方手牌1張，從我方廢卡區中，1張擁有「泰坦族」特徵的行動卡耗費消耗值-2即可使用。
//! inherited_effect (zh-Hant): 【消滅時】消滅對方1隻Lv.最低的數碼寶貝。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.4：费用3
//! 【登场时】【进化时】【攻击时】[每回合1次]若在我方的回合中，则可丢弃我方的1张手牌，并可以从我方的废弃区中，以需支付的费用-2使用1张拥有“泰坦族”特征的选项卡牌。
//! inherited_effect (zh-Hans): 【消灭时】消灭对方1只Lv.数值最低的数码宝贝。
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_074 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_074::*;
static PAY: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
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
            let p = ctx.controller;
            let candidates = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, id)| {
                    ctx.registry.get(id).is_some_and(|d| {
                        d.is_option_card()
                            && query::TITAN.matches(&d)
                            && ctx.option_card_usable_free(p, d)
                    })
                })
                .map(|(i, id)| (i, id.clone()))
                .collect::<Vec<_>>();
            if candidates.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(index) = ctx
                .pick_from_cards_prompt(
                    candidates.iter().map(|(_, id)| id.clone()).collect(),
                    0,
                    1,
                    &USE,
                )?
                .first()
                .and_then(|i| candidates.get(*i))
                .map(|(i, _)| *i)
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::UseOptionFree {
                player: p,
                source: OptionUseSource::Trash(index),
                payment: Payment::PrintedCost { discount: 2 },
                used_to_security: false,
                waive_color: false,
            }]))
        }),
    }),
};
fn deletion(ctx: &Ctx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(ids.iter().map(|i| ctx.level(i)));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    }
    let candidates = ids.into_iter().filter(|i| ctx.level(i) == min).collect();
    Ok(ctx
        .pick_from_iids_prompt(candidates, 1, 1, &DELETE)?
        .first()
        .cloned()
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-074",
    name: "ケルベロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::DARK_ANIMAL, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(4),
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
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] If it's your turn, by trashing 1 card in your hand, you may use 1 Option card with the [Titan] trait from your trash with the cost reduced by 2.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分のターンなら、自分の手札1枚を破棄することで、自分のトラッシュから、特徴「タイタン族」を持つオプションカード1枚を支払うコスト-2で使用できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］若是我方回合，廢除我方手牌1張，從我方廢卡區中，1張擁有「泰坦族」特徵的行動卡耗費消耗值-2即可使用。",
                "【登场时】【进化时】【攻击时】[每回合1次]若在我方的回合中，则可丢弃我方的1张手牌，并可以从我方的废弃区中，以需支付的费用-2使用1张拥有“泰坦族”特征的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's Digimon with the lowest level.",
                "【消滅時】最もLv.の低い相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻Lv.最低的數碼寶貝。",
                "【消灭时】消灭对方1只Lv.数值最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| deletion(ctx),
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
        ..body("T539-074-FILL", 3, 1000)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T539-074-BLUE", 5, 7000)
    };
    static OPTION: CardDef = CardDef {
        number: "T539-074-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        traits: &[TypeTrait::TITAN],
        play_cost: CardNumber::new(5),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-074-HOST", 4, 4000)
    };
    static LOW: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-074-LOW", 3, 3000)
    };
    static HIGH: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-074-HIGH", 4, 4000)
    };
    static LEVELLESS: CardDef = CardDef {
        number: "T539-074-NONE",
        card_type: CardType::Digimon,
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-074-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-074-ENEMY", 5, 10000)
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
    fn paid_shared_box_uses_the_just_trashed_option_for_play_evolution_and_attack_once() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &OPTION, &SEC]);
        for seat in 0..2 {
            for trigger in 0..3 {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    let action = if trigger == 0 {
                        g.players[seat].hand = vec![CARD.number.into(), OPTION.number.into()];
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    } else if trigger == 1 {
                        g.players[seat].hand = vec![CARD.number.into(), OPTION.number.into()];
                        g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }
                    } else {
                        g.players[seat].hand = vec![OPTION.number.into()];
                        g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                        Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player,
                        }
                    };
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, accept);
                    let initial = if trigger == 0 {
                        7
                    } else if trigger == 1 {
                        4
                    } else {
                        0
                    };
                    let spend = initial + 2 * i32::from(accept);
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 { 10 - spend } else { -10 + spend }
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .filter(|c| c.as_str() == OPTION.number)
                            .count(),
                        usize::from(accept)
                    );
                    assert_eq!(
                        e.committed().players[seat].hand.len(),
                        1 + usize::from(trigger == 1) - usize::from(accept)
                    );
                    if accept && trigger == 1 {
                        let host = e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                            .unwrap()
                            .iid;
                        let mut resumed = e.committed().clone();
                        resumed.players[seat]
                            .battle
                            .iter_mut()
                            .find(|i| i.iid == host)
                            .unwrap()
                            .suspended = false;
                        resumed.players[seat].hand.push(OPTION.number.into());
                        let mut e = Engine::new(resumed, &r);
                        let step = input(
                            &mut e,
                            &r,
                            Ok(Action::Attack {
                                attacker: host,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        finish(&mut e, &r, step, true);
                        assert_eq!(
                            e.committed().players[seat].hand.len(),
                            1 + usize::from(trigger == 1)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn opponent_turn_play_cannot_use_the_own_turn_only_box() {
        let r = Registry::new(vec![&CARD, &FILL, &OPTION, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].hand = vec![OPTION.number.into()];
            g.players[seat].trash = vec![OPTION.number.into()];
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[1 - seat].battle = vec![Instance::new(10, vec![CARD.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].hand.len(), 1);
            assert_eq!(
                e.committed().players[seat]
                    .trash
                    .iter()
                    .filter(|c| c.as_str() == OPTION.number)
                    .count(),
                1
            );
        }
    }
    #[test]
    fn inherited_deletion_selects_one_lowest_tie_while_level_less_and_higher_survive() {
        let r = Registry::new(vec![
            &CARD, &FILL, &BLUE, &LOW, &HIGH, &LEVELLESS, &ENEMY, &SEC,
        ]);
        for seat in 0..2 {
            for buried in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    if buried {
                        vec![CARD.number.into(), BLUE.number.into()]
                    } else {
                        vec![CARD.number.into()]
                    },
                )];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true),
                    Instance::new(21, vec![LOW.number.into()]),
                    Instance::new(22, vec![LOW.number.into()]),
                    Instance::new(23, vec![HIGH.number.into()]),
                    Instance::new(24, vec![LEVELLESS.number.into()]),
                ];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(20),
                    }),
                );
                finish(&mut e, &r, step, true);
                let ids = e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .map(|i| i.iid)
                    .collect::<Vec<_>>();
                assert_eq!(ids.contains(&21), !buried);
                assert!(ids.contains(&22) && ids.contains(&23) && ids.contains(&24));
            }
        }
    }
}
