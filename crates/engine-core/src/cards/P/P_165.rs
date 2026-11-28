//! P-165 ShoeShoemon / シューシューモン — digimon; yellow; play cost 4.
//! Level: 4; DP: 4000; Form: Champion; Attribute: Virus; Traits: パペット型/リベレイター.
//! Digivolve: [{"colors": ["yellow"], "cost": 2, "level": 3}].
//! Effect (en): [Security] At the end of the battle, play this card without paying the cost.[On Play] [When Digivolving] Play 1 [Familiar] Token. (Digimon/Yellow/3000 DP/"[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.") At the end of your opponent’s turn, delete that token.
//! Effect (ja): 【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。【登場時】【進化時】「使い魔」（デジモン・黄・DP3000・【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。）トークン1体を登場させる。相手のターン終了時、そのトークンを消滅させる。
//! Inherited (en): ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)
//! Inherited (ja): ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）
//! Security (en): none
//! Security (ja): none

use crate::cards::prelude::*;

fn token(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::CreateToken {
            player: ctx.controller,
            token: "BT22-Familiar-Token".into(),
            count: 1,
        }],
        |ctx, applied| {
            Ok(Outcome::Sequence(
                applied
                    .played()
                    .into_iter()
                    .map(|iid| Op::ScheduleFutureLeave {
                        iid,
                        repeat: true,
                        when_turn_count: ctx.game.turn_count(),
                        kind: FutureLeaveKind::Delete,
                        at: FutureLeaveAt::OpponentTurnEnd,
                    })
                    .collect(),
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-165",
    name: "シューシューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::PUPPET, TypeTrait::LIBERATOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        cost: 2,
        level: Some(3),
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Play 1 [Familiar] Token. (Digimon/Yellow/3000 DP/\"[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.\") At the end of your opponent’s turn, delete that token.",
                "【登場時】【進化時】「使い魔」（デジモン・黄・DP3000・【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。）トークン1体を登場させる。相手のターン終了時、そのトークンを消滅させる。",
                "【登場時】【進化時】使1隻「使役魔」（數碼寶貝・黃・DP3000・【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000。）的指示物登場。在對方回合結束時，消滅該指示物。",
                "【登场时】【进化时】登场1只“使魔”（数码宝贝·黄色·DP3000·【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。）的替代卡。当对方的回合结束时，消灭该替代卡。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)",
                "≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）",
                "《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）",
                "《屏障》（当此数码宝贝在战斗中将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle])),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| token(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| token(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T536-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK_DRAGON,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T536-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::THREE_MUSKETEERS,
        ],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T536-EVOLUTION",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(9),
        traits: &[
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::EARTH_DRAGON,
        ],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T536-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &EVOLUTION, &DRIVER]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec!["BT1-010".into()])];
        for p in &mut game.players {
            p.deck = vec!["BT1-010".into(); 12];
            p.security = vec![SecCard::down("BT1-010".into()); 3];
        }
        (game, registry)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                let sets = roles
                    .iter()
                    .map(|role| {
                        role.groups
                            .iter()
                            .flat_map(|group| {
                                let picks = group
                                    .eligible
                                    .iter()
                                    .filter(|i| !used.contains(*i))
                                    .take(usize::from(group.min))
                                    .copied()
                                    .collect::<Vec<_>>();
                                used.extend(picks.iter().copied());
                                picks
                            })
                            .collect()
                    })
                    .collect();
                Answer::RoleIndices(sets)
            }
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped { groups, combos, .. } => {
                Answer::Indices(if let Some(first) = combos.first() {
                    first.clone()
                } else {
                    groups
                        .iter()
                        .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                        .copied()
                        .collect()
                })
            }
            other => panic!("unexpected actual pause: {other:?}"),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..40 {
            let Some(decision) = engine.decision().cloned() else {
                return;
            };
            let a = pick(&decision.kind, decline);
            let result = answer(engine, registry, a);
            assert!(!matches!(result, StepResult::Failed(_)));
        }
        panic!("did not finish actual choices");
    }
    fn play<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        input(
            engine,
            registry,
            Ok(Action::PlayFromHand { player: 0, idx: 0 }),
        );
        finish(engine, registry, false);
    }

    fn main_phase<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        for _ in 0..5 {
            if engine.game().phase == Phase::Main {
                return;
            }
            input(engine, registry, Ok(Action::AdvancePhase));
            finish(engine, registry, true);
        }
        panic!("opening did not reach Main");
    }
    #[test]
    fn on_play_schedules_only_actual_token_for_opponent_end() {
        let (g, r) = setup();
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert_eq!(e.game().pending_future_leaves.len(), 1);
        let token = e.game().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().unwrap() == "BT22-Familiar-Token")
            .unwrap();
        assert_eq!(e.game().pending_future_leaves[0].iid, token.iid);
        assert!(e.game().pending_future_leaves[0].repeat);
        input(&mut e, &r, Ok(Action::Pass));
        finish(&mut e, &r, true);
        assert_eq!(e.game().players[0].battle.len(), 3);
        main_phase(&mut e, &r);
        input(&mut e, &r, Ok(Action::Pass));
        finish(&mut e, &r, false);
        assert!(
            !e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().unwrap() == "BT22-Familiar-Token")
        );
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(e.game().players[1].trash.iter().any(|c| c == "BT1-010"));
    }
    #[test]
    fn security_battle_then_self_and_token_play() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.players[0].hand.clear();
        g.players[0].battle.clear();
        g.players[0].security = vec![SecCard::down("P-165".into())];
        g.players[1].battle[0].played_this_turn = false;
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 10,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(&mut e, &r, true);
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().unwrap() == "P-165")
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().unwrap() == "BT22-Familiar-Token")
        );
    }
    #[test]
    fn inherited_barrier_uses_actual_security_cost() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle = vec![Instance::new(1, vec!["P-165".into(), "BT1-010".into()])];
        g.players[0].battle[0].suspended = true;
        g.turn = 1;
        g.memory = -10;
        g.players[1].battle = vec![Instance::new(10, vec![SOURCE.number.into()])];
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 10,
                target: crate::AttackTarget::Digimon(1),
            }),
        );
        finish(&mut e, &r, false);
        assert_eq!(e.game().players[0].battle.len(), 1);
        assert_eq!(e.game().players[0].security.len(), 2);
    }
    #[test]
    fn q4275_security_token_created_during_opponent_end_waits_for_next_opponent_end() {
        let (mut game, registry) = setup();
        game.turn = 1;
        game.memory = -5;
        game.players[0].battle.clear();
        game.players[0].hand.clear();
        game.players[0].security = vec![SecCard::down("P-165".into())];
        game.players[1].battle = vec![
            Instance::new(10, vec!["EX7-030".into()]),
            Instance::new(11, vec!["ST19-Familiar".into()]),
        ];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(&mut engine, &registry, Ok(Action::Pass)),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options.contains(&11))
        );
        answer(&mut engine, &registry, Answer::Iids(vec![11]));
        finish(&mut engine, &registry, true);
        assert_eq!(engine.game().turn, 0);
        let token = engine.game().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|c| c == "BT22-Familiar-Token"))
            .unwrap()
            .iid;
        assert_eq!(engine.game().pending_future_leaves.len(), 1);
        assert_eq!(engine.game().pending_future_leaves[0].iid, token);
        main_phase(&mut engine, &registry);
        input(&mut engine, &registry, Ok(Action::Pass));
        finish(&mut engine, &registry, true);
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .any(|i| i.iid == token)
        );
        main_phase(&mut engine, &registry);
        input(&mut engine, &registry, Ok(Action::Pass));
        finish(&mut engine, &registry, true);
        assert!(
            !engine.game().players[0]
                .battle
                .iter()
                .any(|i| i.iid == token)
        );
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == "P-165"))
        );
    }

    #[test]
    fn q5756_prevented_token_delete_repeats_at_every_eligible_opponent_end() {
        static WARD: CardDef = CardDef {
            number: "T536-TOKEN-WARD",
            name: "Token Ward",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Event::WouldLeaveBoard { members } = &ctx.event else {
                            return Ok(Outcome::Nothing);
                        };
                        let targets = members
                            .iter()
                            .filter(|m| {
                                m.facts.as_ref().is_some_and(|f| f.owner == ctx.controller)
                                    && top_card_def(ctx.game, ctx.registry, &m.iid)
                                        .is_some_and(|d| d.is_token())
                            })
                            .map(|m| m.iid.clone())
                            .collect::<Vec<_>>();
                        Ok(if targets.is_empty() {
                            Outcome::Nothing
                        } else {
                            Outcome::replace(Replace::PreventLeaves { targets })
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let (mut game, _) = setup();
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &EVOLUTION, &DRIVER, &WARD]);
        let registry = Registry::new(cards);
        game.players[0]
            .battle
            .push(Instance::new(2, vec![WARD.number.into()]));
        let mut engine = Engine::new(game, &registry);
        play(&mut engine, &registry);
        let token = engine.game().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|c| c == "BT22-Familiar-Token"))
            .unwrap()
            .iid;
        input(&mut engine, &registry, Ok(Action::Pass));
        finish(&mut engine, &registry, true);
        for round in 0..2 {
            main_phase(&mut engine, &registry);
            input(&mut engine, &registry, Ok(Action::Pass));
            finish(&mut engine, &registry, false);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == token)
            );
            let step = engine.completed_steps().first().unwrap();
            assert_eq!(step.events.iter().filter(|event|matches!(event,crate::ClientEvent::EffectActivated {source,..} if source.card.as_deref()==Some(WARD.number))).count(),1);
            if round == 0 {
                main_phase(&mut engine, &registry);
                input(&mut engine, &registry, Ok(Action::Pass));
                finish(&mut engine, &registry, true);
            }
        }
    }
    #[test]
    fn actual_digivolution_creates_and_reserves_its_real_familiar_token() {
        let (mut game, registry) = setup();
        game.ensure_next_iid(100);
        game.players[0].battle = vec![Instance::new(1, vec!["ST3-04".into()])];
        game.players[0].hand = vec!["P-165".into()];
        let mut engine = Engine::new(game, &registry);
        input(
            &mut engine,
            &registry,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        );
        finish(&mut engine, &registry, true);
        assert_eq!(
            engine.game().players[0].battle[0].stack(),
            vec!["ST3-04".to_owned(), "P-165".to_owned()]
        );
        let token = engine.game().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|c| c == "BT22-Familiar-Token"))
            .unwrap()
            .iid;
        assert_eq!(engine.game().pending_future_leaves.len(), 1);
        assert_eq!(engine.game().pending_future_leaves[0].iid, token);
        assert!(engine.game().pending_future_leaves[0].repeat);
        assert_eq!(engine.game().memory, 8);
        assert_eq!(engine.game().players[0].hand.len(), 1);
        assert!(engine.completed_steps().iter().flat_map(|step|step.events.iter()).any(|event|matches!(event,crate::ClientEvent::EffectActivated {effect_ref,timing,..} if effect_ref.as_ref().is_some_and(|r|r.card=="P-165"&&r.id=="main-1")&&*timing==Some(EffectTiming::OnDigivolve))));
    }
}
