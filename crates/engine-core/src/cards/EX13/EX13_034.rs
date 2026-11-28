//! EX13-034 Wisemon / ワイズモン — digimon; yellow / black; Lv.5; DP 6000; play cost 6.
//! Form: Ultimate; Attribute: Virus; Traits: 魔人型.
//! Digivolve: [{"colors": ["yellow", "black"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[Witchelny] in text: Cost 3
//! ＜Barrier＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Until your opponent's turn ends, 1 of your Digimon gains ＜Reboot＞ and ＜Blocker＞, and their ＜De-Digivolve＞ effects don't affect it.[All Turns] [Once Per Turn] When your security stack is removed from, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if you have 3 or fewer security cards, 1 of their Digimon can't digivolve until their turn ends.
//! inherited_effect (en): [All Turns] [Once Per Turn] When your security stack is removed from, this Digimon may unsuspend.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ウィッチェルニー」の記述があるLv.4:コスト3
//! ≪防壁≫【登場時】【進化時】【アタック時】[ターン1回]相手のターン終了まで、自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得て、相手の≪退化≫の効果を受けない。【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、相手のデジモン1体を≪退化1≫。その後、自分のセキュリティが3枚以下なら、相手のターン終了まで、相手のデジモン1体は進化できない。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、このデジモンをアクティブにできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「威徹爾尼」Lv.4:消耗值3《壁壘》【登場時】【進化時】【攻擊時】［每回合1次］在對方回合結束前，我方1隻數碼寶貝獲得《再起動》和《格擋》、不受對方的《退化》效果影響。【雙方回合】［每回合1次］我方安全區卡片減少時，將對方1隻數碼寶貝《退化1》。之後，若我方安全區卡片在3張以下，在對方回合結束前，對方1隻數碼寶貝無法進化。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］我方安全區卡片減少時，此數碼寶貝可置為活動狀態。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“威彻尔尼”的Lv.4：费用3
//! 《屏障》
//! 【登场时】【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，我方的1只数码宝贝获得《重启》和《阻挡者》效果，且不受到对方的《退化》效果影响。
//! 【双方的回合】[每回合1次]当我方的安防卡牌减少时，将对方的1只数码宝贝《退化1》。此后，若我方持有的安防卡牌不多于3张，则直到对方的回合结束为止，对方的1只数码宝贝无法进化。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以将此数码宝贝转换为活跃状态。
//! security_effect (zh-Hans): none
//! Q&A: Q7313, Q7314.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_034::*;
fn grant(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::Reboot,
            duration: until_their_turn_end(ctx),
        },
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        },
        Op::GrantImmunity {
            targets: vec![iid],
            immunity: Immunity::DeDigivolveByOpponentEffects,
            duration: until_their_turn_end(ctx),
        },
    ]))
}
fn restrict(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Digivolve,
                duration: until_their_turn_end(ctx),
            }])
        }))
}
fn dedigi_then_restrict(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI)?
        .into_iter()
        .map(|iid| Op::DeDigivolve { iid, max: 1 })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        restrict(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| restrict(ctx)))
    }
}
static GRANT_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| grant(ctx),
};
fn unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    ctx.activate_selection(&UNSUSPEND, |_| {
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-034",
    name: "ワイズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::WIZARD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
            level: Some(4),
            in_text: Some(TextToken::Witchelny),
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
            text: PromptText::new("＜Barrier＞", "≪防壁≫", "《壁壘》", "《屏障》"),
        },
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
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Until your opponent's turn ends, 1 of your Digimon gains ＜Reboot＞ and ＜Blocker＞, and their ＜De-Digivolve＞ effects don't affect it.",
                "【登場時】【進化時】【アタック時】[ターン1回]相手のターン終了まで、自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得て、相手の≪退化≫の効果を受けない。",
                "【登場時】【進化時】【攻擊時】［每回合1次］在對方回合結束前，我方1隻數碼寶貝獲得《再起動》和《格擋》、不受對方的《退化》效果影響。",
                "【登场时】【进化时】【攻击时】[每回合1次]直到对方的回合结束为止，我方的1只数码宝贝获得《重启》和《阻挡者》效果，且不受到对方的《退化》效果影响。",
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
                "[All Turns] [Once Per Turn] When your security stack is removed from, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if you have 3 or fewer security cards, 1 of their Digimon can't digivolve until their turn ends.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、相手のデジモン1体を≪退化1≫。その後、自分のセキュリティが3枚以下なら、相手のターン終了まで、相手のデジモン1体は進化できない。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，將對方1隻數碼寶貝《退化1》。之後，若我方安全區卡片在3張以下，在對方回合結束前，對方1隻數碼寶貝無法進化。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，将对方的1只数码宝贝《退化1》。此后，若我方持有的安防卡牌不多于3张，则直到对方的回合结束为止，对方的1只数码宝贝无法进化。",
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
                "[All Turns] [Once Per Turn] When your security stack is removed from, this Digimon may unsuspend.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        GRANT_BOX.at(When::OnPlay),
        GRANT_BOX.at(When::WhenDigivolving),
        GRANT_BOX.at(When::WhenAttacking),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::SecurityRemoved{players,..}if players.contains(&ctx.controller)),
                )),
                run: |ctx| dedigi_then_restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::SecurityRemoved{players,..}if players.contains(&ctx.controller)),
                )),
                run: unsuspend,
            },
        ),
    ],
    properties: &[Property::Barrier],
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
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChooseCardsSumCapped {
                values,
                cap,
                max_count,
                ..
            } = decision.kind.selection_kind()
            {
                let mut ids = vec![];
                let mut total = 0;
                if accept {
                    for (i, v) in values.iter().enumerate() {
                        if ids.len() >= max_count.unwrap_or(values.len()) {
                            break;
                        }
                        if total + v <= *cap {
                            ids.push(i);
                            total += v;
                        }
                    }
                }
                Answer::Indices(ids)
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

    static HOST: CardDef = CardDef {
        dp: CardNumber::new(9000),
        ..body("T540-SEC-HOST", "Host", 6)
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-SEC-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OTHER_DRIVER: CardDef = CardDef {
        number: "T540-SEC-OTHER-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_own_security_removal_on_either_turn_only_unsuspends_the_inherited_host_once() {
        let registry = Registry::new(vec![&CARD, &HOST, &DRIVER, &OTHER_DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for remove_own in [false, true] {
                    for inherited in [false, true] {
                        for accept in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let mut game = setup(actor);
                            game.players[seat].battle = vec![
                                Instance::new(
                                    1,
                                    if inherited {
                                        vec![CARD.number.into(), HOST.number.into()]
                                    } else {
                                        vec![HOST.number.into()]
                                    },
                                )
                                .with_suspended(true),
                            ];
                            let driver = if own_turn == remove_own {
                                &DRIVER
                            } else {
                                &OTHER_DRIVER
                            };
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![driver.number.into()]));
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            let ready = inherited && remove_own && accept;
                            assert_eq!(
                                engine.committed().players[seat].battle[0].suspended,
                                !ready
                            );
                            if ready && own_turn {
                                let step = input(
                                    &mut engine,
                                    &registry,
                                    Ok(Action::Attack {
                                        attacker: 1,
                                        target: crate::AttackTargetData::Player,
                                    }),
                                );
                                finish(&mut engine, &registry, step, false);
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

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::WITCHELNY],
        ..body("T540-034-SOURCE", "Source", 4)
    };
    static BASE: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-034-BASE", "Base", 4)
    };
    static EVOLVE: CardDef = CardDef {
        colors: &[Color::Red],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 1,
            ..DigivolveReq::EMPTY
        }],
        ..body("T540-034-EVOLVE", "Evolve", 5)
    };
    static ATTACKER: CardDef = CardDef {
        dp: CardNumber::new(20000),
        ..body("T540-034-ATTACKER", "Attacker", 6)
    };
    static DEDIGI_DRIVER: CardDef = CardDef {
        number: "T540-034-DEDIGI-DRIVER",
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
                        .all_digimons(Filter::opponent_digimon())
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_special_evolution_grants_reboot_opponent_dedigivolve_immunity_and_a_real_block() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &ATTACKER, &DEDIGI_DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle =
                vec![Instance::new(1, vec![SOURCE.number.into()]).with_suspended(true)];
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[seat].security.clear();
            game.players[1 - seat].battle = vec![
                Instance::new(20, vec![ATTACKER.number.into()]),
                Instance::new(9, vec![DEDIGI_DRIVER.number.into()]),
            ];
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
            finish(&mut engine, &registry, step, true);
            assert!(engine.committed().players[seat].battle[0].suspended);
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            assert!(!engine.committed().players[seat].battle[0].suspended);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            assert_eq!(
                engine.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            let mut step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            for _ in 0..32 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().unwrap();
                let a = if d.prompt.intent == PickIntent::Block {
                    Answer::Iids(vec![1])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut engine, &registry, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(engine.committed().result.is_none());
            assert!(
                !engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
        }
    }
    #[test]
    fn actual_security_removal_dedigivolves_then_stops_evolution_only_at_three_or_fewer_security() {
        let registry = Registry::new(vec![&CARD, &BASE, &EVOLVE, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for security in [4, 5] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(9, vec![DRIVER.number.into()]),
                ];
                game.players[seat].security = vec![SecCard::down(SEC.number.into()); security];
                game.players[1 - seat].battle = vec![Instance::new(
                    20,
                    vec![BASE.number.into(), EVOLVE.number.into()],
                )];
                game.players[1 - seat].hand = vec![EVOLVE.number.into()];
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                finish(&mut engine, &registry, step, true);
                assert_eq!(
                    engine.committed().players[1 - seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(BASE.number)
                );
                let step = input(&mut engine, &registry, Ok(Action::Pass));
                finish(&mut engine, &registry, step, false);
                let action = Action::Digivolve {
                    player: 1 - seat,
                    hand_idx: 0,
                    target: 20,
                };
                let legal = crate::legal_actions(engine.committed(), &registry).unwrap();
                assert_eq!(legal.contains(&action), security == 5);
                if security == 5 {
                    let step = input(&mut engine, &registry, Ok(action));
                    finish(&mut engine, &registry, step, true);
                }
            }
        }
    }
    #[test]
    fn printed_keywords_change_actual_battles() {
        crate::state_selection_test_support::printed_keyword_battles(&CARD, &[Property::Barrier]);
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::OnPlay,
        );
    }
}
