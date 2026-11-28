//! BT24-063 Locomon（ロコモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Machine]/[Iliad]/[TS].
//! Digivolve: Black Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3.
//! [Effect]
//!   ＜Collision＞
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 play cost 5 or
//!     lower [Machine], [Cyborg] or [TS] trait card among them without paying the cost. Return the
//!     rest to the top or bottom of the deck.
//! [Inherited]
//!   ＜Collision＞ (During this Digimon's attack, give all of your opponent's Digimon ＜Blocker＞,
//!     and the opponent blocks if able.)
//! Security: (none)
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_063::PLAY_GATE;

/// A play cost 5 or lower [Machine]/[Cyborg]/[TS] trait card.
fn le_cost5_machine_cyborg_ts(d: &impl CardTraits) -> bool {
    d.is_play_cost_at_most(5)
        && (crate::card_query::catalog::bt24_063::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_063::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt24_063::TRAIT_EXACT_3.matches(&d))
}

/// `[On Play]`/`[When Digivolving]` (M12): reveal 3; may play 1 ≤cost-5 [Machine]/[Cyborg]/[TS] card
/// for free; return the rest to the top or bottom of the deck.
fn reveal_play_rest_routed(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let reveal = ctx.revealed(&batch.clone());
            if reveal.iter().any(le_cost5_machine_cyborg_ts)
                && let Some(&offset) = ctx
                    .for_play(
                        ctx.controller,
                        CardZone::Deck,
                        pick_cards_from_revealed_where(
                            ctx,
                            &reveal,
                            le_cost5_machine_cyborg_ts,
                            0,
                            1,
                            &PLAY_GATE,
                        ),
                    )?
                    .first()
            {
                return Ok(Outcome::then_sequence(
                    vec![Op::PlayRevealedCard {
                        batch: batch.clone(),
                        offset,
                        trigger_on_play: true,
                        enters_suspended: false,
                    }],
                    move |ctx, _| return_owned_revealed_top_or_bottom(ctx, batch),
                ));
            }
            return_owned_revealed_top_or_bottom(ctx, batch)
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "BT24-063",
    name: "ロコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Collision],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 play cost 5 or lower [Machine], [Cyborg] or [TS] trait card among them without paying the cost. Return the rest to the top or bottom of the deck.",
            "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「マシーン型」/「サイボーグ型」/「TS」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。残りはデッキの上か下だけに戻す。",
            "【登場時】【進化時】從我方卡組最上面翻開3張卡片。其中1張擁有「機械型」/「生化型」/「TS」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。其餘卡片只放回卡組上面或下面。",
            "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“机械型”/“改造型”/“TS”特征且登场费用不高于5的卡牌。剩余的卡牌仅放回到卡组最上方或最下方。",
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
                run: |ctx| reveal_play_rest_routed(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_play_rest_routed(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Collision)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MACH4: CardDef = CardDef {
        number: "T-M4",
        name: "Machfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Basefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    #[test]
    fn digivolve_lines_and_printed_collision() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(4) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(4) && r.cost == 3)
        );
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT24-063"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "printed ＜Collision＞ on top"
        );
    }

    // [On Play] (M12): reveal 3, play the ≤cost-5 [Machine] card for free, rest to the deck TOP.
    #[test]
    fn on_play_plays_machine_rest_to_top() {
        for blocked in [false, true] {
            let reg = Registry::new(vec![&CARD, &MACH4, &FILL]);
            let mut g = game();
            g.players[0].hand = vec!["BT24-063".into()];
            // Revealed top 3 (tail = top): MACH4(o0, cost 4 [Machine] — playable), FILL(o1), FILL(o2).
            g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-M4".into()];
            g.memory = 10;
            g.cant_play_digimon_by_effect = blocked.then_some(0);
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play MACH4
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        if e.decision().unwrap().prompt.label.as_ref() != Some(&PLAY_GATE) {
                            assert_eq!(
                                e.decision().unwrap().prompt.revealed.len(),
                                if blocked { 3 } else { 2 }
                            );
                            assert_eq!(
                                e.game().players[0].battle.iter().any(|i| i
                                    .stack()
                                    .last()
                                    .map(String::as_str)
                                    == Some("T-M4")),
                                !blocked
                            );
                        }
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::ChooseRevealedRoles { options, .. } => {
                        assert_eq!(
                            e.decision().unwrap().prompt.revealed.len(),
                            if blocked { 3 } else { 2 }
                        );
                        assert_eq!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().map(String::as_str) == Some("T-M4")),
                            !blocked
                        );
                        e.answer_choice(Answer::RoleIndices(vec![
                            (0..options.len()).collect(),
                            vec![],
                        ]))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-M4")),
                !blocked,
                "the [Machine] card was played for free"
            );
            // Only Locomon's own play cost (7) was spent; the [On Play] MACH4 play was free.
            assert_eq!(
                c.memory,
                10 - 7,
                "MACH4 played free — only Locomon's own play cost charged"
            );
            assert_eq!(r, StepResult::Idle);
            assert_eq!(c.players[0].deck.len(), if blocked { 3 } else { 2 });
            assert_eq!(
                c.players[0].deck.iter().filter(|c| *c == "T-FILL").count(),
                2
            );
            assert_eq!(c.players[0].deck.iter().any(|c| c == "T-M4"), blocked);
        }
    }

    // [On Play]: decline the play → all 3 revealed go to the deck BOTTOM.
    #[test]
    fn on_play_decline_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &MACH4, &FILL]);
        let mut g = game();
        g.players[0].hand = vec!["BT24-063".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-M4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    e.answer_choice(Answer::RoleIndices(vec![
                        vec![],
                        (0..options.len()).collect(),
                    ]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FILL")),
            "nothing was played (declined)"
        );
        // The MACH4 went to the deck bottom (Vec head).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "the final top-first selection is deepest at the deck bottom"
        );
    }

    // Inherited ＜Collision＞ while buried.
    #[test]
    fn inherited_collision_granted() {
        let reg = Registry::new(vec![&CARD, &FILL, &BASE4]);
        let mut g = game();
        g.turn = 0; // Exercise the inherited keyword through an ordinary attack.
        // BT24-063 buried under a top → the inherited box grants the host ＜Collision＞.
        g.players[0].battle.push(inst(1, &["BT24-063", "T-FILL"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "inherited ＜Collision＞"
        );
        // A buried card's PRINTED ＜Collision＞ does NOT leak: a plain top over a buried BASE4 gets none.
        g.players[0].battle.push(inst(2, &["T-B4", "T-FILL"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Collision),
            "no stray Collision"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Locomon reveals the top 3 and plays the ≤cost-5 [Machine] card for free.
    #[test]
    fn when_digivolving_plays_machine_rest_to_top() {
        let reg = Registry::new(vec![&CARD, &BASE4, &MACH4, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["BT24-063".into()];
        // A leading filler is auto-drawn by the §8-1-3 digivolve draw; the reveal-3 then sees
        // (tail = top): MACH4(o0, playable), FILL(o1), FILL(o2).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-M4".into(),
            "T-FILL".into(),
        ];
        g.memory = 10;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    e.answer_choice(Answer::RoleIndices(vec![
                        (0..options.len()).collect(),
                        vec![],
                    ]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-M4")),
            "the [Machine] card was played for free"
        );
    }
}
