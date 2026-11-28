//! EX13-021 Wingdramon / ウイングドラモン — digimon; blue / red; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Vaccine; Traits: 天竜型.
//! Digivolve: [{"colors": ["blue", "red"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Coredramon]: Cost 3
//! ＜Jamming＞[On Play] [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon. Then, 1 of their Digimon or Tamers can't suspend until their turn ends.[All Turns] This Digimon is also treated as Lv.6 [Slayerdramon] for [Examon]'s DNA digivolution.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon with [Dracomon] or [Examon] in its text suspends, it may unsuspend.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「コアドラモン」:コスト3
//! ≪ジャミング≫【登場時】【進化時】相手のデジモン1体の進化元を下から2枚破棄する。その後、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。【お互いのターン】このデジモンは「エグザモン」のジョグレス進化で、「スレイヤードラモン」・Lv.6としても扱う。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]「ドラコモン」/「エグザモン」の記述があるこのデジモンがレストしたとき、このデジモンをアクティブにできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「核龍獸」:消耗值3《干擾》【登場時】【進化時】從下面廢除對方1隻數碼寶貝的進化元卡2張。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。【雙方回合】此數碼寶貝在「艾克薩獸」的合體進化中，也可視為「斬龍獸」・Lv.6。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］有記載「天龍獸」/「艾克薩獸」的此數碼寶貝休息時，此數碼寶貝可置為活動狀態。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“核龙兽”：费用3
//! 《干扰》
//! 【登场时】【进化时】丢弃对方1只数码宝贝最下方的2张进化源。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。
//! 【双方的回合】在“艾可萨兽”的合步进化中，此数码宝贝也视为“斩龙兽”·Lv.6。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当记述有“龙仔兽”/“艾可萨兽”的此数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。
//! security_effect (zh-Hans): none
//! Q&A: Q7261, Q7262, Q7263.
use crate::card_query::catalog::ex13_021 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_021::*;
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
fn trash_then_restrict(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
        .into_iter()
        .map(|iid| Op::TrashBottomDigivolution {
            iid,
            count: Declared::Fixed(2),
        })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        restrict(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| restrict(ctx)))
    }
}
fn unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    ctx.activate_selection(&UNSUSPEND, |_| {
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static TRASH: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| trash_then_restrict(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-021",
    name: "ウイングドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::SKY_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("コアドラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Jamming＞", "≪ジャミング≫", "《干擾》", "《干扰》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon. Then, 1 of their Digimon or Tamers can't suspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン1体の進化元を下から2枚破棄する。その後、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【登場時】【進化時】從下面廢除對方1隻數碼寶貝的進化元卡2張。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【登场时】【进化时】丢弃对方1只数码宝贝最下方的2张进化源。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::DnaTreatAs(0)],
            id: "main-2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon is also treated as Lv.6 [Slayerdramon] for [Examon]'s DNA digivolution.",
                "【お互いのターン】このデジモンは「エグザモン」のジョグレス進化で、「スレイヤードラモン」・Lv.6としても扱う。",
                "【雙方回合】此數碼寶貝在「艾克薩獸」的合體進化中，也可視為「斬龍獸」・Lv.6。",
                "【双方的回合】在“艾可萨兽”的合步进化中，此数码宝贝也视为“斩龙兽”·Lv.6。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Dracomon] or [Examon] in its text suspends, it may unsuspend.",
                "【お互いのターン】[ターン1回]「ドラコモン」/「エグザモン」の記述があるこのデジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］有記載「天龍獸」/「艾克薩獸」的此數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当记述有“龙仔兽”/“艾可萨兽”的此数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        TRASH.at(When::OnPlay),
        TRASH.at(When::WhenDigivolving),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::Suspended{members}if members.iter().any(|m|Some(&m.iid)==ctx.self_iid.as_ref()&&query::HOST.matches_event(&m.facts))),
                )),
                run: unsuspend,
            },
        ),
    ],
    properties: &[Property::Jamming],
    dna_treat_as: &[DnaTreatAs {
        target_name: "エグザモン",
        turn: TurnScope::Always,
        target_origin: None,
        as_name: Some("スレイヤードラモン"),
        as_level: 6,
    }],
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
        ..body("T540-021-SOURCE", "コアドラモン", 4)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T540-021-HOST", "エグザモン", 6)
    };
    static WRONG: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T540-021-WRONG", "Other", 6)
    };
    static UNDER: CardDef = body("T540-021-UNDER", "Under", 3);
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-021-ENEMY", "Enemy", 5)
    };
    static TAMER: CardDef = CardDef {
        number: "T540-021-TAMER",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static DNA: CardDef = CardDef {
        colors: &[Color::Blue, Color::Green],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: None,
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: None,
                level: Some(6),
            },
            cost: 0,
        }],
        dna_card_reqs: &[[
            Some(DnaCardReq::Is("スレイヤードラモン")),
            Some(DnaCardReq::Is("ブレイクドラモン")),
        ]],
        ..body("T540-021-DNA", "エグザモン", 7)
    };
    static PARTNER: CardDef = body("T540-021-PARTNER", "ブレイクドラモン", 6);
    static DRIVER: CardDef = CardDef {
        number: "T540-021-DRIVER",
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
    fn real_special_evolution_trashes_the_bottom_two_and_can_restrict_a_different_tamer() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &UNDER, &ENEMY, &TAMER, &FILL, &SEC]);
        for seat in 0..2 {
            for under in 0..4 {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                game.players[seat].hand = vec![CARD.number.into()];
                let mut stack = vec![UNDER.number.into(); under];
                stack.push(ENEMY.number.into());
                game.players[1 - seat].battle = vec![
                    Instance::new(20, stack),
                    Instance::new(21, vec![TAMER.number.into()]),
                ];
                let mut engine = Engine::new(game, &registry);
                let mut step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                for _ in 0..32 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = engine.decision().unwrap();
                    let a = if d.prompt.label.as_ref() == Some(RESTRICT.text()) {
                        Answer::Iids(vec![21])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut engine, &registry, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    engine.committed().players[1 - seat].battle[0].stack().len(),
                    under.saturating_sub(2) + 1
                );
                assert_eq!(
                    engine.committed().players[1 - seat].trash.len(),
                    under.min(2)
                );
                assert_eq!(crate::effective_dp(engine.committed(), &registry, 20), 3000);
            }
        }
    }
    #[test]
    fn actual_field_dna_can_use_the_scoped_slayerdramon_level_six_identity() {
        let registry = Registry::new(vec![&CARD, &PARTNER, &DNA, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![PARTNER.number.into()]),
            ];
            game.players[seat].hand = vec![DNA.number.into()];
            assert_eq!(CARD.level, 5);
            let mut engine = Engine::new(game, &registry);
            let action = crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .into_iter()
                .find(|a| matches!(a, Action::DnaDigivolve { .. }))
                .expect("printed scoped DNA");
            let step = input(&mut engine, &registry, Ok(action));
            finish(&mut engine, &registry, step, true);
            assert_eq!(engine.committed().players[seat].battle.len(), 1);
            assert_eq!(
                engine.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(DNA.number)
            );
        }
    }
    #[test]
    fn actual_self_suspend_on_either_turn_only_unsuspends_the_matching_text_inherited_host_once() {
        let registry = Registry::new(vec![&CARD, &HOST, &WRONG, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for matching in [false, true] {
                    for inherited in [false, true] {
                        for accept in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let mut game = setup(actor);
                            let host = if matching { HOST.number } else { WRONG.number };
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
    fn the_selected_opponent_cannot_suspend_until_its_turn_ends() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[1 - seat].battle = vec![
                Instance::new(20, vec![ENEMY.number.into()]),
                Instance::new(21, vec![ENEMY.number.into()]),
            ];
            let mut engine = Engine::new(game, &registry);
            let mut step = input(
                &mut engine,
                &registry,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            for _ in 0..32 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().unwrap();
                let a = if d.prompt.label.as_ref() == Some(RESTRICT.text()) {
                    Answer::Iids(vec![21])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut engine, &registry, a);
            }
            assert_eq!(step, StepResult::Idle);
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            let attack = |iid| Action::Attack {
                attacker: iid,
                target: crate::AttackTargetData::Player,
            };
            let legal = crate::legal_actions(engine.committed(), &registry).unwrap();
            assert!(legal.contains(&attack(20)));
            assert!(!legal.contains(&attack(21)));
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            assert!(
                crate::legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&attack(21))
            );
        }
    }
    #[test]
    fn printed_keywords_change_actual_battles() {
        crate::state_selection_test_support::printed_keyword_battles(&CARD, &[Property::Jamming]);
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::OnPlay,
        );
    }
}
