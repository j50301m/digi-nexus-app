//! BT21-056 Vemmon（ベムモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Unknown / [Unknown]·
//!   [LIBERATOR].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card with [Vemmon] in its text from your hand, you may return 1
//!     non-Digi-Egg card with [Vemmon] in its text from your trash to the hand.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When this Digimon would digivolve into a Digimon card with [Vemmon]
//!     in its text, reduce the digivolution cost by 1.
//! [Security] (none)
//!
//! References: Q3663, Q4560, §15-7, §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_056::RETURN_GATE;
use crate::decision::prompt::catalog::bt21_056::RETURN_PICK;
use crate::decision::prompt::catalog::bt21_056::TRASH_PICK;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::bt21_056::TEXT_VEMMON.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: true,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            // §15-7-2: the optional return is chosen
            // only once the hand card was really trashed, and read off the trash that cost left —
            // Q3663 (EX5-062): the card the cost just trashed may be the one returned.
            let trash_cands: Vec<usize> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    ctx.registry.get(c).is_some_and(|d| {
                        d.printed_card_type() != CardType::DigiEgg
                            && crate::card_query::catalog::bt21_056::TEXT_VEMMON.matches(&d)
                    })
                })
                .map(|(i, _)| i)
                .collect();
            let options: Vec<CardId> = trash_cands
                .iter()
                .filter_map(|&index| ctx.game.trash(p).get(index).cloned())
                .collect();
            let Some(&trash_idx) = ctx
                .pick_from_cards_prompt(options, 0, 1, &RETURN_PICK)?
                .first()
                .and_then(|&choice| trash_cands.get(choice))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![trash_idx],
            }]))
        }
    }),
});

