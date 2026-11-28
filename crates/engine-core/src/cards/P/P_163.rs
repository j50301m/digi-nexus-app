//! P-163 Dokugumon / ドクグモン — digimon; green; play cost 3.
//! Level: 4; DP: 3000; Form: Champion; Attribute: Virus; Traits: 昆虫型/NSo.
//! Digivolve: [{"colors": ["green"], "cost": 2, "level": 3}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSo] trait: Cost 2
//! Effect (en): [On Play] [On Deletion] Suspend 1 of your opponent's Digimon.
//! Effect (ja): [特殊進化] 〔進化〕特徴に「NSo」を持つLv.3:コスト2
//! Effect (ja): 【登場時】【消滅時】相手のデジモン1体をレストさせる。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_163::*;

fn suspend(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Suspend { iid }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "P-163",
    name: "ドクグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::INSECTOID, TypeTrait::NSO],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            cost: 2,
            level: Some(3),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["NSo"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [On Deletion]",
            "【登場時】【消滅時】",
            "【登場時】【消滅時】",
            "【登场时】【消灭时】",
        )),
        text: PromptText::new(
            "[On Play] [On Deletion] Suspend 1 of your opponent's Digimon.",
            "【登場時】【消滅時】相手のデジモン1体をレストさせる。",
            "【登場時】【消滅時】使對方1隻數碼寶貝休息。",
            "【登场时】【消灭时】将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend(ctx),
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
    fn on_play_may_choose_already_resting_target() {
        let (mut g, r) = setup();
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &r);
        assert_eq!(
            input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 })),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(e.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options==&vec![10])
        );
        assert_eq!(answer(&mut e, &r, Answer::Iids(vec![10])), StepResult::Idle);
        assert!(e.game().players[1].battle[0].suspended);
    }
    #[test]
    fn battle_deletion_suspends_surviving_opponent() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle = vec![Instance::new(1, vec!["P-163".into()])];
        g.players[0].battle[0].played_this_turn = false;
        g.players[1].battle = vec![
            Instance::new(10, vec!["BT1-016".into()]).with_suspended(true),
            Instance::new(11, vec!["ST1-03".into()]),
        ];
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTarget::Digimon(10),
            }),
        );
        let decision = e.decision().expect("actual deletion selection");
        assert_eq!(decision.chooser, 0);
        assert_eq!(decision.prompt.source.as_deref(), Some("P-163"));
        assert!(
            matches!(decision.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &vec![10, 11])
        );
        answer(&mut e, &r, Answer::Iids(vec![11]));
        finish(&mut e, &r, false);
        assert!(e.game().players[0].battle.is_empty());
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }
    #[test]
    fn empty_opponent_still_pays_only_play_cost() {
        let (mut g, r) = setup();
        g.players[1].battle.clear();
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert_eq!(e.game().memory, 7);
    }
}
