//! BT6-075 Ginkakumon Promote（ギンカクモンプロモート） — Purple Digimon, Lv.4, DP 6000, play cost 6, Champion, [Demon],
//! Virus.
//! Digivolve: Purple Lv.3: Cost 2 / Purple Lv.4: Cost 1 ("Promote" re-digivolve, the card's gimmick).
//! Effect: ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//!         [On Play] You may place 1 [Kinkakumon] and/or 1 [Ginkakumon] from your trash in this
//!         card's digivolution cards in any order. If you place 2 cards with this effect, trigger
//!         ＜Draw 1＞ (Draw 1 card from your deck) and gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: TWO lines — the normal Purple Lv.3 cost 2 AND a Purple Lv.4 cost 1 "Promote"
//!   re-digivolution (a Lv.4 → Lv.4 line; both are genuine alternatives, oracle-confirmed).
//!
//! References: Q1464, Q1465.

use crate::card_query::catalog::bt6_075 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_075::PICK_GINKAKU;
use crate::decision::prompt::catalog::bt6_075::PICK_KINKAKU;
use crate::decision::prompt::catalog::bt6_075::PLACE_GATE;

fn on_play_place(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let has_kinkaku = ctx.game.trash(p).iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
    });
    let has_ginkaku = ctx.game.trash(p).iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::NAME_EXACT_2.matches(&d))
    });
    // Nothing to place, or the player declines the whole all-or-nothing placement.
    if !has_kinkaku && !has_ginkaku {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        // Q1465: place AS MANY as possible — 1 of each NAME present (the player picks WHICH copy).
        let cards = ctx.game.trash(p);
        let groups = [
            (&PICK_KINKAKU, &query::NAME_EXACT_1),
            (&PICK_GINKAKU, &query::NAME_EXACT_2),
        ]
        .into_iter()
        .map(|(prompt, name)| {
            PromptGroup::selection(
                prompt,
                cards
                    .iter()
                    .enumerate()
                    .filter_map(|(i, card)| {
                        ctx.registry
                            .get(card)
                            .is_some_and(|d| name.matches(&d))
                            .then_some(i)
                    })
                    .collect(),
                (1, 1),
            )
        })
        .collect();
        let indices = ctx.for_ordered_placement(
            ctx.pick_grouped_prompt(cards.to_vec(), groups, &PLACE_GATE),
            &[],
        )?;
        if indices.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::then_sequence(
            vec![Op::PlaceTrashCardsUnder {
                player: p,
                host,
                indices,
                below_top: false,
                order: PlacementOrder::Selected,
            }],
            move |_ctx, applied| {
                if applied.count(0) != 2 {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![
                    Op::Draw { player: p, n: 1 },
                    Op::GainMemory {
                        player: p,
                        delta: 1,
                    },
                ]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-075",
    name: "ギンカクモンプロモート",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DEMON],
    properties: &[Property::Rush],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] You may place 1 [Kinkakumon] and/or 1 [Ginkakumon] from your trash in this card's digivolution cards in any order. If you place 2 cards with this effect, trigger ＜Draw 1＞ (Draw 1 card from your deck) and gain 1 memory.",
            "【登場時】自分のトラッシュから、「キンカクモン」と「ギンカクモン」1枚ずつを好きな順番でこのデジモンの進化元に置ける。この効果で2枚置いたとき≪1ドロー≫（自分のデッキからカードを1枚引く）して、メモリーを+1する。",
            "【登場時】從我方廢卡區中，將「金角獸」和「銀角獸」各1張依任意順序放置在此數碼寶貝的進化元。以此效果放置2張卡片時《1抽》（從我方的卡組中抽取1張卡片），記憶體+1。",
            "【登场时】可以从我方的废弃区中，将1张“金角兽”和1张“银角兽”自选顺序置于此数码宝贝的进化源中。当通过此效果放置了2张卡牌时，《抽1张卡》（从我方的卡组上方抽取1张卡牌），内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_place(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KINKAKU: CardDef = CardDef {
        number: "T-KIN",
        name: "キンカクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GINKAKU: CardDef = CardDef {
        number: "T-GIN",
        name: "ギンカクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_rush_and_two_digivolve_lines() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-075"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Rush));
        assert_eq!(CARD.digivolve.len(), 2, "normal Lv.3 + Promote Lv.4 lines");
    }

    // [On Play] placing BOTH names → Draw 1 + gain 1 memory; both become digivolution cards.
    #[test]
    fn placing_both_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &KINKAKU, &GINKAKU, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.players[0].hand = vec!["BT6-075".into()];
        g.players[0].deck = vec!["T-F".into()];
        g.players[0].trash = vec!["T-KIN".into(), "T-GIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let promote = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT6-075"))
            .expect("Ginkakumon Promote on the field");
        // host top stays Ginkakumon Promote; both placed cards are digivolution cards under it.
        assert!(
            promote.stack().iter().any(|x| x == "T-KIN"),
            "Kinkakumon placed under"
        );
        assert!(
            promote.stack().iter().any(|x| x == "T-GIN"),
            "Ginkakumon placed under"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-F"),
            "drew 1 (placed 2)"
        );
        // memory: 8 − 6 (play) + 1 (placed 2) = 3.
        assert_eq!(c.memory, 3);
    }

    // [On Play] placing only ONE name → NO draw / NO memory (must be 2 to trigger the bonus).
    #[test]
    fn placing_one_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &KINKAKU, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.players[0].hand = vec!["BT6-075".into()];
        g.players[0].deck = vec!["T-F".into()];
        g.players[0].trash = vec!["T-KIN".into()]; // only Kinkakumon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-F"),
            "no draw (placed only 1)"
        );
        assert_eq!(c.memory, 2, "8 − 6 play, no +1");
    }
    #[test]
    fn one_selection_places_in_reverse_order_and_keeps_the_reward() {
        let reg = Registry::new(vec![&CARD, &KINKAKU, &GINKAKU, &FILLER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![FILLER.number.into()];
        g.players[0].trash = vec![KINKAKU.number.into(), GINKAKU.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1]);
        assert_eq!(
            e.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
                1, 0
            ]))))),
            StepResult::Idle,
            "the first answer includes placement order; no second order window"
        );
        let state = e.committed();
        assert_eq!(
            state.players[0].battle[0].stack(),
            &[
                KINKAKU.number.to_string(),
                GINKAKU.number.to_string(),
                CARD.number.to_string()
            ]
        );
        assert_eq!(state.players[0].hand, vec![FILLER.number.to_string()]);
        assert!(state.players[0].trash.is_empty());
        assert_eq!(
            state.memory, 3,
            "play for 6, then gain 1 after placing both cards"
        );
    }

    #[test]
    fn actual_partial_placement_does_not_receive_two_card_reward() {
        // Synthetic stale-slot injection, not a claim that a legal player may choose a missing
        // card. Keep the production continuation and let the real placement handler report 1/2.
        static PARTIAL: CardDef = CardDef {
            number: "T-PARTIAL-PLACE",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let result = on_play_place(ctx)?;
                        let crate::OutcomeData::ThenSequence { mut ops, then } = result else {
                            return Ok(result);
                        };
                        let crate::OpData::PlaceTrashCardsUnder { indices, .. } = &mut ops[0]
                        else {
                            panic!("expected production placement");
                        };
                        assert_eq!(indices.len(), 2);
                        indices[1] = usize::MAX;
                        Ok(crate::OutcomeData::ThenSequence { ops, then })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&PARTIAL, &KINKAKU, &GINKAKU, &FILLER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.players[0].hand = vec![PARTIAL.number.into()];
        g.players[0].deck = vec![FILLER.number.into()];
        g.players[0].trash = vec![KINKAKU.number.into(), GINKAKU.number.into()];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..8 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec![KINKAKU.number.to_string(), PARTIAL.number.to_string()]
        );
        assert_eq!(
            e.committed().players[0].trash,
            vec![GINKAKU.number.to_string()]
        );
        assert_eq!(
            e.committed().players[0].deck,
            vec![FILLER.number.to_string()]
        );
        assert_eq!(e.committed().memory, 2);
    }
}
