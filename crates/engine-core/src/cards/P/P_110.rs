//! P-110 Shadramon（シェイドラモン） — digimon / red/purple / play 5.
//! Level: 4; DP: 5000; Form: Armor Form; Attribute: Free; Traits: 昆虫型.
//! Digivolve: [{"colors": ["red", "purple"], "cost": 3, "level": 3}].
//! Effect (en): [Special Digivolution Condition] [Digivolve][Wormmon]: Cost 2
//! Effect (en): [When Digivolving] You may play 1 [Veemon] or [Wormmon] from your trash suspended without paying the cost.
//! Effect (ja): [特殊進化] 〔進化〕「ワームモン」:コスト2
//! Effect (ja): 【進化時】自分のトラッシュから、「ブイモン」/「ワームモン」1枚をコストを支払わずにレスト状態で登場できる。
//! Inherited (en): [On Deletion] You may play 1 [Veemon] or [Wormmon] from your hand suspended without paying the cost.
//! Inherited (ja): 【消滅時】自分の手札から、「ブイモン」/「ワームモン」1枚をコストを支払わずにレスト状態で登場できる。
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_110 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_110::*;
fn named(d: LiveCard<'_>, veemon: &NameRef, wormmon: &NameRef) -> bool {
    d.is_digimon_card() && (d.matches_name(veemon) || d.matches_name(wormmon))
}
fn play(ctx: &ActivationCtx, zone: Zone, prompt: &PromptRef) -> RunResult {
    let Some(mut op) = pick_free_play_from_zones_gated(
        ctx,
        &[zone],
        |d| {
            let (veemon, wormmon) = if zone == Zone::Hand {
                (&query::HAND_VEEMON, &query::HAND_WORMMON)
            } else {
                (&query::VEEMON, &query::WORMMON)
            };
            named(d, veemon, wormmon)
        },
        prompt,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    if let Op::PlayCardFromZone {
        enters_suspended, ..
    } = &mut op
    {
        *enters_suspended = true;
    }
    Ok(Outcome::Sequence(vec![op]))
}
pub static CARD: CardDef = CardDef {
    number: "P-110",
    name: "シェイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Armor,
    attribute: Attribute::Free,
    traits: &[TypeTrait::INSECTOID],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ワームモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 [Veemon] or [Wormmon] from your trash suspended without paying the cost.",
                "【進化時】自分のトラッシュから、「ブイモン」/「ワームモン」1枚をコストを支払わずにレスト状態で登場できる。",
                "【進化時】從我方廢卡區中，1張「V仔獸」/「蟲蟲獸」不需耗費消耗值即可以休息狀態登場。",
                "【进化时】可以从我方的废弃区中，不支付费用以休息状态登场1张“V仔兽”/“虫虫兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Veemon] or [Wormmon] from your hand suspended without paying the cost.",
                "【消滅時】自分の手札から、「ブイモン」/「ワームモン」1枚をコストを支払わずにレスト状態で登場できる。",
                "【消滅時】從我方手牌中，1張「V仔獸」/「蟲蟲獸」不需耗費消耗值即可以休息狀態登場。",
                "【消灭时】可以从我方的手牌中，不支付费用以休息状态登场1张“V仔兽”/“虫虫兽”。",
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
                run: |ctx| play(ctx, Zone::Trash, &PLAY_TRASH),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play(ctx, Zone::Hand, &PLAY_HAND),
            },
        ),
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T535-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T535-SOURCE",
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
        level: CardNumber::new(5),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T535-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WORM: CardDef = CardDef {
        number: "T535-WORM",
        name: "ワームモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VEE: CardDef = CardDef {
        number: "T535-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FILL, &SOURCE, &TAMER, &WORM, &VEE])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn compare_run(left: &Engine<'_>, right: &Engine<'_>, r: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.decision(), right.decision());
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(right.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                left.event_log().project(EventViewer::Seat(seat)),
                right.event_log().project(EventViewer::Seat(seat))
            );
            let l: Vec<_> = left
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            let r: Vec<_> = right
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            assert_eq!(l, r);
        }
    }
    fn assert_projection(e: &Engine<'_>, r: &Registry) {
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        assert_eq!(e.decision(), restored.decision());
        if e.decision().is_some() {
            assert_eq!(
                serde_json::to_value(e.events()).unwrap(),
                serde_json::to_value(restored.events()).unwrap()
            );
        } else {
            assert!(restored.events().is_empty());
        }
        for seat in 0..2 {
            if e.decision().is_some() {
                assert_eq!(
                    e.event_log().project(EventViewer::Seat(seat)),
                    restored.event_log().project(EventViewer::Seat(seat))
                );
            }
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.game(), seat, r).unwrap())
                    .unwrap()
            );
        }
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert_projection(e, r);
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        compare_run(e, &restored, r);
        assert_projection(e, r);
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let k = e.decision().unwrap().kind.clone();
            let raw = match k.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&k),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
        // Compare the completed action before checking an idle restore's intentionally empty feed.
        assert_projection(e, r);
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) -> StepResult {
        assert!(
            crate::legal_actions(e.committed(), r).unwrap().contains(&a),
            "{a:?}"
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut twin = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.act(a.clone());
        assert_eq!(twin.act(a), result);
        compare_run(e, &twin, r);
        result
    }
    fn present(g: &Game, n: &str) -> bool {
        g.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|s| s == n))
    }

    #[test]
    fn wormmon_named_line_pays_two_and_trash_play_is_free_and_suspended() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[WORM.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![FILL.number.into(), VEE.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().memory, 8);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.suspended && i.stack_top().is_some_and(|s| s == VEE.number))
        );
        assert_eq!(e.committed().players[0].trash, vec![FILL.number]);
    }
    #[test]
    fn wrong_name_or_declined_play_does_not_leave_trash() {
        let r = registry();
        for candidate in [FILL.number, VEE.number] {
            let mut g = base();
            g.players[0].battle = vec![inst(1, &[WORM.number])];
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].trash = vec![candidate.into()];
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            let step = if step == StepResult::AwaitDecision {
                answer(&mut e, &r, Answer::Optional(None))
            } else {
                step
            };
            finish(&mut e, &r, step);
            assert_eq!(e.committed().players[0].trash, vec![candidate]);
            assert_eq!(e.committed().memory, 8);
        }
    }
    #[test]
    fn inherited_deletion_plays_named_hand_card_suspended_after_source_leaves() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number, FILL.number])];
        g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
        g.players[0].hand = vec![WORM.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
        );
        finish(&mut e, &r, step);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.suspended && i.stack_top().is_some_and(|s| s == WORM.number))
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|n| n == CARD.number)
        );
        assert_eq!(e.committed().memory, 10);
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-110");
        assert_eq!(CARD.name, "シェイドラモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Red, Color::Purple]);
        assert_eq!(CARD.play_cost, CardNumber::new(5));
        assert_eq!(CARD.level, CardNumber::new(4));
        assert_eq!(CARD.dp, CardNumber::new(5000));
        assert_eq!(CARD.form.as_trait(), Form::Armor.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Free.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::INSECTOID]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(3) && r.cost == 3)
        );
        assert_eq!(CARD.effect_texts.len(), 2);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert_eq!(b.registrations, &[0]);
        assert!(b.passive.is_empty());
        let b = CARD
            .effect_texts
            .iter()
            .find(|b| b.id == "inherited-1")
            .unwrap();
        assert_eq!(b.registrations, &[1]);
        assert!(b.passive.is_empty());
    }
    #[test]
    fn inherited_only_reads_hand_and_top_shadramon_has_no_deletion_inheritance() {
        let r = registry();
        for inherited in [true, false] {
            let mut g = base();
            g.players[0].battle = vec![if inherited {
                inst(1, &[CARD.number, FILL.number])
            } else {
                inst(1, &[CARD.number])
            }];
            g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
            g.players[0].trash = vec![VEE.number.into()];
            let mut e = Engine::new(g, &r);
            let step = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(2),
                },
            );
            finish(&mut e, &r, step);
            assert!(!present(e.committed(), VEE.number));
            assert!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|n| n == VEE.number)
            );
            assert_eq!(e.committed().memory, 10);
        }
    }
}
