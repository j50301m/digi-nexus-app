//! EX13-022 AeroVeedramon / エアロブイドラモン — digimon; blue; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Vaccine; Traits: 聖竜型 / CS.
//! Digivolve: [{"colors": ["blue"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3
//! [On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 Tamer card with [Veedramon] in its text from your hand without paying the cost.[All Turns] [Once Per Turn] When any of your Tamers are played, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon with [Veedramon] in its name suspends, it may unsuspend.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「CS」を持つLv.4:コスト3
//! 【登場時】【進化時】【アタック時】[ターン1回]自分の手札から、「ブイドラモン」の記述があるテイマーカード1枚をコストを支払わず登場できる。【お互いのターン】[ターン1回]自分のテイマーが登場したとき、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]名称に「ブイドラモン」を含むこのデジモンがレストしたとき、このデジモンをアクティブにできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「CS」特徵Lv.4:消耗值3【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌中，1張有記載「V龍獸」的馴獸師卡不需耗費消耗值即可登場。【雙方回合】［每回合1次］我方馴獸師登場時，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］名稱包含「V龍獸」的此數碼寶貝休息時，此數碼寶貝可置為活動狀態。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“CS”特征的Lv.4：费用3
//! 【登场时】【进化时】【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张记述有“V龙兽”的驯兽师卡牌。
//! 【双方的回合】[每回合1次]当我方的驯兽师登场时，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当名称中包含“V龙兽”的此数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。
//! security_effect (zh-Hans): none
//! Q&A: Q7264.
use crate::card_query::catalog::ex13_022 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_022::*;
fn play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |c| c.is_tamer_card() && query::VEEDRAMON.matches(&c),
        &PLAY,
    )
}
fn restrict(ctx: &Ctx) -> RunResult {
    let ids = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|c| c.is_digimon_card() || c.is_tamer_card())
        })
        .map(|i| i.iid())
        .collect();
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(ids, 1, 1, &RESTRICT)?
            .into_iter()
            .map(|iid| Op::Restrict {
                iid,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
    ))
}
static PLAY_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: play,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-022",
    name: "エアロブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::HOLY_DRAGON, TypeTrait::CS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            traits: &["CS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 Tamer card with [Veedramon] in its text from your hand without paying the cost.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分の手札から、「ブイドラモン」の記述があるテイマーカード1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方手牌中，1張有記載「V龍獸」的馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张记述有“V龙兽”的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Tamers are played, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【お互いのターン】[ターン1回]自分のテイマーが登場したとき、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【雙方回合】［每回合1次］我方馴獸師登場時，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【双方的回合】[每回合1次]当我方的驯兽师登场时，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Veedramon] in its name suspends, it may unsuspend.",
                "【お互いのターン】[ターン1回]名称に「ブイドラモン」を含むこのデジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］名稱包含「V龍獸」的此數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当名称中包含“V龙兽”的此数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        PLAY_BOX.at(When::OnPlay),
        PLAY_BOX.at(When::WhenDigivolving),
        PLAY_BOX.at(When::WhenAttacking),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event.tamer_plays().any(|p| p.player == ctx.controller)
                })),
                run: |ctx| restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::Suspended{members}if members.iter().any(|m|Some(&m.iid)==ctx.self_iid.as_ref()&&m.facts.matches_name(&query::HOST))),
                )),
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(Outcome::Nothing);
                    };
                    ctx.activate_selection(&UNSUSPEND, |_| {
                        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
                    })
                    .map(|o| o.unwrap_or(Outcome::Nothing))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T540-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T540-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::CS],
        ..body("T540-022-SOURCE", "Source", 4)
    };
    static HOST: CardDef = body("T540-022-HOST", "ブイドラモン", 6);
    static WRONG_HOST: CardDef = body("T540-022-WRONG-HOST", "Other", 6);
    static TAMER: CardDef = CardDef {
        number: "T540-022-TAMER",
        name: "ブイドラモン",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static WRONG: CardDef = CardDef {
        number: "T540-022-WRONG",
        name: "Other",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = body("T540-022-ENEMY", "Enemy", 5);
    static DRIVER: CardDef = CardDef {
        number: "T540-022-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .all_digimons(Filter::any_digimon().min_level(6))
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::Suspend { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_cs_evolution_free_plays_only_the_text_tamer_and_shares_its_attack_limit() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &TAMER, &WRONG, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for matching in [false, true] {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    let target = if matching { TAMER.number } else { WRONG.number };
                    game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                    game.players[seat].hand =
                        vec![CARD.number.into(), target.into(), target.into()];
                    game.players[1 - seat].battle =
                        vec![Instance::new(20, vec![ENEMY.number.into()])];
                    let mut engine = Engine::new(game, &registry);
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }),
                    );
                    finish(&mut engine, &registry, step, accept);
                    let played = matching && accept;
                    assert_eq!(
                        engine.committed().players[seat]
                            .hand
                            .iter()
                            .filter(|c| *c == target)
                            .count(),
                        if played { 1 } else { 2 }
                    );
                    assert_eq!(engine.committed().memory, if seat == 0 { 7 } else { -7 });
                    if played {
                        let step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        finish(&mut engine, &registry, step, true);
                        assert_eq!(
                            engine.committed().players[seat]
                                .hand
                                .iter()
                                .filter(|c| *c == target)
                                .count(),
                            1
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn actual_own_tamer_play_restricts_an_opponent_even_if_the_tamer_has_no_text_match() {
        let registry = Registry::new(vec![&CARD, &WRONG, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            game.players[seat].hand = vec![WRONG.number.into()];
            game.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut engine, &registry, step, true);
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            assert!(
                !crate::legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player
                    })
            );
        }
    }
    #[test]
    fn actual_self_suspend_uses_the_name_condition_on_either_turn_and_the_inherited_once_limit() {
        let registry = Registry::new(vec![&CARD, &HOST, &WRONG_HOST, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for matching in [false, true] {
                    for inherited in [false, true] {
                        for accept in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let mut game = setup(actor);
                            let host = if matching {
                                HOST.number
                            } else {
                                WRONG_HOST.number
                            };
                            game.players[seat].battle = vec![Instance::new(
                                1,
                                if inherited {
                                    vec![CARD.number.into(), host.into()]
                                } else {
                                    vec![host.into()]
                                },
                            )];
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![DRIVER.number.into()]));
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            assert_eq!(
                                engine.committed().players[seat].battle[0].suspended,
                                !(matching && inherited && accept)
                            );
                            if matching && inherited && accept {
                                let step = input(
                                    &mut engine,
                                    &registry,
                                    Ok(Action::ActivateMain { iid: 9 }),
                                );
                                finish(&mut engine, &registry, step, true);
                                assert!(engine.committed().players[seat].battle[0].suspended);
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::OnPlay,
        );
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::WhenAttacking,
        );
    }
}
