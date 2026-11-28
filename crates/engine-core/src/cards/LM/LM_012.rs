//! LM-012 Lamortmon（ラモールモン） — Digimon, green, Lv.5, DP 8000, play 8.
//! Ultimate / Vaccine / 獣型.
//! Digivolve: green Lv.4: Cost 3.
//! Effect: 【登場時】【進化時】相手のデジモン1体をレストさせる。その後、アクティブ状態の相手のデジモンがいないなら、相手のターン終了まで、相手のデジモン1体はアクティブにならない。
//! Inherited: 【お互いのターン】［ターンに1回］「アンゴラモン」の記述がある自分のデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。
//! Security: none

use crate::card_query::catalog::lm_012 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_012::*;

fn after_suspend(ctx: &Ctx) -> RunResult {
    if !ctx
        .all_digimons(Filter::opponent_digimon().suspended(false))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Unsuspend,
        duration: until_their_turn_end(ctx),
    }]))
}
fn suspend_then(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND)? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| after_suspend(ctx),
        )),
        None => after_suspend(ctx),
    }
}
fn inherited_battle_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "LM-012",
    name: "ラモールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    traits: &[TypeTrait::BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],

    effect_texts: &[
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if they have no unsuspended Digimon, 1 of their Digimon can't unsuspend until the end of their turn.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、アクティブ状態の相手のデジモンがいないなら、相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，若場上不存在對方活動狀態的數碼寶貝，在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，若对方场上不存在处于活跃状态的数码宝贝，则直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When one of your Digimon with [Angoramon] in their texts deletes an opponent's Digimon in battle, trash the top card of their security stack.",
                "【お互いのターン】［ターンに1回］「アンゴラモン」の記述がある自分のデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］我方有記載「安哥拉獸」的數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当我方记述有“安哥拉兽”的数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    common::opponent_digimon_deleted_in_battle_by(ctx, |facts| {
                        query::ANGORAMON.matches_event(facts)
                    })
                })),
                run: |ctx| inherited_battle_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static FILLER: CardDef = CardDef {
        number: "T-GHOST-FILLER",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-GHOST-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Blue,
            Color::Red,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(8),
        traits: &[TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static GAMMA: CardDef = CardDef {
        number: "T-GHOST-GAMMA",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static JELLY: CardDef = CardDef {
        number: "T-GHOST-JELLY",
        name: "ジェリーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ANGO: CardDef = CardDef {
        number: "T-GHOST-ANGO",
        name: "アンゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static GIN: CardDef = CardDef {
        number: "T-GHOST-GIN",
        name: "ギンリュウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-GHOST-TAMER",
        name: "東御手洗清司郎",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HIRO: CardDef = CardDef {
        number: "T-GHOST-HIRO",
        name: "天ノ河宙",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-GHOST-BLOCKER",
        name: "Blocker",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(30000),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static LOCKED: CardDef = CardDef {
        number: "T-GHOST-LOCKED",
        name: "Cannot suspend",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Suspend)],
            },
        }],
        ..CardDef::EMPTY
    };
    static KILL: CardDef = CardDef {
        number: "T-GHOST-KILL",
        name: "Delete level four",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(
                    Simultaneous::Delete {
                        targets: ctx.all_digimons(Filter::any_digimon().min_level(4).max_level(4)),
                    }
                    .into_ops(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILLER, &HOST, &GAMMA, &JELLY, &ANGO, &GIN, &TAMER, &HIRO, &BLOCKER, &LOCKED,
            &KILL,
        ])
    }
    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.ensure_next_iid(100);
        for player in &mut game.players {
            player.deck = vec![FILLER.number.into(); 20];
            player.security = vec![FILLER.number.into(); 5];
        }
        game
    }
    fn act(engine: &mut Engine<'_>, registry: &Registry, action: Action) -> StepResult {
        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action),
            "Illegal fixture action: {action:?}"
        );
        engine.act(action)
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) -> StepResult {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                return step;
            }
            let decision = engine.decision().unwrap();
            let answer = if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                let raw = match decision.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(accept),
                    DecisionKind::ChooseDigimon {
                        options,
                        min,
                        max,
                        allow_none,
                    } => Answer::Iids(
                        options
                            .iter()
                            .take(if accept {
                                usize::from((*min).max(1).min(*max))
                            } else if *allow_none {
                                0
                            } else {
                                usize::from(*min)
                            })
                            .copied()
                            .collect(),
                    ),
                    DecisionKind::ChooseCards {
                        options,
                        min,
                        max,
                        allow_none,
                        ..
                    } => Answer::Indices(
                        (0..if accept {
                            usize::from(*max).min(options.len())
                        } else if *allow_none {
                            0
                        } else {
                            usize::from(*min)
                        })
                            .collect(),
                    ),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(
                        constraints
                            .complete_order(selected, &[])
                            .expect("legal reveal order"),
                    ),
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    other => panic!("Unexpected decision: {other:?}"),
                };
                decision.kind.selected_answer(raw)
            };
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            *engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
            step = engine.resume(answer);
        }
        panic!("Decision loop did not finish")
    }
    #[test]
    fn played_lamortmon_keeps_the_suspended_target_suspended_next_turn() {
        let registry = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1]
            .battle
            .push(Instance::new(2, vec![FILLER.number.into()]));
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let step = act(&mut engine, &registry, Action::Pass);
        assert_eq!(
            finish(&mut engine, &registry, step, false),
            StepResult::Idle
        );
        assert!(engine.committed().players[1].battle[0].suspended);
    }
    #[test]
    fn inherited_observes_another_angoramon_battle_win_once_per_turn() {
        let registry = registry();
        let mut g = game();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
            Instance::new(2, vec![ANGO.number.into()]),
            Instance::new(3, vec![ANGO.number.into()]),
        ];
        g.players[1].battle = vec![
            Instance::new(10, vec![FILLER.number.into()]).with_suspended(true),
            Instance::new(11, vec![FILLER.number.into()]).with_suspended(true),
        ];
        let mut engine = Engine::new(g, &registry);
        for (attacker, target) in [(2, 10), (3, 11)] {
            let step = act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker,
                    target: crate::AttackTargetData::Digimon(target),
                },
            );
            assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        }
        assert_eq!(engine.committed().players[1].security.len(), 4);
    }
    #[test]
    fn suspension_can_choose_a_rested_target_and_leave_the_active_opponent_untouched() {
        let registry = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![
            Instance::new(10, vec![FILLER.number.into()]).with_suspended(true),
            Instance::new(11, vec![FILLER.number.into()]),
        ];
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        assert_eq!(
            step,
            StepResult::AwaitDecision,
            "both orientations must remain selectable"
        );
        let decision = engine.decision().unwrap();
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("Expected the suspension target selection");
        };
        assert!(
            options.contains(&10),
            "an already rested opponent is still eligible"
        );
        assert!(
            options.contains(&11),
            "the active opponent is also eligible"
        );
        let answer = decision.kind.selected_answer(Answer::Iids(vec![10]));
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        let step = engine.resume(answer);
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let g = engine.committed();
        assert!(
            g.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert!(
            !g.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
        let step = act(&mut engine, &registry, Action::Pass);
        assert_eq!(
            finish(&mut engine, &registry, step, false),
            StepResult::Idle
        );
        assert!(
            engine.committed().players[1]
                .battle
                .iter()
                .all(|i| !i.suspended),
            "the remaining active opponent prevents the unsuspend lock"
        );
    }
    fn retaliation_battle(winner: &str, observer_is_winner: bool, pending_choice: bool) {
        let registry = Registry::new(vec![
            &CARD,
            &FILLER,
            &crate::cards::card_lm_013::CARD,
            &crate::cards::card_lm_039::CARD,
            &crate::cards::card_bt2_074::CARD,
            &crate::cards::card_st6_01::CARD,
            &crate::cards::card_st6_04::CARD,
        ]);
        let mut g = game();
        g.turn = 1;
        g.memory = -3;
        g.players[0].battle.push(
            Instance::new(1, vec![CARD.number.into(), "LM-013".into()])
                .with_suspended(observer_is_winner),
        );
        let target = if observer_is_winner { 1 } else { 2 };
        if !observer_is_winner {
            g.players[0]
                .battle
                .push(Instance::new(target, vec![winner.into()]).with_suspended(true));
        }
        // Pagumon's real inherited effect creates an explicit same-batch ordering choice.
        let devimon = if pending_choice {
            vec!["ST6-01".into(), "ST6-04".into(), "BT2-074".into()]
        } else {
            vec!["BT2-074".into()]
        };
        g.players[1].battle.push(Instance::new(3, devimon));
        let attack = Action::Attack {
            attacker: 3,
            target: crate::AttackTargetData::Digimon(target),
        };
        assert!(
            crate::legal_actions(&g, &registry)
                .unwrap()
                .contains(&attack)
        );
        let mut engine = Engine::new(g, &registry);
        let mut step = act(&mut engine, &registry, attack);
        let mut chose_retaliation = false;
        for _ in 0..16 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let DecisionKind::ChoosePendingEffect { options } = decision.kind.selection_kind()
            else {
                panic!("Expected a pending-effect ordering decision");
            };
            let selected = if let Some(index) = options
                .iter()
                .position(|option| option.keyword.as_deref() == Some("Retaliation"))
            {
                assert_eq!(
                    decision.chooser, 1,
                    "the turn player orders their pending effects first"
                );
                chose_retaliation = true;
                index
            } else {
                0
            };
            let answer = decision
                .kind
                .selected_answer(Answer::Number(selected as i32));
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            step = engine.resume(answer);
        }
        assert_eq!(step, StepResult::Idle);
        if pending_choice {
            assert!(
                chose_retaliation,
                "the restored ordering choice explicitly resolves Retaliation first"
            );
        }
        let g = engine.committed();
        assert!(
            !g.players[0]
                .battle
                .iter()
                .any(|instance| instance.iid == target)
        );
        assert!(g.players[1].battle.is_empty());
        let should_trash_security = !observer_is_winner && winner == "LM-013";
        assert_eq!(
            g.players[1].security.len(),
            if should_trash_security { 4 } else { 5 }
        );
        assert_eq!(
            g.players[0].battle.iter().any(|instance| instance.iid == 1),
            !observer_is_winner
        );
        let winner_deletion = engine
            .events()
            .iter()
            .position(|event| {
                matches!(event,
            ClientEvent::Deleted { card, cause: Cause::Effect, .. } if card.iid == Some(target))
            })
            .unwrap();
        let inherited_activation = engine.events().iter().position(|event| matches!(event,
            ClientEvent::EffectActivated { inherited_from: Some(source), .. } if source.card.as_deref() == Some(CARD.number)));
        if should_trash_security {
            assert!(
                winner_deletion < inherited_activation.unwrap(),
                "the surviving observer activates after the winner has left"
            );
        } else {
            assert!(
                inherited_activation.is_none(),
                "an unqualified winner or departed source cannot activate the inherited box"
            );
        }
    }

    #[test]
    fn inherited_battle_trigger_survives_the_other_winners_retaliation_deletion() {
        for pending_choice in [false, true] {
            retaliation_battle("LM-013", false, pending_choice);
        }
    }

    #[test]
    fn winning_without_angoramon_text_never_triggers_the_inherited_box() {
        retaliation_battle("LM-039", false, true);
    }

    #[test]
    fn retaliation_deleting_the_inherited_effects_own_host_cancels_its_pending() {
        retaliation_battle("LM-013", true, true);
    }
    #[test]
    fn paid_digivolution_suspends_and_keeps_the_target_rested_until_its_turn_ends() {
        let registry = Registry::new(vec![&CARD, &FILLER, &crate::cards::card_lm_011::CARD]);
        let mut g = game();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["LM-011".into()]));
        g.players[0].hand.push(CARD.number.into());
        g.players[1]
            .battle
            .push(Instance::new(2, vec![FILLER.number.into()]));
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let g = engine.committed();
        assert_eq!(g.memory, 7);
        assert_eq!(g.players[0].deck.len(), 19);
        assert_eq!(
            g.players[0].battle[0]
                .stack()
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            vec!["LM-011", CARD.number]
        );
        assert!(g.players[1].battle[0].suspended);
        assert!(crate::restriction_active(
            g,
            &registry,
            2,
            Restriction::Unsuspend
        ));
        let step = act(&mut engine, &registry, Action::Pass);
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert_eq!(engine.committed().turn, 1);
        assert!(engine.committed().players[1].battle[0].suspended);
        let step = act(&mut engine, &registry, Action::Pass);
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert!(!crate::restriction_active(
            engine.committed(),
            &registry,
            2,
            Restriction::Unsuspend
        ));
    }
}
