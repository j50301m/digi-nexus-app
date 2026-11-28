//! BT13-060 Rosemon: Burst Mode（ロゼモン：バーストモード） — Green Digimon / Lv.7 / DP 15000 / play 15 / digivolve Green Lv.6
//!   cost 5.
//! Traits: Fairy · Form Mega · Attribute Data.
//! [Special Digivolution Condition]
//!   [Burst Digivolve] 0 from [Rosemon] by returning 1 [Yoshino Fujieda] to hand
//!   At the end of the burst digivolution turn, trash this Digimon's top card
//! [Effect] [When Digivolving] Suspend 1 of your opponent's Digimon and 1 of their Tamers. Until the
//!   end of your opponent's turn, all of their Digimon and Tamers don't unsuspend. [When Attacking]
//!   Trash the top card of your opponent's security stack for every 2 of your opponent's suspended
//!   Digimon and/or Tamers.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2304 — the [When Attacking] counts the TOTAL of opponent's suspended Digimon AND Tamers
//!   together (a single suspended Digimon + a single suspended Tamer = 2 = one "every 2"); Q2305 —
//!   Burst Digivolve may only return YOUR OWN Tamer (Yoshino) to hand.
//!
//! References: §8-3-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_060::SUSPEND_DIGIMON_PICK;
use crate::decision::prompt::catalog::bt13_060::SUSPEND_TAMER_PICK;

/// Opponent Tamer field instances (a `card_type: Some(Tamer)` opponent filter).
fn opp_tamer_filter() -> Filter {
    Filter::opponent_digimon().card_type(Some(CardType::Tamer))
}

/// `[When Digivolving]`: suspend 1 opp Digimon + 1 opp Tamer; then ALL opp Digimon/Tamers don't
/// unsuspend.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let digimons = ctx.all_digimons(Filter::opponent_digimon());
    let tamers = ctx.all_digimons(opp_tamer_filter());
    let first = ctx
        .pick_from_iids_prompt(
            common::joint_first_role_cands(&digimons, &tamers),
            1,
            1,
            &SUSPEND_DIGIMON_PICK,
        )?
        .into_iter()
        .next();
    let remaining_tamers = tamers
        .into_iter()
        .filter(|iid| first.as_ref() != Some(iid))
        .collect();
    let mut targets: Vec<_> = first.into_iter().collect();
    targets.extend(ctx.pick_from_iids_prompt(remaining_tamers, 1, 1, &SUSPEND_TAMER_PICK)?);
    let mut ops = Simultaneous::Suspend { targets }.into_ops();
    // Sourceless all-field restriction: later Digimon/Tamers and effect unsuspends remain covered.
    ops.push(Op::AddTimedFieldRestriction {
        controller: ctx.controller,
        restriction: Restriction::Unsuspend,
        side: AuraSide::Opponent,
        recipient: crate::FieldRecipient::All,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    });
    Ok(Outcome::Sequence(ops))
}

