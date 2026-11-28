//! BT9-055 GrandisKuwagamon（グランディスクワガーモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Insectoid]/[X Antibody], Virus.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [GranKuwagamon]
//!         [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if this Digimon is
//!         attacking, you may switch the target of attack to 1 of your opponent's suspended Digimon.
//!         [Your Turn] This Digimon gets +4000 DP.
//!         [End of Attack][Once Per Turn] If [GranKuwagamon] or [X Antibody] is in this Digimon's
//!         digivolution cards, suspend 1 of your opponent's Digimon and unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1850, Q1849, Q1851.

use crate::card_query::catalog::bt9_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_055::SUSPEND_DV;

use crate::decision::prompt::catalog::bt9_055::SUSPEND_EOA;
use crate::decision::prompt::catalog::bt9_055::SWITCH_PICK;

/// "[GranKuwagamon] or [X Antibody] in this Digimon's digivolution cards" — a NAME check (Q1850)
/// over the under-cards (every stack position below the top).
fn has_named_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_GRANKUWAGAMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_DV)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            move |ctx, _| retarget_after_suspend(ctx, me),
        ));
    }
    retarget_after_suspend(ctx, me)
}

fn retarget_after_suspend(ctx: &Ctx, me: Iid) -> RunResult {
    if !ctx
        .game
        .current_attack()
        .as_ref()
        .is_some_and(|attack| attack.attacker == me)
    {
        return Ok(Outcome::Nothing);
    }
    let pool = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    if !pool.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(pool, 0, 1, &SWITCH_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(iid),
        }]));
    }
    Ok(Outcome::Nothing)
}

