//! P-175 Hina Kurihara / 栗原ヒナ — tamer; white; play cost 4.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: .
//! Digivolve: [].
//! Effect (en): [Start of Your Turn] If you have 2 or less memory, set it to 3.[Your Turn] When any of your Digimon with the [Rock Dragon] or [Machine Dragon] trait are played, by suspending this Tamer, 1 of your level 4 or higher Digimon may digivolve into a Digimon card with the [Rock Dragon], [Earth Dragon], [Machine Dragon] or [Sky Dragon] trait in the hand with the digivolution cost reduced by 2.
//! Effect (ja): 【自分のターン開始時】メモリーが2以下なら、3にする。【自分のターン】特徴に「岩竜型」/「機竜型」を持つ自分のデジモンが登場したとき、このテイマーをレストさせることで、Lv.4以上の自分のデジモン1体を手札の特徴に「岩竜型」/「地竜型」/「機竜型」/「天竜型」を持つデジモンカードに支払う進化コスト-2で進化できる。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): [Security] Play this card without paying the cost.
//! Security (ja): 【セキュリティ】このカードをコストを支払わずに登場させる。

use crate::card_query::catalog::p_175 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_175::*;

fn reset_memory(ctx: &Ctx) -> RunResult {
    Ok(if ctx.memory_for(ctx.controller) <= 2 {
        Outcome::Sequence(vec![Op::SetMemory {
            player: ctx.controller,
            value: 3,
        }])
    } else {
        Outcome::Nothing
    })
}
fn targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().min_level(4))
        .into_iter()
        .filter(|host| {
            let mode = crate::effect_evolution::catalog::p_175::RESPECT.mode();
            ctx.effect_digivolve_candidates(
                host,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| {
                    d.is_digimon_card()
                        && (query::ROCK.matches(&d)
                            || query::EARTH.matches(&d)
                            || query::MACHINE.matches(&d)
                            || query::SKY.matches(&d))
                },
            )
            .into_iter()
            .any(|i| {
                ctx.printed_hand_digivolution_payment_allows(
                    host,
                    i,
                    &Payment::PrintedCost { discount: 2 },
                )
            })
        })
        .collect()
}
fn trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|m| {
        m.receipt().player == ctx.controller
            && m.receipt().facts.as_ref().is_some_and(|facts| {
                facts.matches_trait(&query::PLAY_ROCK) || facts.matches_trait(&query::PLAY_MACHINE)
            })
    })
}
static EVOLUTION: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let hosts = targets(ctx);
        if hosts.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let selected = ctx
            .pick_from_iids_prompt(hosts, 0, 1, &HOST)?
            .first()
            .cloned();
        let Some(host) = selected else {
            return Ok(Outcome::Nothing);
        };
        let payment = Payment::PrintedCost { discount: 2 };
        let mode = crate::effect_evolution::catalog::p_175::RESPECT.mode();
        let candidates = ctx
            .effect_digivolve_candidates(
                &host,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| {
                    d.is_digimon_card()
                        && (query::ROCK.matches(&d)
                            || query::EARTH.matches(&d)
                            || query::MACHINE.matches(&d)
                            || query::SKY.matches(&d))
                },
            )
            .into_iter()
            .filter(|&i| ctx.printed_hand_digivolution_payment_allows(&host, i, &payment))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let cards = candidates
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
            .first()
            .and_then(|i| candidates.get(*i))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index: index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-175",
    name: "栗原ヒナ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon with the [Rock Dragon] or [Machine Dragon] trait are played, by suspending this Tamer, 1 of your level 4 or higher Digimon may digivolve into a Digimon card with the [Rock Dragon], [Earth Dragon], [Machine Dragon] or [Sky Dragon] trait in the hand with the digivolution cost reduced by 2.",
                "【自分のターン】特徴に「岩竜型」/「機竜型」を持つ自分のデジモンが登場したとき、このテイマーをレストさせることで、Lv.4以上の自分のデジモン1体を手札の特徴に「岩竜型」/「地竜型」/「機竜型」/「天竜型」を持つデジモンカードに支払う進化コスト-2で進化できる。",
                "【我方回合】我方擁有「岩龍型」/「機龍型」特徵的數碼寶貝登場時，使此馴獸師休息，我方1隻Lv.4以上的數碼寶貝可以耗費進化消耗值-2進化成手牌中擁有「岩龍型」/「地龍型」/「機龍型」/「天龍型」特徵的數碼寶貝卡。",
                "【我方的回合】当我方拥有“岩龙型”/“机龙型”特征的数码宝贝登场时，可将此驯兽师转换为休息状态，并可以将我方1只Lv.4或更高等级的数码宝贝以需支付的进化费用-2进化成手牌中拥有“岩龙型”/“地龙型”/“机龙型”/“天龙型”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reset_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(trigger)),
                stages: &EVOLUTION,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],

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
        level: CardNumber::new(4),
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

    #[test]
    fn real_rock_dragon_play_pays_suspend_and_evolves_level_four_host() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec!["P-175".into()]),
            Instance::new(2, vec!["P-164".into()]),
        ];
        g.players[0].hand = vec![SOURCE.number.into(), EVOLUTION.number.into()];
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert!(e.game().players[0].battle[0].suspended);
        assert_eq!(
            e.game().players[0].battle[1].stack_top().unwrap(),
            EVOLUTION.number
        );
        assert_eq!(e.game().memory, 2);
    }
    #[test]
    fn unqualified_play_does_not_suspend_tamer() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![Instance::new(1, vec!["P-175".into()])];
        g.players[0].hand = vec!["BT1-010".into()];
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert!(!e.game().players[0].battle[0].suspended);
    }
    #[test]
    fn turn_start_sets_three_and_security_plays_free() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.memory = 3;
        g.players[0].hand.clear();
        g.players[0].battle = vec![Instance::new(1, vec!["P-175".into()])];
        g.players[1].battle.clear();
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::Pass));
        finish(&mut e, &r, true);
        assert_eq!(e.game().memory, 3);
    }
    #[test]
    fn paid_evolution_host_pool_excludes_incompatible_level_four_host() {
        let (mut game, registry) = setup();
        game.players[0].battle = vec![
            Instance::new(1, vec!["P-175".into()]),
            Instance::new(2, vec!["BT1-016".into()]),
        ];
        game.players[0].hand = vec![SOURCE.number.into(), EVOLUTION.number.into()];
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
            answer(&mut engine, &registry, Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options==&vec![20])
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![20])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert_eq!(
            engine.game().players[0].battle[2].stack_top().unwrap(),
            EVOLUTION.number
        );
        assert_eq!(
            engine.game().players[0].battle[1].stack_top().unwrap(),
            "BT1-016"
        );
    }
    fn resolve_named_hina<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        hina: crate::Iid,
        host: crate::Iid,
        card: &str,
    ) {
        for _ in 0..16 {
            if engine.game().players[0]
                .battle
                .iter()
                .any(|i| i.iid == host && i.stack_top().is_some_and(|c| c == card))
            {
                return;
            }
            let decision = engine
                .decision()
                .cloned()
                .expect("the already-triggered Hina still asks its legal benefit");
            let response = match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    let index = options
                        .iter()
                        .position(|p| p.iid == Some(hina) && p.card == "P-175")
                        .expect("choose the designated Hina source explicitly");
                    Answer::Number(index as i32)
                }
                DecisionKind::YesNo => Answer::Bool(true),
                DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&host));
                    Answer::Iids(vec![host])
                }
                DecisionKind::ChooseCards { options, .. } => {
                    let index = options
                        .iter()
                        .position(|c| c == card)
                        .expect("a current printed evolution candidate");
                    Answer::Indices(vec![index])
                }
                other => panic!("unexpected Hina evolution pause: {other:?}"),
            };
            answer(engine, registry, response);
        }
        panic!("the named Hina did not complete its actual evolution");
    }
    #[test]
    fn two_hina_keep_the_original_machine_dragon_play_trigger_after_sky_evolution() {
        let (mut game, registry) = setup();
        game.manual_breeding_skip = true;
        game.players[0].battle = vec![
            Instance::new(1, vec!["P-175".into()]),
            Instance::new(2, vec!["P-175".into()]),
            Instance::new(3, vec!["EX3-007".into()]),
        ];
        game.players[0].hand = vec!["EX3-052".into(), "EX3-053".into(), "EX3-011".into()];
        game.players[1].battle.clear();
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand { player: 0, idx: 0 })
            ),
            StepResult::AwaitDecision
        );
        let played = engine.game().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|c| c == "EX3-052"))
            .unwrap()
            .iid;
        resolve_named_hina(&mut engine, &registry, 1, played, "EX3-053");
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        resolve_named_hina(&mut engine, &registry, 2, 3, "EX3-011");
        finish(&mut engine, &registry, true);
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert_eq!(
            engine.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .stack_top()
                .unwrap(),
            "EX3-011"
        );
        assert_eq!(
            engine.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == played)
                .unwrap()
                .stack_top()
                .unwrap(),
            "EX3-053"
        );
    }
    #[test]
    fn real_own_start_from_one_or_two_memory_sets_three() {
        for memory in [1, 2] {
            let (mut game, registry) = setup();
            game.ensure_next_iid(100);
            game.phase = Phase::Unsuspend;
            game.memory = memory;
            game.players[0].hand.clear();
            game.players[0].battle =
                vec![Instance::new(1, vec!["P-175".into()]).with_suspended(true)];
            let mut engine = Engine::new(game, &registry);
            input(&mut engine, &registry, Ok(Action::AdvancePhase));
            finish(&mut engine, &registry, true);
            assert_eq!(engine.game().memory, 3);
            assert!(!engine.game().players[0].battle[0].suspended);
            assert!(engine.completed_steps().iter().flat_map(|step|step.events.iter()).any(|event|matches!(event,crate::ClientEvent::EffectActivated {owner,effect_ref,timing,..} if *owner==0&&effect_ref.as_ref().is_some_and(|r|r.card=="P-175"&&r.id=="main-1")&&*timing==Some(EffectTiming::StartOfYourTurn))));
        }
    }
    #[test]
    fn real_security_check_plays_hina_for_the_defender_without_payment() {
        let (mut game, registry) = setup();
        game.ensure_next_iid(100);
        game.turn = 1;
        game.memory = -10;
        game.players[0].hand.clear();
        game.players[0].battle.clear();
        game.players[0].security = vec![SecCard::down("P-175".into())];
        game.players[1].battle = vec![Instance::new(10, vec!["ST1-03".into()])];
        let mut engine = Engine::new(game, &registry);
        input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 10,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(&mut engine, &registry, true);
        assert_eq!(engine.game().players[0].battle.len(), 1);
        assert_eq!(
            engine.game().players[0].battle[0].stack_top().unwrap(),
            "P-175"
        );
        assert!(engine.game().players[0].security.is_empty());
        assert_eq!(engine.game().memory, -10);
        assert!(engine.completed_steps().iter().flat_map(|step|step.events.iter()).any(|event|matches!(event,crate::ClientEvent::EffectActivated {owner,effect_ref,timing,..} if *owner==0&&effect_ref.as_ref().is_some_and(|r|r.card=="P-175"&&r.id=="security-1")&&*timing==Some(EffectTiming::Security))));
    }
}