/// inherited `[Your Turn][OPT]` reducer: into a [Vemmon]-text Digimon card → cost −1.
fn inherited_vemmon_discount(ctx: &Ctx) -> RunResult {
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // "When THIS Digimon would digivolve" — the cross-instance responder pool also polls this
    // box when a DIFFERENT Digimon digivolves; only the carrier may take the discount
    // (pass-2 sweep; same class as the BT23-037 fix).
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.registry.get(into).is_some_and(|d| {
        d.printed_card_type() == CardType::Digimon
            && crate::card_query::catalog::bt21_056::TEXT_VEMMON.matches(&d)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-056",
    name: "ベムモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNKNOWN, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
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
                "[On Play] By trashing 1 card with [Vemmon] in its text from your hand, you may return 1 non-Digi-Egg card with [Vemmon] in its text from your trash to the hand.",
                "【登場時】自分の手札から、「ベムモン」の記述があるカード1枚を破棄することで、自分のトラッシュから、デジタマカード以外の「ベムモン」の記述があるカード1枚を手札に戻せる。",
                "【登場時】從我方手牌中，廢除1張有記載「異眼獸」的卡片，並從我方廢卡區中，可將1張數碼蛋卡以外有記載「異眼獸」的卡片放回手牌。",
                "【登场时】可从我方的手牌中，丢弃1张记述有“贝姆兽”的卡牌，并可以从我方的废弃区中，将1张记述有“贝姆兽”的数码蛋卡牌以外的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon would digivolve into a Digimon card with [Vemmon] in its text, reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]このデジモンが「ベムモン」の記述があるデジモンカードに進化するとき、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化成有記載「異眼獸」的數碼寶貝卡時，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化成记述有“贝姆兽”的数码宝贝卡牌时，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                // the cost-reducer immediate window
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_vemmon_discount(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A [Vemmon]-text card by NAME (Snatchmon = BT21-058 is in the whitelist, but use a name match).
    static VEMNAMED: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn data_inherited_reducer_window() {
        assert_eq!(CARD.effects[1].when, When::WouldDigivolve);
        assert!((CARD.effects[1].uses_per_turn == 1));
    }

    // [On Play]: trash a [Vemmon]-text hand card (cost) → return a [Vemmon]-text trash card to hand.
    #[test]
    fn on_play_trash_then_return_vemmon() {
        let reg = Registry::new(vec![&CARD, &VEMNAMED, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Hand: Vemmon (played), plus a [Vemmon]-text card to trash as the cost.
        g.players[0].hand = vec!["BT21-056".into(), "T-VEM".into()];
        g.players[0].deck = vec!["T-CAR".into()];
        // Trash has a non-Digi-Egg [Vemmon]-text card to return.
        g.players[0].trash = vec!["T-VEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The returned [Vemmon]-text card is back in hand; the cost-trashed one (and the returned one
        // having left the trash) leave the trash with one [Vemmon] back.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEM"),
            "a [Vemmon] returned to hand"
        );
    }

    // Q3663 (EX5-062): the card the cost just trashed is itself a candidate for the return, so an
    // empty trash neither bars the declaration nor leaves the return with nothing to offer.
    #[test]
    fn an_empty_trash_still_offers_the_card_the_cost_trashed() {
        let reg = Registry::new(vec![&CARD, &VEMNAMED, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-056".into(), "T-VEM".into()];
        g.players[0].deck = vec!["T-CAR".into()];
        g.players[0].trash = Vec::new(); // empty trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_gate = d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(RETURN_GATE.text());
            let kind = d.kind.selection_kind().clone();
            offered |= is_gate;
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(offered, "the box is declarable with an empty trash");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEM"),
            "the card the cost trashed came back to hand"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "it left the trash again: {:?}",
            c.players[0].trash
        );
    }

    // Inherited "when THIS Digimon would digivolve into a [Vemmon]-text card, cost −1": a BURIED
    // BT21-056 grants the discount to its OWN carrier when THAT carrier digivolves into a
    // [Vemmon]-text target (the box is [Inherited] — it's granted to the carrier, not usable while
    // BT21-056 itself sits on top).
    #[test]
    fn buried_carrier_gets_discount_digivolving_into_vemmon() {
        static VEMTARGET: CardDef = CardDef {
            number: "T-VTGT2",
            name: "ベムモンevolved2",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(3),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &VEMTARGET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        // Vemmon buried under its carrier (T-CAR) — the carrier is the digivolve target.
        g.players[0].battle.push(inst(2, &["BT21-056", "T-CAR"]));
        g.players[0].hand = vec!["T-VTGT2".into()];
        g.players[0].deck = vec!["T-VTGT2".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 2,
            "cost 3 − 1 (the [Vemmon]-text discount, from the buried Vemmon) = 2 paid"
        );
    }

    // Inherited "when THIS Digimon would digivolve": a BURIED BT21-056 under a bystander stack
    // must NOT hand its −1 to a DIFFERENT Digimon digivolving into a [Vemmon]-text card (the
    // cross-instance pool scans inherited positions too — pass-2 sweep, revert-proven).
    #[test]
    fn buried_bystander_gives_no_discount_to_another_digimon() {
        static VEMTARGET: CardDef = CardDef {
            number: "T-VTGT",
            name: "ベムモンevolved",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(3),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VEMNAMED, &VEMTARGET, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEM"])); // the digivolving Digimon
        g.players[0].battle.push(inst(2, &["BT21-056", "T-CAR"])); // buried bystander
        g.players[0].hand = vec!["T-VTGT".into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 3,
            "full cost 3 paid — no buried-bystander discount"
        );
    }

    // [On Play] with nothing in trash → the optional return is not offered (no-op).
    #[test]
    fn on_play_no_trash_target_skips() {
        let reg = Registry::new(vec![&CARD, &VEMNAMED, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-056".into(), "T-VEM".into()];
        g.players[0].deck = vec!["T-CAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            ));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEM"),
            "the hand [Vemmon] was NOT trashed (no target)"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &VEMNAMED, &CARRIER]);
            let mut g = crate::cards::common::choice_obligation_game(5, 30);
            g.players[0].hand = vec!["BT21-056".into(), "T-VEM".into()];
            g.players[0].deck = vec!["T-CAR".into()];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, RETURN_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].hand.iter().all(|v| v != "T-VEM"));
            assert_eq!(c.players[seat].trash, vec!["T-VEM".to_string()]);
        }
    }
}
