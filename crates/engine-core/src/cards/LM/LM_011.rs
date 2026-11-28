//! LM-011 SymbareAngoramon（ジンバーアンゴラモン） — Digimon, green, Lv.4, DP 5000, play 5.
//! Champion / Vaccine / 獣人型.
//! Digivolve: green Lv.3: Cost 2.
//! Effect: 【登場時】【進化時】相手のデジモン1体をレストさせる。その後、アクティブ状態の相手のデジモンがいないなら、相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫を得る。
//! Inherited: 【自分のターン】このデジモンに「アンゴラモン」の記述がある間、このデジモンをDP+2000。
//! Security: none

use crate::card_query::catalog::lm_011 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_011::*;

fn after_suspend(ctx: &Ctx) -> RunResult {
    if !ctx
        .all_digimons(Filter::opponent_digimon().suspended(false))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Blocker,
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

pub static CARD: CardDef = CardDef {
    number: "LM-011",
    name: "ジンバーアンゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::BEASTKIN],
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
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if they have no unsuspended Digimon, 1 of your Digimon gains ＜Blocker＞ until the end of your opponent's turn.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、アクティブ状態の相手のデジモンがいないなら、相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫を得る。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，若場上不存在對方活動狀態的數碼寶貝，在對方回合結束前，我方1隻數碼寶貝獲得《格擋》。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，若对方场上不存在处于活跃状态的数码宝贝，则直到对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] While this Digimon has [Angoramon] in its text, it gets +2000 DP.",
                "【自分のターン】このデジモンに「アンゴラモン」の記述がある間、このデジモンをDP+2000。",
                "【我方回合】在此數碼寶貝有記載「安哥拉獸」時，此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝记述有“安哥拉兽”的期间，此数码宝贝的DP+2000。",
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
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                ctx.this_card()
                    .is_some_and(|d| query::ANGORAMON.matches(&d))
            },
            grants: &[Modifier::Dp(2000)],
        },
    }],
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
    fn blocker_requires_no_active_opponent_digimon_after_suspension() {
        let registry = registry();
        for opponent in [None, Some(FILLER.number), Some(LOCKED.number)] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            if let Some(card) = opponent {
                g.players[1]
                    .battle
                    .push(Instance::new(2, vec![card.into()]));
            }
            let mut engine = Engine::new(g, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
            let g = engine.committed();
            let me = g.players[0].battle[0].iid;
            assert_eq!(
                crate::has_keyword(g, &registry, me, Property::Blocker),
                opponent != Some(LOCKED.number)
            );
        }
    }
    #[test]
    fn inherited_bonus_applies_to_angoramon_text_host_on_your_turn() {
        let registry = registry();
        let mut g = game();
        g.players[0].battle.push(Instance::new(
            1,
            vec![CARD.number.into(), ANGO.number.into()],
        ));
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 14000);
        let step = act(&mut engine, &registry, Action::Pass);
        assert_eq!(
            finish(&mut engine, &registry, step, false),
            StepResult::Idle
        );
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 12000);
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
        assert!(
            !crate::has_keyword(g, &registry, g.players[0].battle[0].iid, Property::Blocker),
            "the remaining active opponent prevents the Blocker benefit"
        );
    }
    #[test]
    fn paid_digivolution_suspends_then_grants_blocker_through_the_opponents_turn() {
        let registry = Registry::new(vec![&CARD, &FILLER, &crate::cards::card_lm_008::CARD]);
        let mut g = game();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["LM-008".into()]));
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
        assert_eq!(g.memory, 8);
        assert_eq!(g.players[0].deck.len(), 19);
        assert_eq!(
            g.players[0].battle[0]
                .stack()
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            vec!["LM-008", CARD.number]
        );
        assert!(g.players[1].battle[0].suspended);
        assert!(crate::has_keyword(g, &registry, 1, Property::Blocker));
        let step = act(&mut engine, &registry, Action::Pass);
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert_eq!(engine.committed().turn, 1);
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Blocker
        ));
        let step = act(&mut engine, &registry, Action::Pass);
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Blocker
        ));
    }
}
