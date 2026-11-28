//! LM-004 Thetismon（テティスモン） — Digimon, blue, Lv.5, DP 7000, play 7.
//! Ultimate / Data / 水棲獣人型.
//! Digivolve: blue Lv.4: Cost 3.
//! Effect: 【登場時】【進化時】自分の手札から、青のカード2枚を破棄することで、自分のデジモンと自分の「東御手洗清司郎」1体ずつをアクティブにし、相手のターン終了まで、このデジモンは≪ブロッカー≫を得る。
//! Inherited: 【お互いのターン】［ターンに1回］自分の手札から、「ジェリーモン」の記述があるカードが破棄されたとき、このデジモンをアクティブにできる。
//! Security: none

use crate::card_query::catalog::lm_004 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_004::*;

static UNSUSPEND: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| d.has_color(Color::Blue),
        count: CostCardCount::OptionalExact(2),
        auto_single: false,
        prompt: &TRASH,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let digimons = ctx.all_digimons(Filter::your_digimon());
        let tamers: Vec<_> = ctx
            .game
            .battle(ctx.controller)
            .filter(|i| {
                ctx.game
                    .live_top(ctx.registry, &i.iid())
                    .is_some_and(|d| d.is_tamer() && query::KIYOSHIRO.matches(&d))
            })
            .map(|i| i.iid())
            .collect();
        let first = ctx
            .pick_from_iids_prompt(
                common::joint_first_role_cands(&digimons, &tamers),
                1,
                1,
                &DIGIMON,
            )?
            .into_iter()
            .next();
        let remaining_tamers = tamers
            .into_iter()
            .filter(|iid| first.as_ref() != Some(iid))
            .collect();
        let mut targets: Vec<_> = first.into_iter().collect();
        targets.extend(ctx.pick_from_iids_prompt(remaining_tamers, 1, 1, &TAMER)?);
        let mut ops = Simultaneous::Unsuspend { targets }.into_ops();
        if let Some(iid) = ctx.self_iid.clone() {
            ops.push(Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::Blocker,
                duration: until_their_turn_end(ctx),
            });
        }
        Ok(ops_or_nothing(ops))
    }),
});
fn inherited(ctx: &ActivationCtx) -> RunResult {
    let Event::HandTrashedByEffect { player, cards } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller
        || !cards.iter().any(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::JELLYMON.matches(&d))
        })
    {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNTAP)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "LM-004",
    name: "テティスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Ultimate,
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::AQUABEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
                "[On Play] [When Digivolving] By trashing 2 blue cards in your hand, unsuspend 1 of your Digimon and 1 of your [Kiyoshiro Higashimitarai], and this Digimon gains ＜Blocker＞ until the end of your opponent's turn.",
                "【登場時】【進化時】自分の手札から、青のカード2枚を破棄することで、自分のデジモンと自分の「東御手洗清司郎」1体ずつをアクティブにし、相手のターン終了まで、このデジモンは≪ブロッカー≫を得る。",
                "【登場時】【進化時】從我方手牌中，廢除2張藍色卡片，並將我方數碼寶貝和我方「東御手洗清司郎」各1隻置為活動狀態，在對方回合結束前，此數碼寶貝獲得《格擋》。",
                "【登场时】【进化时】可从我方的手牌中丢弃2张蓝色卡牌，并将我方1只数码宝贝和我方1张“东御手洗清司郎”转换为活跃状态，且直到对方的回合结束为止，此数码宝贝获得《阻挡者》效果。",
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
                "[All Turns] [Once Per Turn] When a card with [Jellymon] in its text is trashed from your hand, you may unsuspend this Digimon.",
                "【お互いのターン】［ターンに1回］自分の手札から、「ジェリーモン」の記述があるカードが破棄されたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］從我方手牌中，有記載「海蜇獸」的卡片被廢除時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当从我方手牌中丢弃记述有“洁莉兽”的卡牌时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &UNSUSPEND,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &UNSUSPEND,
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event, Event::HandTrashedByEffect { player, cards } if *player == ctx.controller && cards.iter().any(|c| ctx.registry.get(c).is_some_and(|d| query::JELLYMON.matches(&d)))),
                )),
                run: |ctx| inherited(ctx),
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
    static DROP: CardDef = CardDef {
        number: "T-GHOST-DROP",
        name: "Discard",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                    player: ctx.controller,
                    indices: vec![0],
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILLER, &HOST, &GAMMA, &JELLY, &ANGO, &GIN, &TAMER, &HIRO, &BLOCKER, &LOCKED,
            &KILL, &DROP,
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
    fn two_blue_payment_unsuspends_both_kinds_and_grants_blocker() {
        let registry = registry();
        for count in [1, 2] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].hand.extend(vec![FILLER.number.into(); count]);
            g.players[0].battle = vec![
                Instance::new(1, vec![HOST.number.into()]).with_suspended(true),
                Instance::new(2, vec![TAMER.number.into()]).with_suspended(true),
            ];
            let mut engine = Engine::new(g, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
            let g = engine.committed();
            assert_eq!(g.players[0].battle[0].suspended, count == 1);
            assert_eq!(g.players[0].battle[1].suspended, count == 1);
            let played = g.players[0]
                .battle
                .iter()
                .find(|i| i.stack().last().map(String::as_str) == Some(CARD.number))
                .unwrap();
            assert_eq!(
                crate::has_keyword(g, &registry, played.iid, Property::Blocker),
                count == 2
            );
        }
    }
    #[test]
    fn inherited_unsuspends_only_once_after_jellymon_text_discards() {
        let registry = registry();
        let mut g = game();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into(), HOST.number.into()]).with_suspended(true),
        ];
        g.players[0].hand = vec![
            DROP.number.into(),
            JELLY.number.into(),
            DROP.number.into(),
            JELLY.number.into(),
        ];
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert!(!engine.committed().players[0].battle[0].suspended);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let step = act(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert!(engine.committed().players[0].battle[0].suspended);
    }
    #[test]
    fn paid_unsuspend_can_choose_active_digimon_and_tamer_without_readying_others() {
        let registry = registry();
        let mut g = game();
        g.players[0].hand = vec![
            CARD.number.into(),
            FILLER.number.into(),
            FILLER.number.into(),
        ];
        g.players[0].battle = vec![
            Instance::new(1, vec![HOST.number.into()]),
            Instance::new(2, vec![HOST.number.into()]).with_suspended(true),
            Instance::new(3, vec![TAMER.number.into()]),
            Instance::new(4, vec![TAMER.number.into()]).with_suspended(true),
        ];
        let mut engine = Engine::new(g, &registry);
        let mut step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut chose_active_digimon = false;
        let mut chose_active_tamer = false;
        for _ in 0..16 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let raw = match decision.kind.selection_kind() {
                DecisionKind::ChooseCards { options, max, .. } => {
                    Answer::Indices((0..usize::from(*max).min(options.len())).collect())
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    assert!(
                        options.contains(&2),
                        "both orientations are eligible Digimon"
                    );
                    chose_active_digimon = true;
                    Answer::Iids(vec![1])
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    assert!(
                        options.contains(&4),
                        "both orientations are eligible Tamers"
                    );
                    chose_active_tamer = true;
                    Answer::Iids(vec![3])
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("Unexpected payment or unsuspend decision: {other:?}"),
            };
            let answer = decision.kind.selected_answer(raw);
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            step = engine.resume(answer);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(chose_active_digimon && chose_active_tamer);
        let g = engine.committed();
        assert!(
            !g.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        assert!(
            g.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert!(
            !g.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
        assert!(
            g.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 4)
                .unwrap()
                .suspended
        );
        assert_eq!(g.players[0].trash, vec![FILLER.number.to_string(); 2]);
        let played = g.players[0]
            .battle
            .iter()
            .find(|i| i.stack().last().map(String::as_str) == Some(CARD.number))
            .unwrap();
        assert!(crate::has_keyword(
            g,
            &registry,
            played.iid,
            Property::Blocker
        ));
    }

    #[test]
    fn inherited_active_host_may_spend_or_preserve_its_once_per_turn_use() {
        let registry = registry();
        for activate_while_active in [true, false] {
            let mut g = game();
            g.players[0].battle.push(Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            ));
            g.players[0].hand = vec![
                DROP.number.into(),
                JELLY.number.into(),
                DROP.number.into(),
                JELLY.number.into(),
            ];
            let mut engine = Engine::new(g, &registry);
            let first = act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            assert_eq!(
                first,
                StepResult::AwaitDecision,
                "an active host may choose to execute the inherited effect"
            );
            assert_eq!(
                finish(&mut engine, &registry, first, activate_while_active),
                StepResult::Idle
            );
            assert!(!engine.committed().players[0].battle[0].suspended);
            let attack = act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            assert_eq!(
                finish(&mut engine, &registry, attack, true),
                StepResult::Idle
            );
            assert!(engine.committed().players[0].battle[0].suspended);
            let second = act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
            );
            assert_eq!(
                second,
                if activate_while_active {
                    StepResult::Idle
                } else {
                    StepResult::AwaitDecision
                }
            );
            assert_eq!(
                finish(&mut engine, &registry, second, true),
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[0].battle[0].suspended,
                activate_while_active,
                "choosing execution spends OPT even when the host was already active; declining preserves it"
            );
        }
    }
    // Synthetic ability composition: no printed Kiyoshiro card is claimed to have this effect.
    static DUAL_ROLE_KIYOSHIRO: CardDef = CardDef {
        number: "T-LM04-DUAL-KIYOSHIRO",
        name: "東御手洗清司郎",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(4),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::treated_as_digimon(3000)],
            },
        }],
        ..CardDef::EMPTY
    };

    fn joint_roles_case(two_tamers: bool, first_suspended: bool, second_suspended: bool) {
        let registry = Registry::new(vec![&CARD, &FILLER, &GAMMA, &DUAL_ROLE_KIYOSHIRO]);
        let mut g = game();
        g.players[0].battle = vec![
            Instance::new(1, vec![GAMMA.number.into()]).with_suspended(if two_tamers {
                true
            } else {
                first_suspended
            }),
            Instance::new(2, vec![DUAL_ROLE_KIYOSHIRO.number.into()]).with_suspended(
                if two_tamers {
                    first_suspended
                } else {
                    second_suspended
                },
            ),
        ];
        if two_tamers {
            g.players[0].battle.push(
                Instance::new(3, vec![DUAL_ROLE_KIYOSHIRO.number.into()])
                    .with_suspended(second_suspended),
            );
        }
        g.players[0].hand = vec![
            CARD.number.into(),
            FILLER.number.into(),
            FILLER.number.into(),
        ];
        let orientations: Vec<_> = g.players[0]
            .battle
            .iter()
            .map(|i| (i.iid, i.suspended))
            .collect();
        let mut engine = Engine::new(g, &registry);
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 2), 3000);
        let mut step = act(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut roles = 0;
        for _ in 0..16 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let raw = match decision.kind.selection_kind() {
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => {
                    assert_eq!((*min, *max), (2, 2));
                    assert!(options.len() >= 2);
                    Answer::Indices(vec![0, 1])
                }
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    assert_eq!((*min, *max), (1, 1));
                    assert_eq!(
                        engine.game().players[0].battle[0]
                            .stack()
                            .last()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                    for &(iid, suspended) in &orientations {
                        assert_eq!(
                            engine.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.iid == iid)
                                .unwrap()
                                .suspended,
                            suspended,
                            "neither role is processed before both targets are selected"
                        );
                    }
                    let (expected, picked) = if roles == 0 {
                        if two_tamers {
                            (vec![1, 2, 3], 2)
                        } else {
                            (vec![1], 1)
                        }
                    } else {
                        assert_eq!(roles, 1);
                        if two_tamers {
                            (vec![3], 3)
                        } else {
                            (vec![2], 2)
                        }
                    };
                    assert_eq!(
                        *options, expected,
                        "the two roles must stay jointly fillable without repeating a target"
                    );
                    roles += 1;
                    Answer::Iids(vec![picked])
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("Unexpected joint-role decision: {other:?}"),
            };
            let answer = decision.kind.selected_answer(raw);
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            step = engine.resume(answer);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(roles, 2, "both mandatory roles are filled");
        let g = engine.committed();
        assert_eq!(g.memory, 7);
        assert_eq!(g.players[0].trash, vec![FILLER.number.to_string(); 2]);
        assert_eq!(
            g.players[0].battle[0].suspended, two_tamers,
            "the unchosen Thetismon stays suspended when the two Tamers are selected"
        );
        assert!(
            g.players[0]
                .battle
                .iter()
                .filter(|i| i.iid != 1)
                .all(|i| !i.suspended)
        );
        assert!(crate::has_keyword(g, &registry, 1, Property::Blocker));
    }

    #[test]
    fn joint_unsuspend_reserves_the_only_kiyoshiro_for_the_tamer_role() {
        for first_suspended in [false, true] {
            for second_suspended in [false, true] {
                joint_roles_case(false, first_suspended, second_suspended);
            }
        }
    }

    #[test]
    fn joint_unsuspend_never_selects_the_same_dual_role_kiyoshiro_twice() {
        for first_suspended in [false, true] {
            for second_suspended in [false, true] {
                joint_roles_case(true, first_suspended, second_suspended);
            }
        }
    }
}
