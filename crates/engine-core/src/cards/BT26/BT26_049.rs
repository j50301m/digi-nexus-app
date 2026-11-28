//! BT26-049 Rosemon / ロゼモン — digimon; green; Lv.6; DP 12000; play cost 12.
//! Form: 究極体; Attribute: データ種; Traits: 妖精型 / セイバーズ.
//! Digivolve: [{"colors": ["green"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Lilamon]/Lv.5 w/[DATA SQUAD] trait: Cost 3
//! [When Digivolving] [When Attacking] [Once Per Turn] Suspend 2 of your opponent's Digimon or Tamers.[All Turns] [Once Per Turn] When any of your opponent's Digimon or Tamers suspend, or effects trash cards from under your Tamers, you may play or use 1 play or use cost 3 or lower [DATA SQUAD] trait card from your hand without paying the cost. For each suspended Digimon or Tamer, add 1 to the cost maximum.
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ライラモン」/特徴「セイバーズ」を持つLv.5:コスト3
//! 【進化時】【アタック時】[ターン1回]相手のデジモン/テイマー2体をレストさせる。【お互いのターン】[ターン1回]相手のデジモン/テイマーがレストしたときか、自分のテイマーの下のカードが効果で破棄されたとき、自分の手札から、特徴「セイバーズ」を持つ登場/使用コスト3以下のカード1枚をコストを支払わず登場/使用できる。レスト状態のデジモン/テイマー1体ごとに、この効果の登場/使用コスト上限+1。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「丁香獸」/擁有「拯救隊」特徵Lv.5:消耗值3【進化時】【攻擊時】［每回合1次］使對方2隻數碼寶貝/馴獸師休息。【雙方回合】［每回合1次］對方數碼寶貝/馴獸師休息時，或我方馴獸師下面的卡片因效果被廢除時，從我方手牌中，1張擁有「拯救隊」特徵登場/使用消耗值3以下的卡片不需耗費消耗值即可登場/使用。每有1隻休息狀態的數碼寶貝/馴獸師，此效果的登場/使用消耗值上限+1。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“丁香兽”/拥有“拯救队”特征的Lv.5：费用3
//! 【进化时】【攻击时】[每回合1次]将对方的2只数码宝贝/驯兽师转换为休息状态。
//! 【双方的回合】[每回合1次]当对方的数码宝贝/驯兽师转换为休息状态时，或当我方驯兽师下方的卡牌因效果被丢弃时，可以从我方的手牌中，不支付费用登场/使用1张拥有“拯救队”特征且登场费用/费用不高于3的卡牌。场上每存在1只休息状态的数码宝贝/驯兽师，此效果的登场费用/费用上限+1。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_049 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_049::*;
fn enemy_fields(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
fn event_matches(ctx: &Ctx) -> bool {
    match &ctx.event {
        Event::Suspended { members } => members
            .iter()
            .any(|m| m.owner != ctx.controller && (m.facts.is_digimon || m.facts.is_tamer)),
        _ => ctx
            .event
            .tamer_stored_trashes()
            .any(|(_, p)| p == ctx.controller),
    }
}
fn suspend(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        Simultaneous::Suspend {
            targets: ctx.pick_from_iids_prompt(enemy_fields(ctx), 2, 2, &SUSPEND)?,
        }
        .into_ops(),
    ))
}
fn play(ctx: &ActivationCtx) -> RunResult {
    let count = (0..2)
        .flat_map(|p| ctx.game.battle(p))
        .filter(|i| {
            i.suspended()
                && top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .count();
    let cap = 3_i32.saturating_add(count.min(i32::MAX as usize) as i32);
    let candidates = ctx.game.own_hand().iter().any(|id| {
        ctx.registry.get(id).is_some_and(|d| {
            query::DS.matches(&d)
                && if d.is_option_card() {
                    ctx.option_use_cost(ctx.controller, CardZone::Hand, &d)
                        .at_most(cap)
                } else {
                    d.play_cost().at_most(cap)
                }
        })
    });
    if !candidates {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let mut ops = vec![];
        play_or_use_free(
            ctx,
            &mut ops,
            PlayUsePermission::PlayOrUse,
            |d| {
                query::DS.matches(&d)
                    && if d.is_option_card() {
                        ctx.option_use_cost(ctx.controller, CardZone::Hand, &d)
                            .at_most(cap)
                    } else {
                        d.play_cost().at_most(cap)
                    }
            },
            &PLAY,
        )?;
        Ok(ops_or_nothing(ops))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-049",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::FAIRY, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ライラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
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
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Suspend 2 of your opponent's Digimon or Tamers.",
                "【進化時】【アタック時】[ターン1回]相手のデジモン/テイマー2体をレストさせる。",
                "【進化時】【攻擊時】［每回合1次］使對方2隻數碼寶貝/馴獸師休息。",
                "【进化时】【攻击时】[每回合1次]将对方的2只数码宝贝/驯兽师转换为休息状态。",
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
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon or Tamers suspend, or effects trash cards from under your Tamers, you may play or use 1 play or use cost 3 or lower [DATA SQUAD] trait card from your hand without paying the cost. For each suspended Digimon or Tamer, add 1 to the cost maximum.",
                "【お互いのターン】[ターン1回]相手のデジモン/テイマーがレストしたときか、自分のテイマーの下のカードが効果で破棄されたとき、自分の手札から、特徴「セイバーズ」を持つ登場/使用コスト3以下のカード1枚をコストを支払わず登場/使用できる。レスト状態のデジモン/テイマー1体ごとに、この効果の登場/使用コスト上限+1。",
                "【雙方回合】［每回合1次］對方數碼寶貝/馴獸師休息時，或我方馴獸師下面的卡片因效果被廢除時，從我方手牌中，1張擁有「拯救隊」特徵登場/使用消耗值3以下的卡片不需耗費消耗值即可登場/使用。每有1隻休息狀態的數碼寶貝/馴獸師，此效果的登場/使用消耗值上限+1。",
                "【双方的回合】[每回合1次]当对方的数码宝贝/驯兽师转换为休息状态时，或当我方驯兽师下方的卡牌因效果被丢弃时，可以从我方的手牌中，不支付费用登场/使用1张拥有“拯救队”特征且登场费用/费用不高于3的卡牌。场上每存在1只休息状态的数码宝贝/驯兽师，此效果的登场费用/费用上限+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspendedOrUnderTamerTrashed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(event_matches)),
                run: play,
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
        number: "T538-049-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-049-HOST",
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
        number: "T538-049-DELETE",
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

    static TAMER: CardDef = CardDef {
        number: "T538-049-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T538-049-OPTION",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::DATA_SQUAD],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T538-049-SUSPENDER",
        name: "Suspend",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        Simultaneous::Suspend {
                            targets: vec![ctx.game.test_reference(20), ctx.game.test_reference(21)],
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn opponent_suspension_counts_two_mixed_cards_and_free_plays_or_uses_exact_five() {
        let r = Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &TAMER, &OPTION, &SUSPENDER,
        ]);
        for seat in 0..2 {
            for option in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(2, vec![SUSPENDER.number.into()]),
                ];
                g.players[seat].hand =
                    vec![if option { OPTION.number } else { TAMER.number }.into()];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![TAMER.number.into()]),
                    Instance::new(21, vec![HOST.number.into()]),
                ];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().memory, if seat == 0 { 10 } else { -10 });
                assert!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .all(|c| c.as_str() != TAMER.number && c.as_str() != OPTION.number)
                );
                assert_eq!(
                    e.committed().players[seat].battle.len(),
                    if option { 2 } else { 3 }
                );
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    if option { 11 } else { 12 }
                );
            }
        }
    }
    #[test]
    fn shared_evolution_attack_box_suspends_two_before_the_free_play_budget() {
        let r = Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &TAMER, &OPTION, &SUSPENDER,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].hand = vec![TAMER.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![TAMER.number.into()]),
                Instance::new(21, vec![HOST.number.into()]),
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
            finish(&mut e, &r, step, true);
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .all(|i| i.suspended)
            );
            assert_eq!(e.committed().players[seat].battle.len(), 2);
        }
    }
    static STORED_TRASH_DRIVER: CardDef = CardDef {
        number: "T538-049-STORED-DRIVER",
        name: "Stored trash driver",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    Ok(Outcome::Sequence(vec![Op::TrashUnderTamerFacedownBottom {
                        tamer: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    static UNDER_BUDGET: CardDef = CardDef {
        number: "T538-049-UNDER-BUDGET",
        name: "Eligible partner",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static OVER_BUDGET: CardDef = CardDef {
        number: "T538-049-OVER-BUDGET",
        name: "Over-budget partner",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    #[test]
    fn stored_tamer_trash_works_on_either_turn_but_requires_own_tamer_cost_budget_and_opt() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST,
            &TAMER,
            &STORED_TRASH_DRIVER,
            &UNDER_BUDGET,
            &OVER_BUDGET,
        ]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for own_tamer in [false, true] {
                    for under_budget in [false, true] {
                        let actor = if own_turn { seat } else { 1 - seat };
                        let partner = if under_budget {
                            &UNDER_BUDGET
                        } else {
                            &OVER_BUDGET
                        };
                        let mut g = setup(actor);
                        g.players[seat]
                            .battle
                            .push(Instance::new(1, vec![CARD.number.into()]));
                        g.players[seat].hand = vec![partner.number.into(); 2];
                        g.players[actor]
                            .battle
                            .push(Instance::new(2, vec![STORED_TRASH_DRIVER.number.into()]));
                        g.players[if own_tamer { seat } else { 1 - seat }]
                            .battle
                            .push(
                                Instance::new(10, vec![TAMER.number.into()])
                                    .with_stored_facedown(vec![FILL.number.into(); 2]),
                            );
                        let mut e = Engine::new(g, &r);
                        for _ in 0..2 {
                            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                            finish(&mut e, &r, step, true);
                        }
                        let played = usize::from(own_tamer && under_budget);
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .filter(
                                    |i| i.stack_top().map(String::as_str) == Some(partner.number)
                                )
                                .count(),
                            played
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .hand
                                .iter()
                                .filter(|c| c.as_str() == partner.number)
                                .count(),
                            2 - played,
                            "same-turn OPT permits only one of two actual stored-trash triggers"
                        );
                    }
                }
            }
        }
    }
    static FIFTH_SOURCE: CardDef = CardDef {
        number: "T538-049-FIFTH-SOURCE",
        name: "Fifth level source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        traits: &[TypeTrait::INSECTOID, TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };

    #[test]
    fn actual_evolution_then_attack_does_not_repeat_the_shared_two_card_suspension() {
        let r = Registry::new(vec![&CARD, &FILL, &FIFTH_SOURCE, &TAMER]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![FIFTH_SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into(), TAMER.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![TAMER.number.into()]),
                Instance::new(21, vec![FILL.number.into()]),
                Instance::new(22, vec![TAMER.number.into()]),
                Instance::new(23, vec![FILL.number.into()]),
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
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .filter(|i| [20, 21].contains(&i.iid))
                    .all(|i| i.suspended)
            );
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            assert_eq!(
                step,
                StepResult::Idle,
                "used frame offers no second suspension window"
            );
            finish(&mut e, &r, step, true);
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .filter(|i| [22, 23].contains(&i.iid))
                    .all(|i| !i.suspended),
                "the later attack does not re-use the evolution's two-card suspension"
            );
        }
    }
}
