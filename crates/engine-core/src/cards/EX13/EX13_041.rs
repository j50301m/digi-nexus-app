//! EX13-041 Groundramon / グラウンドラモン — digimon; green / red; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Virus; Traits: 地竜型.
//! Digivolve: [{"colors": ["green", "red"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Coredramon]: Cost 3
//! ＜Fortitude＞[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend in their next unsuspend phase.[All Turns] This Digimon is also treated as Lv.6 [Breakdramon] for [Examon]'s DNA digivolution.
//! inherited_effect (en): [All Turns] [Once Per Turn] When any of your Digimon with [Dracomon] or [Examon] in their texts delete your opponent's Digimon in battle, trash their top security card.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「コアドラモン」:コスト3
//! ≪不屈≫【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、次の相手のアクティブフェイズでは、相手のデジモン/テイマー1体はアクティブにならない。【お互いのターン】このデジモンは「エグザモン」のジョグレス進化で、「ブレイクドラモン」・Lv.6としても扱う。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「核龍獸」:消耗值3≪不屈≫【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在下一個對方活動階段，對方1隻數碼寶貝/馴獸師無法為活動狀態。【雙方回合】此數碼寶貝在「艾克薩獸」的合體進化中，也可視為「破壞龍獸」・Lv.6。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“核龙兽”：费用3
//! 《不屈》
//! 【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，在下个对方的激活阶段中，对方的1只数码宝贝/驯兽师无法转换为活跃状态。
//! 【双方的回合】在“艾可萨兽”的合步进化中，此数码宝贝也视为“破坏龙兽”·Lv.6。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7335, Q7336, Q7337, Q7338, Q7339.
use crate::card_query::catalog::ex13_041 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_041::*;
fn lock(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(Filter::opponent_digimon().digimon_or_tamer(), false, &LOCK)?
            .into_iter()
            .map(|iid| Op::SkipNextUnsuspend { iid })
            .collect(),
    ))
}
fn suspend_then_lock(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon().digimon_or_tamer(),
            false,
            &SUSPEND,
        )?
        .into_iter()
        .map(|iid| Op::Suspend { iid })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        lock(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock(ctx)))
    }
}
static SUSPEND_LOCK: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| suspend_then_lock(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-041",
    name: "グラウンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::EARTH_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
            text: PromptText::new("＜Fortitude＞", "≪不屈≫", "≪不屈≫", "《不屈》"),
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend in their next unsuspend phase.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、次の相手のアクティブフェイズでは、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在下一個對方活動階段，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，在下个对方的激活阶段中，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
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
                "[All Turns] This Digimon is also treated as Lv.6 [Breakdramon] for [Examon]'s DNA digivolution.",
                "【お互いのターン】このデジモンは「エグザモン」のジョグレス進化で、「ブレイクドラモン」・Lv.6としても扱う。",
                "【雙方回合】此數碼寶貝在「艾克薩獸」的合體進化中，也可視為「破壞龍獸」・Lv.6。",
                "【双方的回合】在“艾可萨兽”的合步进化中，此数码宝贝也视为“破坏龙兽”·Lv.6。",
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
                "[All Turns] [Once Per Turn] When any of your Digimon with [Dracomon] or [Examon] in their texts delete your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターン1回]「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        SUSPEND_LOCK.at(When::OnPlay),
        SUSPEND_LOCK.at(When::WhenDigivolving),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    common::opponent_digimon_deleted_in_battle_by(ctx, |facts| {
                        query::DRAGON.matches_event(facts)
                    })
                })),
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
    ],
    properties: &[Property::Fortitude],
    dna_treat_as: &[DnaTreatAs {
        target_name: "エグザモン",
        turn: TurnScope::Always,
        target_origin: None,
        as_name: Some("ブレイクドラモン"),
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
        ..body("T592-041-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T592-041-SEC",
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
        ..body("T592-041-SOURCE", "コアドラモン", 4)
    };
    static HOST: CardDef = CardDef {
        dp: CardNumber::new(9000),
        ..body("T592-041-HOST", "Host", 6)
    };
    static DRAGON: CardDef = CardDef {
        dp: CardNumber::new(5000),
        ..body("T592-041-DRAGON", "エグザモン", 6)
    };
    static WRONG: CardDef = CardDef {
        dp: CardNumber::new(5000),
        ..body("T592-041-WRONG", "Other", 6)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(5000),
        ..body("T592-041-ENEMY", "Enemy", 5)
    };
    static LARGE: CardDef = CardDef {
        dp: CardNumber::new(12000),
        ..body("T592-041-LARGE", "Large", 6)
    };
    static TAMER: CardDef = CardDef {
        number: "T592-041-TAMER",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static WHITE: CardDef = CardDef {
        colors: &[Color::White],
        ..body("T592-041-WHITE", "White", 3)
    };
    #[test]
    fn neither_mandatory_target_can_be_a_formally_placed_battle_option() {
        let option = &crate::cards::card_bt13_110::CARD;
        let registry = Registry::new(vec![&CARD, &ENEMY, &TAMER, &WHITE, &FILL, &SEC, option]);
        for seat in 0..2 {
            let opponent = 1 - seat;
            let mut game = setup(opponent);
            game.players[opponent].battle = vec![
                Instance::new(20, vec![TAMER.number.into()]),
                Instance::new(21, vec![ENEMY.number.into()]),
                Instance::new(22, vec![WHITE.number.into()]),
            ];
            game.players[opponent].hand = vec![option.number.into()];
            game.players[seat].hand = vec![CARD.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::UseOption {
                    player: opponent,
                    hand_idx: 0,
                }),
            );
            finish(&mut engine, &registry, step, false);
            let option_iid = engine.committed().players[opponent]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some(option.number))
                .expect("the formal Option main effect placed it in battle")
                .iid;
            let step = input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, step, false);
            assert_eq!(engine.committed().turn, seat);
            let mut step = input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            let mut targets = 0;
            for _ in 0..24 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let decision = engine.decision().unwrap();
                let selection = if decision.prompt.label.as_ref() == Some(SUSPEND.text())
                    || decision.prompt.label.as_ref() == Some(LOCK.text())
                {
                    let DecisionKind::ChooseDigimon { options, .. } =
                        decision.kind.selection_kind()
                    else {
                        panic!("expected a field target selection");
                    };
                    assert!(
                        !options.contains(&option_iid),
                        "a battle Option is neither Digimon nor Tamer"
                    );
                    assert!(options.contains(&20) && options.contains(&21));
                    targets += 1;
                    Answer::Iids(vec![if targets == 1 { 20 } else { 21 }])
                } else {
                    crate::card_test_choices::first_complete_selection(&decision.kind)
                };
                step = answer(&mut engine, &registry, selection);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(targets, 2);
            assert!(
                !engine.committed().players[opponent]
                    .battle
                    .iter()
                    .find(|i| i.iid == option_iid)
                    .unwrap()
                    .suspended
            );
        }
    }
    #[test]
    fn play_or_special_evolution_can_suspend_a_tamer_and_lock_a_different_digimon_for_one_phase() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &ENEMY, &TAMER, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                let mut game = setup(seat);
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[1 - seat].battle = vec![
                    Instance::new(20, vec![TAMER.number.into()]),
                    Instance::new(21, vec![ENEMY.number.into()]).with_suspended(true),
                ];
                let action = if evolve {
                    game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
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
                let mut engine = Engine::new(game, &registry);
                let mut step = input(&mut engine, &registry, Ok(action));
                for _ in 0..24 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = engine.decision().unwrap();
                    let a = if d.prompt.label.as_ref() == Some(SUSPEND.text()) {
                        Answer::Iids(vec![20])
                    } else if d.prompt.label.as_ref() == Some(LOCK.text()) {
                        Answer::Iids(vec![21])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut engine, &registry, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(engine.committed().players[1 - seat].battle[0].suspended);
                let step = input(&mut engine, &registry, Ok(Action::Pass));
                finish(&mut engine, &registry, step, false);
                assert!(!engine.committed().players[1 - seat].battle[0].suspended);
                assert!(engine.committed().players[1 - seat].battle[1].suspended);
                let step = input(&mut engine, &registry, Ok(Action::Pass));
                finish(&mut engine, &registry, step, false);
                let step = input(&mut engine, &registry, Ok(Action::Pass));
                finish(&mut engine, &registry, step, false);
                assert!(!engine.committed().players[1 - seat].battle[1].suspended);
            }
        }
    }
    #[test]
    fn q7339_another_qualifying_ally_can_trade_while_the_inherited_host_survives() {
        let registry = Registry::new(vec![
            &CARD, &HOST, &DRAGON, &WRONG, &ENEMY, &LARGE, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for qualifying in [false, true] {
                    for host_battles in [false, true] {
                        let mut game = setup(if own_turn { seat } else { 1 - seat });
                        let ally = if qualifying {
                            DRAGON.number
                        } else {
                            WRONG.number
                        };
                        game.players[seat].battle = vec![
                            Instance::new(
                                1,
                                vec![
                                    CARD.number.into(),
                                    if host_battles { ally } else { HOST.number }.into(),
                                ],
                            )
                            .with_suspended(!own_turn && host_battles),
                        ];
                        if !host_battles {
                            game.players[seat].battle.push(
                                Instance::new(2, vec![ally.into()]).with_suspended(!own_turn),
                            );
                        }
                        game.players[1 - seat].battle = vec![
                            Instance::new(20, vec![ENEMY.number.into()]).with_suspended(own_turn),
                        ];
                        let target = if host_battles { 1 } else { 2 };
                        let mut engine = Engine::new(game, &registry);
                        let step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::Attack {
                                attacker: if own_turn { target } else { 20 },
                                target: crate::AttackTargetData::Digimon(if own_turn {
                                    20
                                } else {
                                    target
                                }),
                            }),
                        );
                        finish(&mut engine, &registry, step, true);
                        assert_eq!(
                            engine.committed().players[1 - seat].security.len(),
                            if qualifying && !host_battles { 4 } else { 5 }
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn fortitude_really_plays_the_deleted_top_card_only_when_it_had_sources() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &LARGE, &FILL, &SEC]);
        for under in [false, true] {
            for accept in [false, true] {
                let mut game = setup(1);
                game.players[0].battle = vec![
                    Instance::new(
                        1,
                        if under {
                            vec![SOURCE.number.into(), CARD.number.into()]
                        } else {
                            vec![CARD.number.into()]
                        },
                    )
                    .with_suspended(true),
                ];
                game.players[1].battle = vec![Instance::new(20, vec![LARGE.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Digimon(1),
                    }),
                );
                finish(&mut engine, &registry, step, accept);
                assert_eq!(
                    engine.committed().players[0].battle.len(),
                    usize::from(under)
                );
                if under {
                    assert_ne!(engine.committed().players[0].battle[0].iid, 1);
                    assert_eq!(engine.committed().players[0].battle[0].stack().len(), 1);
                }
            }
        }
    }
    #[test]
    fn real_field_dna_uses_the_scoped_breakdramon_identity() {
        let wing = &crate::cards::card_ex13_021::CARD;
        let into = &crate::cards::card_ex3_074::CARD;
        let registry = Registry::new(vec![&CARD, wing, into, &FILL, &SEC]);
        let mut game = setup(0);
        game.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![wing.number.into()]),
        ];
        game.players[0].hand = vec![into.number.into()];
        let action = crate::legal_actions(&game, &registry)
            .unwrap()
            .into_iter()
            .find(|a| matches!(a, Action::DnaDigivolve { .. }))
            .expect("both formal scoped materials");
        let mut engine = Engine::new(game, &registry);
        let step = input(&mut engine, &registry, Ok(action));
        finish(&mut engine, &registry, step, false);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(into.number)
        );
    }
    static PROTECTED: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::DeletionInBattle)],
            },
        }],
        dp: CardNumber::new(3000),
        ..body("T592-041-PROTECTED", "Protected enemy", 5)
    };
    static DIRECT_BATTLE: CardDef = CardDef {
        number: "T592-041-DIRECT-BATTLE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let own = ctx.all_digimons(Filter::your_digimon());
                    let other = ctx.all_digimons(Filter::opponent_digimon());
                    Ok(match (own.get(1).cloned(), other.first().cloned()) {
                        (Some(attacker), Some(target)) => {
                            Outcome::Sequence(vec![Op::BattleByEffect {
                                attacker,
                                target,
                                comparison: BattleComparison::Rules,
                            }])
                        }
                        _ => Outcome::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn a_prevented_battle_deletion_does_not_trigger_and_direct_battles_share_the_frozen_source() {
        let registry = Registry::new(vec![
            &CARD,
            &HOST,
            &DRAGON,
            &ENEMY,
            &PROTECTED,
            &DIRECT_BATTLE,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for protected in [false, true] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                    Instance::new(2, vec![DRAGON.number.into()]),
                    Instance::new(9, vec![DIRECT_BATTLE.number.into()]),
                ];
                game.players[1 - seat].battle = vec![Instance::new(
                    20,
                    vec![
                        if protected {
                            PROTECTED.number
                        } else {
                            ENEMY.number
                        }
                        .into(),
                    ],
                )];
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                finish(&mut engine, &registry, step, true);
                assert_eq!(
                    engine.committed().players[1 - seat].security.len(),
                    if protected { 5 } else { 4 }
                );
                assert_eq!(
                    engine.committed().players[1 - seat].battle.len(),
                    usize::from(protected)
                );
            }
        }
    }
}
