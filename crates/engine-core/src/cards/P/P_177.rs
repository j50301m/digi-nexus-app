//! P-177 Gigimon / ギギモン — digi-egg; purple; play cost None.
//! Level: 2; DP: None; Form: In-Training; Attribute: None; Traits: レッサー型.
//! Digivolve: [].
//! Effect (en): none
//! Effect (ja): none
//! Inherited (en): [On Deletion] You may return 1 card with [Growlmon] or [Gallantmon] in its name from your trash to the hand.
//! Inherited (ja): 【消滅時】自分のトラッシュから、名称に「グラウモン」/「デュークモン」を含むカード1枚を手札に戻せる。
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_177 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_177::*;

fn recover(ctx: &Ctx) -> RunResult {
    let cands = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::GROWLMON.matches(&d) || query::GALLANTMON.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect::<Vec<_>>();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(&i) = ctx
        .pick_from_cards_prompt(
            cands.iter().map(|(_, c)| c.clone()).collect(),
            0,
            1,
            &RETURN,
        )?
        .first()
        .and_then(|i| cands.get(*i).map(|(i, _)| i))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: ctx.controller,
        zone: CardZone::Trash,
        indices: vec![i],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-177",
    name: "ギギモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may return 1 card with [Growlmon] or [Gallantmon] in its name from your trash to the hand.",
            "【消滅時】自分のトラッシュから、名称に「グラウモン」/「デュークモン」を含むカード1枚を手札に戻せる。",
            "【消滅時】從我方廢卡區中，可將1張名稱包含「古拉獸」/「紅蓮騎士獸」的卡片放回手牌。",
            "【消灭时】可以从我方的废弃区中，将1张名称中包含“古拉兽”/“公爵兽”的卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| recover(ctx),
        },
    )],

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

    #[test]
    fn actual_battle_deletion_can_recover_matching_departed_top() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle = vec![Instance::new(1, vec!["P-177".into(), "BT21-068".into()])];
        g.players[1].battle[0] = Instance::new(10, vec![SOURCE.number.into()]).with_suspended(true);
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTarget::Digimon(10),
            }),
        );
        finish(&mut e, &r, false);
        assert!(e.game().players[0].hand.iter().any(|c| c == "BT21-068"));
    }
    #[test]
    fn may_decline_and_nonmatching_trash_stays() {
        let (mut g, r) = setup();
        g.players[0].hand.clear();
        g.players[0].battle = vec![Instance::new(1, vec!["P-177".into(), "BT21-068".into()])];
        g.players[0].trash = vec!["BT1-010".into()];
        g.players[1].battle[0] = Instance::new(10, vec![SOURCE.number.into()]).with_suspended(true);
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTarget::Digimon(10),
            }),
        );
        finish(&mut e, &r, true);
        assert!(e.game().players[0].hand.is_empty());
    }
    fn gigimon_first<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        let DecisionKind::ChoosePendingEffect { options } =
            engine.decision().unwrap().kind.selection_kind()
        else {
            panic!("real simultaneous inherited deletion effects");
        };
        let index = options
            .iter()
            .position(|p| p.inherited_from.as_deref() == Some("P-177"))
            .unwrap();
        assert_eq!(
            answer(engine, registry, Answer::Number(index as i32)),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseCards { options, .. } =
            engine.decision().unwrap().kind.selection_kind()
        else {
            panic!("real optional trash recovery");
        };
        let index = options.iter().position(|p| p == "BT21-068").unwrap();
        answer(engine, registry, Answer::Indices(vec![index]));
        finish(engine, registry, false);
    }
    #[test]
    fn q5758_returning_departed_top_cancels_other_pending_inherited_effect() {
        let (mut game, registry) = setup();
        game.memory = 5;
        game.players[0].hand.clear();
        game.players[0].battle = vec![Instance::new(
            1,
            vec!["P-177".into(), "BT21-064".into(), "BT21-068".into()],
        )];
        game.players[1].battle =
            vec![Instance::new(10, vec![SOURCE.number.into()]).with_suspended(true)];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTarget::Digimon(10)
                })
            ),
            StepResult::AwaitDecision
        );
        gigimon_first(&mut engine, &registry);
        assert!(
            engine.game().players[0]
                .hand
                .iter()
                .any(|c| c == "BT21-068")
        );
        assert_eq!(engine.game().memory, 5);
    }
    #[test]
    fn q5759_returning_departed_under_card_keeps_top_anchored_effect() {
        let (mut game, registry) = setup();
        game.memory = 5;
        game.players[0].hand.clear();
        game.players[0].battle = vec![Instance::new(
            1,
            vec!["P-177".into(), "BT21-068".into(), "BT21-076".into()],
        )];
        game.players[1].battle =
            vec![Instance::new(10, vec![SOURCE.number.into()]).with_suspended(true)];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTarget::Digimon(10)
                })
            ),
            StepResult::AwaitDecision
        );
        gigimon_first(&mut engine, &registry);
        assert!(
            engine.game().players[0]
                .hand
                .iter()
                .any(|c| c == "BT21-068")
        );
        assert_eq!(engine.game().memory, 6);
    }
}
