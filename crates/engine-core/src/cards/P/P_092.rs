//! P-092 Dracomon（ドラコモン） — Digimon, blue/green, play 3.
//! Lv.3, DP 2000, Rookie / Data / 竜型.
//! Digivolve: blue/green Lv.2: Cost 1.
//! Effect: [特殊進化] 〔進化〕「ベビドモン」から0
//! 【自分のターン】自分の「グラウンドラモン」が登場したとき、このデジモンを手札の「ウイングドラモン」に進化条件を無視して進化コスト3で進化できる。
//! Inherited: 【自分のターン】自分の「グラウンドラモン」が登場したとき、このデジモンを手札の「ウイングドラモン」にコストを支払わずに進化できる。
//! Security: none
//! Q4182: The inherited effect does not ignore digivolution requirements.

use crate::cards::prelude::*;

fn groundramon_played(ctx: &Ctx, name: &NameRef) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let p = play.receipt();
        p.player == ctx.controller && p.facts.as_ref().is_some_and(|c| c.matches_name(name))
    })
}
fn evolve(
    ctx: &ActivationCtx,
    mode: &EvolutionRef,
    payment: DigivolvePayment,
    name: &'static NameRef,
    gate: &'static PromptRef,
    pick: &'static PromptRef,
) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let candidates = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &mode.mode(),
        LineScope::PrintedRequirements,
        None,
        &|c| name.matches(&c),
    );
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let requirements = mode.mode();
    ctx.activate_selection(gate, move |ctx| {
        let options = candidates
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(hand_index) = ctx
            .pick_from_cards_prompt(options, 1, 1, pick)?
            .first()
            .and_then(|&i| candidates.get(i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment,
            requirements,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.map_or(Outcome::Nothing, |outcome| outcome))
}

pub static CARD: CardDef = CardDef {
    number: "P-092",
    name: "ドラコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(3),
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ベビドモン"),
            cost: 0,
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play [Groundramon], this Digimon may digivolve into [Wingdramon] in your hand for a digivolution cost of 3, ignoring its digivolution requirements.",
                "【自分のターン】自分の「グラウンドラモン」が登場したとき、このデジモンを手札の「ウイングドラモン」に進化条件を無視して進化コスト3で進化できる。",
                "【我方回合】我方「地龍獸」登場時，此數碼寶貝可無視手牌中「翼龍獸」的進化條件，以進化消耗值3進化。",
                "【我方的回合】当我方的“地龙兽”登场时，可以无视进化条件，支付3费用将此数码宝贝进化成手牌中的“翼龙兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play [Groundramon], this Digimon may digivolve into [Wingdramon] in your hand without paying the cost.",
                "【自分のターン】自分の「グラウンドラモン」が登場したとき、このデジモンを手札の「ウイングドラモン」にコストを支払わずに進化できる。",
                "【我方回合】我方「地龍獸」登場時，此數碼寶貝不需耗費消耗值即可進化成手牌中的「翼龍獸」。",
                "【我方的回合】当我方的“地龙兽”登场时，可以不支付费用将此数码宝贝进化成手牌中的“翼龙兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    groundramon_played(ctx, &crate::card_query::catalog::p_092::GROUND_MAIN)
                })),
                run: |ctx| {
                    evolve(
                        ctx,
                        &crate::effect_evolution::catalog::p_092::IGNORE_ALL,
                        Payment::Specified(3),
                        &crate::card_query::catalog::p_092::WING_MAIN,
                        &crate::decision::prompt::catalog::p_092::EVOLVE_MAIN_GATE,
                        &crate::decision::prompt::catalog::p_092::EVOLVE_PICK,
                    )
                },
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    groundramon_played(ctx, &crate::card_query::catalog::p_092::GROUND_INHERITED)
                })),
                run: |ctx| {
                    evolve(
                        ctx,
                        &crate::effect_evolution::catalog::p_092::RESPECT,
                        Payment::WithoutPaying,
                        &crate::card_query::catalog::p_092::WING_INHERITED,
                        &crate::decision::prompt::catalog::p_092::EVOLVE_INHERITED_GATE,
                        &crate::decision::prompt::catalog::p_092::EVOLVE_PICK,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-GHOST-FILL",
        name: "Filler",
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
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-GHOST-HOST",
        name: "Host",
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
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert!(e.decision().unwrap().is_explained());
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let mut twin = Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap(),
            r,
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                serde_json::to_value(e.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap(),
                serde_json::to_value(twin.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap()
            );
        }
        let s = e.resume(a.clone());
        assert_eq!(twin.resume(a), s);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(twin.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(twin.events()).unwrap()
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
        }
        s
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut s: StepResult, accept: bool) {
        for _ in 0..80 {
            if s != StepResult::AwaitDecision {
                assert_eq!(s, StepResult::Idle);
                return;
            }
            let d = e.decision().unwrap();
            let raw = if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                        Answer::Iids(vec![options[0]])
                    }
                    DecisionKind::ChooseCards { min, .. } => Answer::Indices(
                        (0..usize::from(if accept && *min == 0 { 1 } else { *min })).collect(),
                    ),
                    DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                        options
                            .iter()
                            .take(usize::from(if accept && *min == 0 { 1 } else { *min }))
                            .copied()
                            .collect(),
                    ),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo => Answer::Bool(accept),
                    DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected decision {other:?}"),
                }
            };
            s = answer(e, r, raw);
        }
        panic!("resolution did not finish");
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action, accept: bool) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        finish(e, r, s, accept);
    }

    static GROUND: CardDef = CardDef {
        number: "T-GHOST-GROUND",
        name: "グラウンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static WING: CardDef = CardDef {
        number: "T-GHOST-WING",
        name: "ウイングドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static CHAMP: CardDef = CardDef {
        number: "T-GHOST-CHAMP",
        name: "Champion",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BEBY: CardDef = CardDef {
        number: "T-GHOST-BEBY",
        name: "ベビドモン",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    #[test]
    fn printed_fixed_three_ignores_requirements_but_inherited_free_respects_them() {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &GROUND, &WING, &CHAMP]);
        let r = Registry::new(cards);
        for (top, inherited, accept, evolved, memory) in [
            (CARD.number, false, true, true, 6),
            (CARD.number, false, false, false, 9),
            (CHAMP.number, true, true, true, 9),
            (HOST.number, true, true, false, 9),
            (FILL.number, true, true, false, 9),
        ] {
            let mut g = game();
            g.players[0].hand = vec![GROUND.number.into(), WING.number.into()];
            let sources = if inherited {
                vec![CARD.number, top]
            } else {
                vec![top]
            };
            g.players[0].battle = vec![inst(1, &sources)];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::PlayFromHand { player: 0, idx: 0 },
                accept,
            );
            assert_eq!(
                e.committed().players[0].battle[0].stack().last().unwrap(),
                if evolved { WING.number } else { top }
            );
            assert_eq!(e.committed().memory, memory);
        }
    }
    #[test]
    fn printed_bebydomon_requirement_is_zero_and_not_color_restricted() {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &BEBY]);
        let r = Registry::new(cards);
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].breeding = vec![inst(1, &[BEBY.number])];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            false,
        );
        assert_eq!(e.committed().memory, 10);
        assert_eq!(
            e.committed().players[0].breeding[0].stack(),
            [BEBY.number, CARD.number]
        );
    }
    #[test]
    fn printed_blue_or_green_egg_lines_accept_each_single_color() {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST]);
        let r = Registry::new(cards);
        for (source, valid) in [("ST2-01", true), ("ST4-01", true), ("ST3-01", false)] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].breeding = vec![inst(1, &[source])];
            let mut e = Engine::new(g, &r);
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&action),
                valid
            );
            if valid {
                act(&mut e, &r, action, false);
                assert_eq!(e.committed().memory, 9);
                assert_eq!(
                    e.committed().players[0].breeding[0].stack(),
                    [source, CARD.number]
                );
                assert_eq!(e.committed().players[0].hand.len(), 1);
                assert_eq!(e.committed().players[0].deck.len(), 19);
            }
        }
    }
}
