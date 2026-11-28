//! P-162 Coelamon / シーラモン — digimon; black; play cost 4.
//! Level: 4; DP: 4000; Form: Champion; Attribute: Data; Traits: 古代魚型/DS.
//! Digivolve: [{"colors": ["black"], "cost": 2, "level": 3}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[DS] trait: Cost 2
//! Effect (en): [On Play] [When Digivolving] Until the end of your opponent’s turn, their effects can’t reduce the DP of 1 of your [DS] trait Digimon or affect it with ＜De-Digivolve＞ effects.
//! Effect (ja): [特殊進化] 〔進化〕特徴に「DS」を持つLv.3:コスト2
//! Effect (ja): 【登場時】【進化時】相手のターン終了まで、特徴に「DS」を持つ自分のデジモン1体は相手の効果でDPをマイナスされず、≪退化≫の効果を受けない。
//! Inherited (en): ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! Inherited (ja): ≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_162 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_162::*;

fn protect(ctx: &Ctx) -> RunResult {
    let candidates = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i).is_some_and(|card| query::DS.matches(&card))
        })
        .collect();
    let Some(iid) = ctx
        .pick_from_iids_prompt(candidates, 1, 1, &PROTECT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantImmunity {
            targets: vec![iid.clone()],
            immunity: Immunity::DpReductionByOpponentEffects,
            duration: until_their_turn_end(ctx),
        },
        Op::GrantImmunity {
            targets: vec![iid],
            immunity: Immunity::DeDigivolve,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "P-162",
    name: "シーラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::ANCIENT_FISH, TypeTrait::DS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            cost: 2,
            level: Some(3),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["DS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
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
                "[On Play] [When Digivolving] Until the end of your opponent’s turn, 1 of your [DS] trait Digimon can't have its DP reduced by your opponent's effects and isn't affected by ＜De-Digivolve＞ effects.",
                "【登場時】【進化時】相手のターン終了まで、特徴に「DS」を持つ自分のデジモン1体は相手の効果でDPをマイナスされず、≪退化≫の効果を受けない。",
                "【登場時】【進化時】在對方回合結束前，我方1隻擁有「DS」特徵的數碼寶貝不會因對方的效果減少DP值，也不受《退化》的效果影響。",
                "【登场时】【进化时】直到对方的回合结束为止，我方1只拥有“DS”特征的数码宝贝不会因对方的效果而减少DP，不受到《退化》效果影响。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Blocker＞ (This Digimon can block in the blocker timing.)",
                "≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）",
                "《格擋》（此數碼寶貝在格擋時間可以進行格擋）",
                "《阻挡者》（此数码宝贝在阻挡时点中可以进行阻挡）",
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
                run: |ctx| protect(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| protect(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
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
    fn evolve<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        input(
            engine,
            registry,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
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
    fn on_play_targets_only_ds_and_inherited_blocker_is_live() {
        let (mut g, r) = setup();
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["P-162".into()]));
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert!(
            crate::collect_modifiers(e.game(), &r, 2)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
        );
        assert!(
            crate::collect_modifiers(e.game(), &r, 2)
                .contains(&Modifier::Immune(Immunity::DeDigivolve))
        );
        assert!(
            !crate::collect_modifiers(e.game(), &r, 1)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
        );
        assert!(
            !crate::collect_modifiers(e.game(), &r, 10)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
        );
        let mut g = e.game().clone();
        g.players[0].battle = vec![Instance::new(1, vec!["P-162".into(), SOURCE.number.into()])];
        assert!(crate::has_keyword(&g, &r, 1, Property::Blocker));
    }
    #[test]
    fn evolving_card_can_protect_itself_and_excludes_other_non_ds() {
        let (g, r) = setup();
        let mut e = Engine::new(g, &r);
        evolve(&mut e, &r);
        assert!(
            crate::collect_modifiers(e.game(), &r, 1)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
        );
        assert!(
            !crate::collect_modifiers(e.game(), &r, 10)
                .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
        );
        assert_eq!(e.game().memory, 8);
    }
    #[test]
    fn dp_reduction_is_opponent_scoped_but_de_digivolve_protection_is_not() {
        static OPERATIONS: CardDef = CardDef {
            number: "T536-P162-OPS",
            name: "Operations",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(2),
                                delta: -1000,
                                duration: Duration::ThisTurn,
                            },
                            crate::OpData::DeDigivolve {
                                iid: ctx.game.test_reference(2),
                                max: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let (mut game, _) = setup();
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &EVOLUTION, &DRIVER, &OPERATIONS]);
        let registry = Registry::new(cards);
        game.players[0].battle = vec![
            Instance::new(1, vec![OPERATIONS.number.into()]),
            Instance::new(2, vec![MATCH.number.into(), "P-162".into()]),
        ];
        game.players[1].battle = vec![Instance::new(10, vec![OPERATIONS.number.into()])];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand { player: 0, idx: 0 })
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![2])),
            StepResult::Idle
        );
        assert_eq!(
            input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 1 })),
            StepResult::Idle
        );
        assert_eq!(crate::effective_dp(engine.game(), &registry, 2), 3000);
        assert_eq!(
            engine.game().players[0].battle[1].stack(),
            vec![MATCH.number.to_owned(), "P-162".to_owned()]
        );
        input(&mut engine, &registry, Ok(Action::Pass));
        finish(&mut engine, &registry, true);
        main_phase(&mut engine, &registry);
        assert_eq!(
            input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 10 })),
            StepResult::Idle
        );
        assert_eq!(crate::effective_dp(engine.game(), &registry, 2), 4000);
        assert_eq!(
            engine.game().players[0].battle[1].stack(),
            vec![MATCH.number.to_owned(), "P-162".to_owned()]
        );
        assert!(
            engine
                .completed_steps()
                .iter()
                .flat_map(|step| &step.refusals)
                .count()
                >= 2
        );
    }
    #[test]
    fn inherited_blocker_redirects_a_real_attack_and_without_source_cannot_block() {
        for inherited in [false, true] {
            let (mut game, registry) = setup();
            game.ensure_next_iid(100);
            game.turn = 1;
            game.memory = -10;
            game.players[0].hand.clear();
            game.players[0].battle = vec![Instance::new(
                1,
                if inherited {
                    vec!["P-162".into(), "BT1-019".into()]
                } else {
                    vec!["BT1-019".into()]
                },
            )];
            game.players[1].battle = vec![Instance::new(10, vec!["ST1-11".into()])];
            let mut engine = Engine::new(game, &registry);
            let result = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 10,
                    target: crate::AttackTarget::Player,
                }),
            );
            if inherited {
                assert_eq!(result, StepResult::AwaitDecision);
                let decision = engine.decision().unwrap();
                assert_eq!(decision.chooser, 0);
                assert_eq!(decision.prompt.intent, PickIntent::Block);
                assert!(
                    matches!(decision.kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options==&vec![1])
                );
                answer(&mut engine, &registry, Answer::Iids(vec![1]));
            }
            finish(&mut engine, &registry, true);
            assert_eq!(
                engine.game().players[0].security.len(),
                if inherited { 3 } else { 2 }
            );
            assert_eq!(
                engine.game().players[0].battle.iter().any(|i| i.iid == 1),
                !inherited
            );
            assert_eq!(engine.completed_steps().iter().flat_map(|step|step.events.iter()).filter(|event|matches!(event,crate::ClientEvent::Blocked {attacker,blocker,..} if attacker.iid==Some(10)&&blocker.iid==Some(1))).count(),usize::from(inherited));
            if inherited {
                assert!(engine.game().players[0].trash.iter().any(|c| c == "P-162"));
            }
        }
    }
}
