//! LM-010 Chamblemon（シャンブルモン） — Digimon, green, Lv.4, DP 3000, play 5.
//! Champion / Virus / 植物型.
//! Digivolve: green Lv.3: Cost 2.
//! Effect: 【登場時】テイマー1体をレストさせる。相手のターン終了まで、相手のテイマー全てはアクティブにならない。【お互いのターン】レスト状態のテイマー1体ごとに、このデジモンをDP+1000。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_010::*;

fn lock_tamers(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedFieldRestriction {
        controller: ctx.controller,
        restriction: Restriction::Unsuspend,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
        recipient: FieldRecipient::Tamer,
    }]))
}
fn on_play(ctx: &Ctx) -> RunResult {
    let targets = (0..2)
        .flat_map(|player| ctx.game.battle(player))
        .filter(|i| {
            ctx.game
                .live_top(ctx.registry, &i.iid())
                .is_some_and(|d| d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    match ctx
        .pick_from_iids_prompt(targets, 1, 1, &SUSPEND)?
        .first()
        .cloned()
    {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| lock_tamers(ctx),
        )),
        None => lock_tamers(ctx),
    }
}

pub static CARD: CardDef = CardDef {
    number: "LM-010",
    name: "シャンブルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Champion,
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::VEGETATION],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],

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
                "[On Play] Suspend 1 Tamer. None of your opponent's Tamers can unsuspend until the end of their turn.",
                "【登場時】テイマー1体をレストさせる。相手のターン終了まで、相手のテイマー全てはアクティブにならない。",
                "【登場時】使1隻馴獸師休息。在對方回合結束前，對方全體馴獸師無法為活動狀態。",
                "【登场时】将1张驯兽师转换为休息状态。直到对方的回合结束为止，对方的所有驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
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
                "[All Turns] For each suspended Tamer, this Digimon gets +1000 DP.",
                "【お互いのターン】レスト状態のテイマー1体ごとに、このデジモンをDP+1000。",
                "【雙方回合】每有1隻休息狀態的馴獸師，此數碼寶貝的DP值+1000。",
                "【双方的回合】场上每存在1张处于休息状态的驯兽师，此数码宝贝的DP+1000。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |ctx| {
                Some(ctx.count_battle(Side::Either, |i| {
                    i.suspended()
                        && ctx
                            .game
                            .live_top(ctx.registry, &i.iid())
                            .is_some_and(|d| d.is_tamer())
                }))
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DIGIMON: CardDef = CardDef {
        number: "T-LM10-DIGIMON",
        name: "Digimon fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    const TAMER: CardDef = CardDef {
        number: "T-LM10-TAMER",
        name: "Tamer fixture",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(
                        ctx.self_iid
                            .clone()
                            .into_iter()
                            .map(|iid| Op::Suspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static IMMUNE_TAMER: CardDef = CardDef {
        number: "T-LM10-IMMUNE",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |ctx| ctx.game.turn() == 0,
                grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
            },
        }],
        ..TAMER
    };
    static DUAL_ROLE_TAMER: CardDef = CardDef {
        number: "T-LM10-DUAL-ROLE",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::treated_as_digimon(5000)],
            },
        }],
        ..TAMER
    };
    const REFRESH: CardDef = CardDef {
        number: "T-LM10-REFRESH",
        name: "Refresh field fixture",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        color_waiver: Some(|_| true),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(
                    (0..2)
                        .flat_map(|p| ctx.game.battle(p))
                        .map(|card| Op::Unsuspend { iid: card.iid() })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    static REST: CardDef = CardDef {
        number: "T-LM10-REST",
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(
                    (0..2)
                        .flat_map(|p| ctx.game.battle(p))
                        .map(|card| Op::Suspend { iid: card.iid() })
                        .collect(),
                ))
            },
        })],
        ..REFRESH
    };
    static REMOVE: CardDef = CardDef {
        number: "T-LM10-REMOVE",
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(
                    ctx.all_digimons(Filter::any_digimon().min_level(4).max_level(4))
                        .into_iter()
                        .map(|iid| Op::Delete { iid })
                        .collect(),
                ))
            },
        })],
        ..REFRESH
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &DIGIMON,
            &TAMER,
            &IMMUNE_TAMER,
            &DUAL_ROLE_TAMER,
            &REFRESH,
            &REST,
            &REMOVE,
        ])
    }
    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.ensure_next_iid(100);
        game.players[0].hand = vec![
            CARD.number.into(),
            REFRESH.number.into(),
            REST.number.into(),
        ];
        game.players[1].hand = vec![
            REMOVE.number.into(),
            TAMER.number.into(),
            REFRESH.number.into(),
        ];
        for player in &mut game.players {
            player.deck = vec![DIGIMON.number.into(); 10];
            player.security = vec![DIGIMON.number.into(); 4];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        reg: &'r Registry,
        mut step: StepResult,
        target: Option<crate::Iid>,
    ) {
        for _ in 0..20 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let iid = target.unwrap_or(options[0]);
                    assert!(options.contains(&iid));
                    Answer::Iids(vec![iid])
                }
                other => panic!("unexpected decision: {other:?}"),
            };
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            *engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), reg);
            step = engine.resume(answer);
        }
        panic!("decision did not finish");
    }
    fn use_card<'r>(
        engine: &mut Engine<'r>,
        reg: &'r Registry,
        player: usize,
        number: &str,
        target: Option<crate::Iid>,
    ) {
        let idx = engine.committed().players[player]
            .hand
            .iter()
            .position(|card| card == number)
            .unwrap();
        let action = if reg.get(number).unwrap().card_type == CardType::Option {
            Action::UseOption {
                player,
                hand_idx: idx,
            }
        } else {
            Action::PlayFromHand { player, idx }
        };
        assert!(
            legal_actions(engine.committed(), reg)
                .unwrap()
                .contains(&action)
        );
        let step = engine.act(action);
        finish(engine, reg, step, target);
    }
    fn pass<'r>(engine: &mut Engine<'r>, reg: &'r Registry) {
        let step = engine.act(Action::Pass);
        finish(engine, reg, step, None);
    }

    #[test]
    fn own_tamer_can_be_suspended_and_dp_tracks_both_sides() {
        let reg = registry();
        let mut game = game();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![TAMER.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(2, vec![TAMER.number.into()]).with_suspended(true));
        game.players[1]
            .battle
            .push(Instance::new(3, vec![DIGIMON.number.into()]).with_suspended(true));
        let mut engine = Engine::new(game, &reg);
        use_card(&mut engine, &reg, 0, CARD.number, Some(1));
        assert_eq!(crate::effective_dp(engine.committed(), &reg, 100), 5000);
        use_card(&mut engine, &reg, 0, REFRESH.number, None);
        let game = engine.committed();
        assert!(!game.players[0].battle[0].suspended);
        assert!(game.players[1].battle[0].suspended);
        assert!(!game.players[1].battle[1].suspended);
        assert_eq!(crate::effective_dp(game, &reg, 100), 4000);
        let view = player_view(game, 0, &reg).unwrap();
        assert!(
            view.field_effects
                .iter()
                .any(|row| row.subject == "tamer" && row.affected == vec![1])
        );
    }

    #[test]
    fn an_already_suspended_tamer_can_be_chosen_without_suspending_another() {
        let reg = registry();
        let mut game = game();
        game.players[0].battle = vec![
            Instance::new(1, vec![TAMER.number.into()]),
            Instance::new(2, vec![TAMER.number.into()]).with_suspended(true),
        ];
        game.players[1].battle =
            vec![Instance::new(3, vec![TAMER.number.into()]).with_suspended(true)];
        let mut engine = Engine::new(game, &reg);
        use_card(&mut engine, &reg, 0, CARD.number, Some(2));
        assert!(!engine.committed().players[0].battle[0].suspended);
        assert!(engine.committed().players[0].battle[1].suspended);
        assert_eq!(crate::effective_dp(engine.committed(), &reg, 100), 5000);
        use_card(&mut engine, &reg, 0, REFRESH.number, None);
        assert!(!engine.committed().players[0].battle[0].suspended);
        assert!(!engine.committed().players[0].battle[1].suspended);
        assert!(engine.committed().players[1].battle[0].suspended);
        assert_eq!(crate::effective_dp(engine.committed(), &reg, 100), 4000);
    }

    #[test]
    fn no_initial_tamers_and_departed_source_still_cover_later_tamers_until_expiry() {
        let reg = registry();
        let mut engine = Engine::new(game(), &reg);
        use_card(&mut engine, &reg, 0, CARD.number, None);
        pass(&mut engine, &reg);
        use_card(&mut engine, &reg, 1, REMOVE.number, None);
        assert!(engine.committed().players[0].battle.is_empty());
        use_card(&mut engine, &reg, 1, TAMER.number, None);
        use_card(&mut engine, &reg, 1, REFRESH.number, None);
        assert!(engine.committed().players[1].battle[0].suspended);
        pass(&mut engine, &reg);
        use_card(&mut engine, &reg, 0, REFRESH.number, None);
        assert!(!engine.committed().players[1].battle[0].suspended);
    }

    #[test]
    fn restriction_sleeps_under_immunity_and_recovers_without_reapplication() {
        let reg = registry();
        let mut game = game();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![TAMER.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(2, vec![IMMUNE_TAMER.number.into()]).with_suspended(true));
        let mut engine = Engine::new(game, &reg);
        use_card(&mut engine, &reg, 0, CARD.number, Some(1));
        use_card(&mut engine, &reg, 0, REFRESH.number, None);
        assert!(!engine.committed().players[1].battle[0].suspended);
        use_card(&mut engine, &reg, 0, REST.number, None);
        pass(&mut engine, &reg);
        assert!(engine.committed().players[1].battle[0].suspended);
        use_card(&mut engine, &reg, 1, REFRESH.number, None);
        assert!(engine.committed().players[1].battle[0].suspended);
    }

    #[test]
    fn legacy_periods_keep_all_field_recipients_and_unknown_roles_are_rejected() {
        let reg = registry();
        let mut engine = Engine::new(game(), &reg);
        use_card(&mut engine, &reg, 0, CARD.number, None);
        let mut saved = serde_json::to_value(engine.committed()).unwrap();
        saved["timed_field_restrictions"][0]
            .as_object_mut()
            .unwrap()
            .remove("recipient");
        let mut game: Game = serde_json::from_value(saved.clone()).unwrap();
        let roundtrip = serde_json::to_value(&game).unwrap();
        assert!(
            roundtrip["timed_field_restrictions"][0]
                .get("recipient")
                .is_none()
        );
        let view = player_view(&game, 0, &reg).unwrap();
        assert!(view.field_effects.iter().any(|row| row.subject == "field"));
        game.players[0].hand = vec![REFRESH.number.into()];
        game.players[1].battle = vec![
            Instance::new(1, vec![DIGIMON.number.into()]).with_suspended(true),
            Instance::new(2, vec![TAMER.number.into()]).with_suspended(true),
        ];
        let mut restored = Engine::new(game, &reg);
        use_card(&mut restored, &reg, 0, REFRESH.number, None);
        assert!(
            restored.committed().players[1]
                .battle
                .iter()
                .all(|card| card.suspended)
        );
        saved["timed_field_restrictions"][0]["recipient"] = "UnknownRole".into();
        assert!(serde_json::from_value::<Game>(saved).is_err());
    }

    #[test]
    fn a_tamer_also_treated_as_digimon_is_locked_but_a_new_non_tamer_top_is_not() {
        let reg = registry();
        let mut game = game();
        game.players[1]
            .battle
            .push(Instance::new(1, vec![DUAL_ROLE_TAMER.number.into()]).with_suspended(true));
        let mut engine = Engine::new(game, &reg);
        use_card(&mut engine, &reg, 0, CARD.number, None);
        use_card(&mut engine, &reg, 0, REFRESH.number, None);
        assert!(engine.committed().players[1].battle[0].suspended);
        assert_eq!(crate::effective_dp(engine.committed(), &reg, 1), 5000);

        // Trusted fixture transformation isolates current top identity, not a claimed evolution route.
        let mut changed = engine.committed().clone();
        changed.players[1].battle[0] = Instance::new(
            1,
            vec![DUAL_ROLE_TAMER.number.into(), DIGIMON.number.into()],
        )
        .with_suspended(true);
        changed.players[0].hand = vec![REFRESH.number.into()];
        let mut engine = Engine::new(changed, &reg);
        use_card(&mut engine, &reg, 0, REFRESH.number, None);
        assert!(!engine.committed().players[1].battle[0].suspended);
    }

    #[test]
    fn all_field_operation_preserves_its_serialized_shape() {
        let old = serde_json::json!({"AddTimedFieldRestriction": {
            "controller": 0, "restriction": "Unsuspend", "side": "Opponent",
            "duration": "ThisTurn"
        }});
        let op = crate::Op::AddTimedFieldRestriction {
            controller: 0,
            restriction: Restriction::Unsuspend,
            side: AuraSide::Opponent,
            recipient: FieldRecipient::All,
            duration: crate::DurationData::ThisTurn,
        };
        assert_eq!(serde_json::to_value(&op).unwrap(), old);
    }
}