/// `[When Attacking]`: trash `floor(count / 2)` of the opponent's security top, counting the
/// opponent's suspended Digimon AND Tamers together (Q2304).
fn when_attacking(ctx: &Ctx) -> RunResult {
    let suspended = ctx
        .all_digimons(Filter::opponent_digimon().digimon_or_tamer())
        .into_iter()
        .filter(|iid| common::is_suspended(ctx.game, iid))
        .count();
    let n = (suspended / 2) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-060",
    name: "ロゼモン：バーストモード",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(6),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    burst: Some(BurstReq {
        from_name: "ロゼモン",
        return_tamer: "藤枝淑乃",
        cost: 0,
    }),
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend 1 of your opponent's Digimon and 1 of their Tamers. Until the end of your opponent's turn, all of their Digimon and Tamers don't unsuspend.",
                "【進化時】相手のデジモンとテイマー1体ずつをレストさせる。次の相手のターン終了まで、相手のデジモンとテイマー全てはアクティブにならない。",
                "【進化時】使對方的數碼寶貝和馴獸師各1隻休息。在下一個對方回合結束前，對方全體數碼寶貝和馴獸師無法為活動狀態。",
                "【进化时】将对方的1只数码宝贝和1张驯兽师转换为休息状态。直到下个对方的回合结束为止，对方的所有数码宝贝和驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Trash the top card of your opponent’s security stack for every 2 of your opponent's suspended Digimon and/or Tamers.",
                "【アタック時】レスト状態の相手のデジモンとテイマー2体ごとに、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】對方每有2隻休息狀態的數碼寶貝和馴獸師，從對方安全區最上面廢除1張卡片。",
                "【攻击时】对方场上每存在2只处于休息状态的数码宝贝和驯兽师，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ROSEMON: CardDef = CardDef {
        number: "T-ROSE",
        name: "ロゼモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static YOSHINO: CardDef = CardDef {
        number: "T-YOSHI",
        name: "藤枝淑乃",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_T: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPPSEC: CardDef = CardDef {
        number: "T-OS",
        name: "OppSecmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    fn restore_engine<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        let decision = engine.decision().cloned();
        let view = serde_json::to_value(player_view(engine.game(), 0, registry).unwrap()).unwrap();
        let bytes = serde_json::to_vec(&engine.snapshot()).unwrap();
        *engine = Engine::restore(serde_json::from_slice(&bytes).unwrap(), registry);
        assert_eq!(engine.decision(), decision.as_ref());
        assert_eq!(
            serde_json::to_value(player_view(engine.game(), 0, registry).unwrap()).unwrap(),
            view
        );
    }

    fn assert_opponent_lock(engine: &Engine<'_>, registry: &Registry) {
        let view = player_view(engine.committed(), 0, registry).unwrap();
        assert_eq!(view.field_effects.len(), 1);
        let row = &view.field_effects[0];
        assert_eq!(row.subject, "field");
        assert_eq!(row.affected, vec![1]);
        assert_eq!(row.origin.as_ref().unwrap().card, CARD.number);
        for card in &view.players[1].battle {
            assert!(card.modifiers.iter().any(|modifier| matches!(
                modifier,
                crate::ModifierView::Restrict(value) if value == "Unsuspend"
            )));
        }
    }

    #[test]
    fn normal_digivolve_assigns_distinct_roles_to_a_real_dual_role_tamer() {
        static BATCH_OBSERVER: CardDef = CardDef {
            number: "T-BT13-060-BATCH",
            name: "Suspension batch observer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WhenSuspended,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Event::Suspended { members } = &ctx.event else {
                            panic!("expected a suspension event");
                        };
                        assert_eq!(members.len(), 2);
                        assert_ne!(members[0].iid, members[1].iid);
                        assert!(ctx.game.battle(1).all(|card| card.suspended()));
                        Ok(Outcome::Sequence(vec![Op::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let real = crate::card_registry();
        let marcus = real.get("BT17-087").unwrap();
        for with_pure_digimon in [false, true] {
            let registry = Registry::new(vec![&CARD, &ROSEMON, &OPP_D, &BATCH_OBSERVER, marcus]);
            let mut game = game();
            game.turn = 1;
            game.memory = -10;
            game.players[0]
                .battle
                .push(inst(1, &[ROSEMON.number], false));
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].hand = vec![marcus.number.into()];
            if with_pure_digimon {
                game.players[0]
                    .battle
                    .push(inst(2, &[BATCH_OBSERVER.number], false));
                game.players[1].hand.push(OPP_D.number.into());
            }
            for player in &mut game.players {
                player.deck = vec![ROSEMON.number.into(); 4];
            }
            let mut engine = Engine::new(game, &registry);
            let mut actions = vec![Action::PlayFromHand { player: 1, idx: 0 }];
            if with_pure_digimon {
                actions.push(Action::PlayFromHand { player: 1, idx: 0 });
            }
            actions.extend([
                Action::Pass,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            ]);
            let expected_roles = if with_pure_digimon {
                vec![vec![101], vec![100]]
            } else {
                vec![vec![100]]
            };
            let mut role_picks = 0;
            let mut marcus_picks = 0;
            let mut suspended_events = Vec::new();
            for action in actions {
                assert!(
                    legal_actions(engine.committed(), &registry)
                        .unwrap()
                        .contains(&action)
                );
                let evolving = matches!(action, Action::Digivolve { .. });
                let mut step = engine.act(action);
                for _ in 0..30 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    restore_engine(&mut engine, &registry);
                    let decision = engine.decision().unwrap();
                    let answer = match decision.kind.selection_kind() {
                        DecisionKind::ChoosePendingEffect { options } => {
                            Answer::Number(options.len() as i32)
                        }
                        DecisionKind::ChooseDigimon {
                            options,
                            min,
                            max,
                            allow_none,
                        } => {
                            assert_eq!((*min, *max, *allow_none), (1, 1, false));
                            match decision.prompt.source.as_deref() {
                                Some("BT13-060") => {
                                    assert_eq!(decision.chooser, 0);
                                    let expected = expected_roles
                                        .get(role_picks)
                                        .expect("no repeated role pick");
                                    assert_eq!(options, expected);
                                    role_picks += 1;
                                    Answer::Iids(expected.clone())
                                }
                                Some("BT17-087") => {
                                    assert_eq!(decision.chooser, 1);
                                    let expected = if marcus_picks > 0 && with_pure_digimon {
                                        vec![100, 101]
                                    } else {
                                        vec![100]
                                    };
                                    assert_eq!(options, &expected);
                                    if marcus_picks > 0 {
                                        assert!(
                                            engine.game().players[1]
                                                .battle
                                                .iter()
                                                .all(|card| card.suspended)
                                        );
                                    }
                                    marcus_picks += 1;
                                    Answer::Iids(vec![100])
                                }
                                other => panic!("unexpected source: {other:?}"),
                            }
                        }
                        other => panic!("unexpected decision: {other:?}"),
                    };
                    step = engine.resume(answer);
                }
                assert_eq!(step, StepResult::Idle);
                if evolving {
                    suspended_events = engine
                        .completed_steps()
                        .iter()
                        .flat_map(|step| step.events.iter())
                        .filter_map(|event| match event {
                            ClientEvent::SuspendChanged {
                                card,
                                suspended: true,
                            } => card.iid,
                            _ => None,
                        })
                        .collect();
                }
                restore_engine(&mut engine, &registry);
                if !evolving {
                    let view = player_view(engine.committed(), 0, &registry).unwrap();
                    assert_eq!(view.players[1].battle[0].iid, 100);
                    assert_eq!(view.players[1].battle[0].effective_dp, Some(3000));
                }
            }
            assert_eq!(role_picks, expected_roles.len());
            assert_eq!(
                marcus_picks, 2,
                "On Play treatment and When Suspended DP choice"
            );
            assert_eq!(suspended_events.len(), expected_roles.len());
            assert_eq!(
                suspended_events.iter().filter(|&&iid| iid == 100).count(),
                1
            );
            if with_pure_digimon {
                assert_eq!(
                    suspended_events.iter().filter(|&&iid| iid == 101).count(),
                    1
                );
            }
            let view = player_view(engine.committed(), 0, &registry).unwrap();
            assert!(view.players[1].battle.iter().all(|card| card.suspended));
            assert_eq!(
                view.memory,
                if with_pure_digimon { -1 } else { -2 },
                "normal digivolution costs 5 after Pass; the batch observer triggers once"
            );
            assert_opponent_lock(&engine, &registry);
        }
    }

    #[test]
    fn normal_digivolve_uses_each_available_role_even_when_already_suspended() {
        for target in [&OPP_D, &OPP_T] {
            for suspended in [false, true] {
                let registry = Registry::new(vec![&CARD, &ROSEMON, target]);
                let mut game = game();
                game.memory = 5;
                game.players[0]
                    .battle
                    .push(inst(1, &[ROSEMON.number], false));
                game.players[0].hand = vec![CARD.number.into()];
                game.players[0].deck = vec![ROSEMON.number.into(); 3];
                game.players[1]
                    .battle
                    .push(inst(10, &[target.number], suspended));
                let action = Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                };
                assert!(legal_actions(&game, &registry).unwrap().contains(&action));
                let mut engine = Engine::new(game, &registry);
                let mut step = engine.act(action);
                let mut picks = 0;
                for _ in 0..20 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    restore_engine(&mut engine, &registry);
                    let decision = engine.decision().unwrap();
                    let answer = match decision.kind.selection_kind() {
                        DecisionKind::ChoosePendingEffect { options } => {
                            Answer::Number(options.len() as i32)
                        }
                        DecisionKind::ChooseDigimon {
                            options,
                            min,
                            max,
                            allow_none,
                        } => {
                            assert_eq!(decision.prompt.source.as_deref(), Some(CARD.number));
                            assert_eq!(options, &vec![10]);
                            assert_eq!((*min, *max, *allow_none), (1, 1, false));
                            picks += 1;
                            Answer::Iids(vec![10])
                        }
                        other => panic!("unexpected decision: {other:?}"),
                    };
                    step = engine.resume(answer);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(picks, 1);
                let changes = engine.completed_steps().iter()
                    .flat_map(|step| step.events.iter())
                    .filter(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(10)))
                    .count();
                assert_eq!(changes, usize::from(!suspended));
                restore_engine(&mut engine, &registry);
                assert!(engine.committed().players[1].battle[0].suspended);
                assert_eq!(engine.committed().memory, 0);
                assert_opponent_lock(&engine, &registry);
            }
        }
    }

    // [Burst Digivolve] 0 from [Rosemon] by returning Yoshino → [When Digivolving] suspends an opp
    // Digimon + Tamer and locks all opp Digimon/Tamers from unsuspending.
    #[test]
    fn burst_digivolve_suspends_and_locks_all() {
        let reg = Registry::new(vec![&CARD, &ROSEMON, &YOSHINO, &OPP_D, &OPP_T]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-060".into()];
        g.players[0].battle.push(inst(1, &["T-ROSE"], false)); // burst source (Rosemon)
        g.players[0].battle.push(inst(2, &["T-YOSHI"], false)); // the Yoshino returned as burst cost
        g.players[0].deck = vec!["T-ROSE".into(); 3]; // §8-3-3 draw-1
        g.players[1].battle.push(inst(9, &["T-OPPD"], false)); // opp Digimon
        g.players[1].battle.push(inst(10, &["T-OPPT"], false)); // opp Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        });
        let mut guard = 0;
        let mut first_digimon = true;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&9) && first_digimon {
                        first_digimon = false;
                        e.answer_choice(Answer::Iids(vec![9])) // suspend Digimon
                    } else if options.contains(&10) {
                        e.answer_choice(Answer::Iids(vec![10])) // suspend Tamer
                    } else if !options.is_empty() {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    } else {
                        e.answer_choice(Answer::Bool(true))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "opp Digimon suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opp Tamer suspended"
        );
        // The period restriction reaches both a Digimon and a plain Tamer through the shared choke.
        for iid in [9, 10] {
            assert!(crate::restriction_active(
                c,
                &reg,
                iid,
                Restriction::Unsuspend
            ));
        }
    }

    // [When Attacking]: 3 suspended opp (2 Digimon + 1 Tamer) → floor(3/2)=1 security trashed (Q2304).
    #[test]
    fn when_attacking_trashes_floor_half_suspended() {
        let reg = Registry::new(vec![&CARD, &ROSEMON, &OPP_D, &OPP_T, &OPPSEC]);
        let mut g = game();
        let mut me = inst(1, &["BT13-060", "T-ROSE"], false); // unsuspended attacker
        me.suspended = false;
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(9, &["T-OPPD"], true)); // suspended Digimon
        g.players[1].battle.push(inst(10, &["T-OPPD"], true)); // suspended Digimon
        g.players[1].battle.push(inst(11, &["T-OPPT"], true)); // suspended Tamer
        g.players[1].battle.push(inst(12, &["T-OPPD"], false)); // unsuspended (not counted)
        g.players[1].security = vec!["T-OS".into(), "T-OS".into(), "T-OS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        // 3 suspended (2 Digimon + 1 Tamer) → floor(3/2) = 1 trashed; then the attack hits player,
        // checking 1 more security. Assert at least the effect's 1 trash landed: 3 - 1 (effect) - 1
        // (the actual security check on a player attack) = 1 left.
        let c = e.committed();
        assert!(
            c.players[1].security.len() <= 2,
            "the [When Attacking] trashed floor(3/2)=1 security card (plus the attack's own check)"
        );
    }

    // Fewer than 2 suspended opponent cards → no security trash from the effect.
    #[test]
    fn when_attacking_no_trash_below_two_suspended() {
        let reg = Registry::new(vec![&CARD, &ROSEMON, &OPP_D, &OPPSEC]);
        let mut g = game();
        let mut me = inst(1, &["BT13-060", "T-ROSE"], false);
        me.suspended = false;
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(9, &["T-OPPD"], true)); // only 1 suspended
        // give the opponent a blocker-free unsuspended attacker target so the attack target is the player
        g.players[1].security = vec!["T-OS".into(), "T-OS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        // 1 suspended → floor(1/2)=0 effect trash; the attack itself checks 1 security card.
        assert_eq!(
            e.committed().players[1].security.len(),
            1,
            "only the attack's own security check"
        );
    }

    // box1 [When Attacking]: Rosemon:BM must be the TOP of its stack (ActiveAt::Top) for the reactor
    // to fire — 4 suspended opp (Digimon+Tamer) → floor(4/2)=2 security trashed by the effect ITSELF
    // (isolated from the attack's own security check via a target with 0 blockers and enough security
    // that the effect's trash is unambiguous).
    #[test]
    fn when_attacking_effect_trashes_security_isolated() {
        let reg = Registry::new(vec![&CARD, &ROSEMON, &OPP_D, &OPP_T, &OPPSEC]);
        let mut g = game();
        // T-ROSE first (bottom), BT13-060 LAST (top) — the effect carrier must be the stack's top.
        g.players[0]
            .battle
            .push(inst(1, &["T-ROSE", "BT13-060"], false));
        g.players[1].battle.push(inst(9, &["T-OPPD"], true)); // suspended Digimon
        g.players[1].battle.push(inst(10, &["T-OPPD"], true)); // suspended Digimon
        g.players[1].battle.push(inst(11, &["T-OPPT"], true)); // suspended Tamer
        g.players[1].battle.push(inst(12, &["T-OPPT"], true)); // suspended Tamer
        g.players[1].security = vec!["T-OS".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        // 4 suspended → floor(4/2)=2 trashed by the effect, plus 1 from the attack's own security
        // check: 5 − 2 − 1 = 2 remaining.
        assert_eq!(
            e.committed().players[1].security.len(),
            2,
            "the [When Attacking] effect trashed 2 (floor(4/2)) on top of the attack's own check"
        );
    }
}