fn end_of_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_named_under_card(ctx, me.clone()) {
        return Ok(Outcome::Nothing); // condition unmet
    }
    // Suspend 1 opponent Digimon (mandatory if a target exists) AND unsuspend THIS Digimon.
    let mut ops = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_EOA)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    ops.push(Op::Unsuspend { iid: me });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-055",
    name: "グランディスクワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [GranKuwagamon].
        DigivolveReq {
            cost: 1,
            name_exact: Some("グランクワガーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::X_ANTIBODY],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(4000)],
        },
    }],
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
                "[When Digivolving] Suspend 1 of your opponent's Digimon. Then, if this Digimon is attacking, you may switch the target of attack to 1 of your opponent’s suspended Digimon.",
                "【進化時】相手のデジモン1体をレストさせる。その後、このデジモンがアタック中なら、アタックの対象をレスト状態の相手のデジモン1体に変更できる。",
                "【進化時】使對方1隻數碼寶貝休息。之後，若此數碼寶貝在攻擊中，可將攻擊對象變為對方1隻休息狀態的數碼寶貝。",
                "【进化时】将对方的1只数码宝贝转换为休息状态。此后，若此数码宝贝在攻击中，可以将攻击对象变更为对方1只处于休息状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] If [GranKuwagamon] or [X Antibody] is in this Digimon’s digivolution cards, suspend 1 of your opponent’s Digimon and unsuspend this Digimon.",
                "【アタック終了時】[ターンに1回]このデジモンの進化元に、「グランクワガーモン」か「X抗体」があるとき、相手のデジモン1体をレストさせ、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］此數碼寶貝的進化元中，有「究極古加獸」或「X抗體」時，使對方1隻數碼寶貝休息，此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]当此数码宝贝的进化源中存在“巨大古加兽”或“X抗体”时，将对方的1只数码宝贝转换为休息状态，将此数码宝贝转换为活跃状态。",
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
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GRAN: CardDef = CardDef {
        number: "T-GRAN",
        name: "グランクワガーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolving GranKuwagamon → GrandisKuwagamon suspends 1 opponent Digimon.
    #[test]
    fn when_digivolving_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &GRAN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-GRAN"], false));
        g.players[0].hand = vec!["BT9-055".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Both digivolve lines match (printed + name_exact) → pick the cheapest line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended"
        );
    }

    // [Your Turn] +4000 DP: GrandisKuwagamon's effective DP is 12000 + 4000 = 16000 on your turn.
    #[test]
    fn your_turn_plus_4000_dp() {
        let reg = Registry::new(vec![&CARD, &GRAN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(inst(1, &["T-GRAN", "BT9-055"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            16000,
            "+4000 on your turn"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            12000,
            "no bonus on the opponent's turn"
        );
    }

    // [End of Attack][OPT]: with a [GranKuwagamon] digivolution card, after attacking, suspend 1
    // opponent Digimon and unsuspend self.
    #[test]
    fn end_of_attack_suspends_and_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &GRAN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // GrandisKuwagamon over a [GranKuwagamon] dv-card, unsuspended (can attack).
        g.players[0]
            .battle
            .push(inst(1, &["T-GRAN", "BT9-055"], false));
        // An opponent suspended Digimon to attack + a second to suspend at end of attack.
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        g.players[1].deck = vec!["T-FOE".into(); 3];
        g.players[1].security = vec![];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // At end of attack, suspend the unsuspended foe (iid 11).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // Self unsuspended after attacking; the chosen foe (11) suspended.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "GrandisKuwagamon unsuspended itself at end of attack"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "the chosen opponent Digimon was suspended"
        );
    }

    // Synthetic attacking source invokes real digivolution; the original attack stays in flight.
    #[test]
    fn independent_retarget_reads_actual_rest_during_digivolution() {
        static ATTACK_DV: CardDef = CardDef {
            number: "T-ATTACK-DV",
            name: "Plain Attacker",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::EffectDigivolveFromHand {
                                target: ctx.self_iid.clone().unwrap(),
                                hand_index: 0,
                                payment: Payment::WithoutPaying,
                                controller: 0,
                                requirements: RequirementMode::test_ignore_all(),
                                lines: LineScope::PrintedRequirements,
                                line_cost_cap: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACK_DV, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &[ATTACK_DV.number], false));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![FOE.number.into(); 2];
        let mut blocked = inst(10, &[FOE.number], false);
        blocked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(blocked);
        g.players[1].battle.push(inst(11, &[FOE.number], true));
        g.players[1].security = vec![FOE.number.into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_switch = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if d.prompt.label.as_ref() == Some(&SWITCH_PICK) {
                        saw_switch = true;
                        assert!(!options.contains(&10), "only actually suspended targets");
                        assert_eq!(options, vec![11]);
                        e.answer_choice(Answer::Iids(vec![11]))
                    } else {
                        assert!(options.contains(&10));
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_switch, "independent retarget must still be offered");
        assert_eq!(e.committed().players[1].security.len(), 2);
        assert!(e.committed().players[1].battle.iter().all(|i| i.iid != 11));
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(CARD.number)
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    #[test]
    fn selection_b_evolution_and_attack_end_keep_rested_targets() {
        let gran = &crate::cards::card_bt1_083::CARD;
        let plain = &crate::cards::card_st1_03::CARD;
        assert_eq!(
            (gran.name, gran.level),
            ("グランクワガーモン", CardNumber::new(6))
        );
        let registry = Registry::new(vec![&CARD, gran, plain]);
        for chosen in [10, 11] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![selection_b_instance(1, &[gran.number], false)];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = vec![plain.number.into(); 3];
            game.players[1].battle = vec![
                selection_b_instance(10, &[plain.number], true),
                selection_b_instance(11, &[plain.number], false),
            ];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(SUSPEND_DV.text()) {
                        saw = true;
                        selection_b_options(d, &[10, 11]);
                        Answer::Iids(vec![chosen])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended == (chosen == 11))
            );
            let mut game = selection_b_game();
            game.players[0].battle =
                vec![selection_b_instance(1, &[gran.number, CARD.number], false)];
            game.players[1].battle = vec![
                selection_b_instance(10, &[plain.number], true),
                selection_b_instance(11, &[plain.number], false),
            ];
            game.players[1].security = vec![SecCard::down(plain.number.into()); 4];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(SUSPEND_EOA.text()) {
                        saw = true;
                        selection_b_options(d, &[10, 11]);
                        Answer::Iids(vec![chosen])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && !i.suspended)
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended == (chosen == 11))
            );
            let mut second = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                |d, _| {
                    second |= d.prompt.label.as_ref() == Some(SUSPEND_EOA.text());
                    selection_b_default(d)
                },
            );
            assert!(
                !second,
                "attack-end OPT is spent even with a same-state opponent choice"
            );
        }
    }
}
