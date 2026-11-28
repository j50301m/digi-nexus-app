//! P-168 Yao Qinglan / 姚青嵐 — tamer; blue; play cost 3.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: リベレイター.
//! Digivolve: [].
//! Effect (en): [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.[Your Turn] When effects add digivolution cards to any of your Digimon with [Aqua] or [Sea Animal] in any of their traits, by suspending this Tamer, one of those Digimon may digivolve into a Digimon card with [Aqua] or [Sea Animal] in any of its traits in the hand with the digivolution cost reduced by 1.
//! Effect (ja): 【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。【自分のターン】特徴に「水棲」を含む自分のデジモンの進化元が効果で増えたとき、このテイマーをレストさせることで、そのデジモンを手札の特徴に「水棲」を含むデジモンカードに支払う進化コスト-1で進化できる。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): [Security] Play this card without paying the cost.
//! Security (ja): 【セキュリティ】このカードをコストを支払わずに登場させる。

use crate::card_query::catalog::p_168 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_168::*;

fn memory(ctx: &Ctx) -> RunResult {
    Ok(if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    })
}
fn live_host(ctx: &Ctx) -> Option<Iid> {
    let Event::UnderPlaced { host, .. } = &ctx.event else {
        return None;
    };
    ctx.all_digimons(Filter::your_digimon())
        .contains(host)
        .then(|| host.clone())
}
fn aqua_placement(ctx: &Ctx) -> bool {
    // The Aqua trait qualifies the event, not later processing (§15-8-3-8).
    live_host(ctx).is_some_and(|host| {
        top_card_def(ctx.game, ctx.registry, &host).is_some_and(|card| query::HOST.matches(&card))
    })
}
static EVOLUTION: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(host) = live_host(ctx) else {
            return Ok(Outcome::Nothing);
        };
        let payment = Payment::PrintedCost { discount: 1 };
        let mode = crate::effect_evolution::catalog::p_168::RESPECT.mode();
        let candidates = ctx
            .effect_digivolve_candidates(
                &host,
                CardZone::Hand,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| d.is_digimon_card() && (query::AQUA.matches(&d)),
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
            .pick_from_cards_prompt(cards, 0, 1, &EVOLVE)?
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
    number: "P-168",
    name: "姚青嵐",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[Your Turn] When effects add digivolution cards to any of your Digimon with [Aqua] or [Sea Animal] in any of their traits, by suspending this Tamer, one of those Digimon may digivolve into a Digimon card with [Aqua] or [Sea Animal] in any of its traits in the hand with the digivolution cost reduced by 1.",
                "【自分のターン】特徴に「水棲」を含む自分のデジモンの進化元が効果で増えたとき、このテイマーをレストさせることで、そのデジモンを手札の特徴に「水棲」を含むデジモンカードに支払う進化コスト-1で進化できる。",
                "【我方回合】我方含有「水棲」特徵的數碼寶貝的進化元因效果而增加時，使此馴獸師休息，該數碼寶貝可以耗費進化消耗值-1進化成手牌中含有「水棲」特徵的數碼寶貝卡。",
                "【我方的回合】当我方特征中包含“水栖”的数码宝贝进化源因效果而增加时，可将此驯兽师转换为休息状态，并可以将该数码宝贝以需支付的进化费用-1进化成手牌中的特征中包含“水栖”的数码宝贝卡牌。",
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
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| memory(ctx),
            },
        ),
        Effect::staged(
            When::AnyUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(aqua_placement)),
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

    #[test]
    fn real_shellmon_placement_triggers_evolution_of_that_subject() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![Instance::new(1, vec!["P-168".into()])];
        g.players[0].hand = vec!["P-164".into(), MATCH.number.into(), EVOLUTION.number.into()];
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert!(e.game().players[0].battle[0].suspended);
        assert_eq!(
            e.game().players[0].battle[1].stack_top().unwrap(),
            EVOLUTION.number
        );
        assert_eq!(e.game().memory, 4);
    }
    #[test]
    fn resting_tamer_cannot_pay_and_keeps_evolution_in_hand() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![Instance::new(1, vec!["P-168".into()]).with_suspended(true)];
        g.players[0].hand = vec!["P-164".into(), MATCH.number.into(), EVOLUTION.number.into()];
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert_eq!(e.game().players[0].battle[1].stack_top().unwrap(), "P-164");
        assert!(
            e.game().players[0]
                .hand
                .iter()
                .any(|c| c == EVOLUTION.number)
        );
    }
    #[test]
    fn start_main_has_actual_opponent_digimon_condition() {
        for opponent in [false, true] {
            let (mut g, r) = setup();
            g.phase = Phase::Breeding;
            g.memory = 5;
            g.players[0].battle = vec![Instance::new(1, vec!["P-168".into()])];
            if !opponent {
                g.players[1].battle.clear();
            }
            let mut e = Engine::new(g, &r);
            input(&mut e, &r, Ok(Action::AdvancePhase));
            finish(&mut e, &r, true);
            assert_eq!(e.game().memory, 5 + i32::from(opponent));
        }
    }
    #[test]
    fn an_aqua_placement_trigger_still_pays_after_an_earlier_delay_changes_the_host_to_sky_dragon()
    {
        let registry = Registry::new(crate::cards::all_cards());
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 10;
        game.next_iid = 100;
        game.players[0].battle = vec![
            Instance::new(1, vec!["P-164".into()]),
            Instance::new(2, vec!["P-168".into()]),
            Instance::new(3, vec!["BT1-085".into()]),
        ];
        game.players[0].hand = vec![
            "BT21-090".into(),
            "BT22-021".into(),
            "BT22-018".into(),
            "BT21-022".into(),
        ];
        game.players[1].hand = vec!["BT18-078".into()];
        for side in &mut game.players {
            side.deck = vec!["ST1-03".into(); 20];
            side.security = vec![SecCard::down("ST1-03".into()); 6];
        }
        let mut engine = Engine::new(game, &registry);
        let mut step = input(
            &mut engine,
            &registry,
            Ok(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
        );
        while let Some(decision) = engine.decision().cloned() {
            let DecisionKind::OrderCards { selected, .. } = decision.kind.selection_kind() else {
                panic!("no Gammamon card is in this placement deck: {decision:?}");
            };
            step = answer(&mut engine, &registry, Answer::Indices(selected.clone()));
        }
        assert_eq!(step, StepResult::Idle);
        let option = engine.committed().players[0]
            .battle
            .iter()
            .find(|instance| instance.stack_top().is_some_and(|card| card == "BT21-090"))
            .unwrap();
        assert_eq!(option.entered_turn, 2);
        assert_eq!(
            input(&mut engine, &registry, Ok(Action::Pass)),
            StepResult::Idle
        );
        assert_eq!(engine.committed().turn, 1);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand { player: 1, idx: 0 })
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision().unwrap().chooser, 1);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Number(0)),
            StepResult::Idle
        );
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(engine.committed().turn_count, 4);
        assert_eq!(
            crate::effective_colors(engine.committed(), &registry, 1),
            vec![Color::Red]
        );
        assert!(query::HOST.matches(&LiveCard::loose(registry.get("P-164").unwrap())));
        assert!(!query::HOST.matches(&LiveCard::loose(registry.get("BT21-022").unwrap())));
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand { player: 0, idx: 0 })
            ),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap();
        assert_eq!(decision.chooser, 0);
        let DecisionKind::ChooseGrouped {
            options, locations, ..
        } = decision.kind.selection_kind()
        else {
            panic!("Shellmon places a card and chooses its host: {decision:?}");
        };
        let card = options.iter().position(|card| card == "BT22-018").unwrap();
        let host = locations
            .iter()
            .position(|location| {
                location
                    .as_ref()
                    .is_some_and(|location| location.iid == 1 && location.position.is_none())
            })
            .unwrap();
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![card, host])),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap();
        let DecisionKind::ChoosePendingEffect { options } = decision.kind.selection_kind() else {
            panic!("both placement triggers become pending: {decision:?}");
        };
        assert!(options.iter().any(|option| {
            option
                .effect_ref
                .as_ref()
                .is_some_and(|reference| reference.card == "P-168")
        }));
        let delay = options
            .iter()
            .position(|option| {
                option
                    .effect_ref
                    .as_ref()
                    .is_some_and(|reference| reference.card == "BT21-090")
            })
            .unwrap();
        step = answer(&mut engine, &registry, Answer::Number(delay as i32));
        if step == StepResult::AwaitDecision
            && matches!(
                engine.decision().unwrap().kind.selection_kind(),
                DecisionKind::Confirm | DecisionKind::YesNo
            )
        {
            assert_eq!(
                engine.decision().unwrap().prompt.source.as_deref(),
                Some("BT21-090")
            );
            step = answer(&mut engine, &registry, Answer::Bool(true));
        }
        assert_eq!(step, StepResult::AwaitDecision);
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[1])
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseCards { options, .. } if options == &["BT21-022"])
        );
        step = answer(&mut engine, &registry, Answer::Indices(vec![0]));
        assert_eq!(
            engine.game().players[0]
                .battle
                .iter()
                .find(|instance| instance.iid == 1)
                .unwrap()
                .stack_top()
                .map(String::as_str),
            Some("BT21-022")
        );
        if step == StepResult::AwaitDecision
            && let DecisionKind::ChoosePendingEffect { options } =
                engine.decision().unwrap().kind.selection_kind()
        {
            let yao = options
                .iter()
                .position(|option| {
                    option
                        .effect_ref
                        .as_ref()
                        .is_some_and(|reference| reference.card == "P-168")
                })
                .unwrap();
            step = answer(&mut engine, &registry, Answer::Number(yao as i32));
        }
        if step == StepResult::AwaitDecision {
            assert_eq!(engine.decision().unwrap().chooser, 0);
            assert_eq!(
                engine.decision().unwrap().prompt.source.as_deref(),
                Some("P-168")
            );
            assert!(matches!(
                engine.decision().unwrap().kind.selection_kind(),
                DecisionKind::Confirm | DecisionKind::YesNo
            ));
            step = answer(&mut engine, &registry, Answer::Bool(true));
        }
        assert_eq!(step, StepResult::Idle);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .find(|instance| instance.iid == 2)
                .unwrap()
                .suspended,
            "the trigger was already met while the host was Aqua; its genuine suspension cost remains payable after the host changes traits"
        );
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .all(|instance| instance.stack_top().is_none_or(|card| card != "BT21-090"))
        );
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .find(|instance| instance.iid == 1)
                .unwrap()
                .stack_top()
                .map(String::as_str),
            Some("BT21-022")
        );
    }
    #[test]
    fn actual_security_check_plays_yao_for_the_defender_without_payment() {
        let (mut game, registry) = setup();
        game.ensure_next_iid(100);
        game.turn = 1;
        game.memory = -10;
        game.players[0].hand.clear();
        game.players[0].battle.clear();
        game.players[0].security = vec![SecCard::down("P-168".into())];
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
            "P-168"
        );
        assert!(engine.game().players[0].security.is_empty());
        assert_eq!(engine.game().memory, -10);
        assert!(engine.completed_steps().iter().flat_map(|step|step.events.iter()).any(|event|matches!(event,crate::ClientEvent::EffectActivated {owner,effect_ref,timing,..} if *owner==0&&effect_ref.as_ref().is_some_and(|r|r.card=="P-168"&&r.id=="security-1")&&*timing==Some(EffectTiming::Security))));
    }
}
