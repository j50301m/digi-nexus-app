//! BT9-111 Alphamon: Ouryuken（アルファモン：王竜剣） — Black Digimon, Lv.7, DP 16000, play cost 15, Mega,
//! [NO DATA]/[Royal Knight]/[X Antibody], Vaccine.
//! Digivolve: Black Lv.6: Cost 7.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 from [Alphamon] w/ [Ouryumon] digivolution
//!           card
//!         [When Digivolving] Delete all of your opponent's Digimon with the highest play cost.
//!         [End of Your Turn][Once Per Turn] You may return up to 7 non-Digi-Egg cards with
//!           [X Antibody] in their traits from this Digimon's digivolution cards to the bottom of your
//!           deck in any order; if you do, gain 1 memory for each card returned.
//! Inherited: (none)
//! Security: (none)
//!
//! Whole-card ownership. Boxes:
//! - digivolve: the printed `Black Lv.6: Cost 7` line PLUS the M-PARTIAL stack-aware special line
//!   `[Digivolve] 3 from [Alphamon] w/ [Ouryumon] digivolution card` =
//!   `DigivolveReq { name_exact: Some("アルファモン"), under_name: Some("オウリュウモン"), cost: 3 }`. The
//!   `under_name` is enforced at the `Sim::digivolve_costs` site (which holds the source `&Instance`):
//!   the cost-3 line is available ONLY when the source Alphamon has an [Ouryumon] digivolution card.
//! - effect[0] `[When Digivolving]`: "Delete ALL of your opponent's Digimon with the HIGHEST play
//!   cost" — find the max CURRENT play cost among the opponent's field Digimon, delete
//!   every Digimon tied at it (mandatory, no pick; all ties). The BT6-106 mirror, on play cost.
//! - effect[1] `[End of Your Turn][Once Per Turn]`: "you may return UP TO 7 non-Digi-Egg [X Antibody]
//!   cards from THIS Digimon's digivolution cards to the deck bottom; if you do, gain 1 memory per
//!   returned card" (Q1926: the memory gain doesn't briefly flip the turn; Q1927: a BT9-109
//!   [X Antibody] Option among the dv cards IS eligible — it has the trait). "up to 7" = a mass pick,
//!   LABEL only (no yes/no gate). Eligible under-cards = positions strictly below the top whose card
//!   has the [X Antibody] TRAIT (`"X-Antibody"`, HYPHEN) and is NOT a Digi-Egg. The pick offers the
//!   under-card faces; on pick the display indices map back to stack positions →
//!   `Op::ReturnDigivolutionCardsToDeckBottom { host, stack_indices }` + `Op::GainMemory { delta: n }`
//!   (M6: the op never grants memory itself; the card emits the separate gain).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_111::RETURN_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    // ADR-0012 operation 3 through its ONE home: a Digimon with no play cost is outside the
    // comparison (ruling 56 / Q6025), so an all-cost-less board deletes nothing.
    let ops = Simultaneous::Delete {
        targets: extreme_play_cost_iids(ctx, opps, Extreme::Highest)
            .into_iter()
            .collect(),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

static RETURN: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
            host: CostPlacementHost::This,
            accept: |d| {
                d.printed_card_type() != CardType::DigiEgg
                    && crate::card_query::catalog::bt9_111::TRAIT_EXACT_1.matches(&d)
            },
            count: CostCardCount::UpTo(7),
            distinct_names: false,
            auto_all: false,
            prompt: &RETURN_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: input.paid().unwrap().applied().count(0) as i32,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-111",
    name: "アルファモン：王竜剣",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // printed Black Lv.6 line.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
        // M-PARTIAL: [Digivolve] 3 from [Alphamon] w/ [Ouryumon] digivolution card.
        DigivolveReq {
            cost: 3,
            name_exact: Some("アルファモン"),
            under_name: Some("オウリュウモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::NO_DATA,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete all of your opponent's Digimon with the highest play cost.",
                "【進化時】最も登場コストの高い相手のデジモン全てを消滅させる。",
                "【進化時】消滅對方全數登場消耗值最高的數碼寶貝。",
                "【进化时】消灭对方所有登场费用最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn][Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn][Once Per Turn] You may return up to 7 non-Digi-Egg cards with [X Antibody] in their traits from this Digimon's digivolution cards to the bottom of your deck in any order; if you do, gain 1 memory for each card returned.",
                "【自分のターン終了時】[ターンに1回]このデジモンの進化元から、デジタマカード以外の特徴に「X抗体」を持つカード7枚までを好きな順番でデッキの下に戻すことで、戻した1枚ごとに、メモリー+1。",
                "【我方回合結束時】［每回合1次］從此數碼寶貝的進化元中，將數碼蛋卡以外擁有「X抗體」特徵的卡片至多7張依任意順序放回卡組下面，每放回1張卡片，記憶體+1。",
                "【我方的回合结束时】[每回合1次]可从此数码宝贝的进化源中将最多7张数码蛋卡牌以外的拥有“X抗体”特征的卡牌自选顺序放回到卡组最下方，每放回1张，内存值+1。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                stages: &RETURN,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ALPHAMON: CardDef = CardDef {
        number: "T-ALPHA",
        name: "アルファモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static OURYUMON: CardDef = CardDef {
        number: "T-OURY",
        name: "オウリュウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A non-X under-card (NOT eligible to return).
    static PLAINUNDER: CardDef = CardDef {
        number: "T-PU",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // Opponent Digimon at play cost 12 (highest) and 5 (lower).
    static OPP12: CardDef = CardDef {
        number: "T-O12",
        name: "Opp12",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M-PARTIAL: digivolve cost-3 from an Alphamon WITH an Ouryumon under-card; the [When Digivolving]
    // deletes all opponent Digimon at the highest play cost (12), leaving the cost-5 one.
    #[test]
    fn special_digivolve_then_deletes_highest_play_cost() {
        let reg = Registry::new(vec![&CARD, &ALPHAMON, &OURYUMON, &OPP12, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        // Source Alphamon WITH an Ouryumon under-card → the cost-3 special line is available.
        g.players[0].battle.push(inst(1, &["T-OURY", "T-ALPHA"]));
        g.players[0].hand = vec!["BT9-111".into()];
        g.players[0].deck = vec!["T-ALPHA".into()];
        g.players[1].battle.push(inst(10, &["T-O12"])); // highest play cost (12) → deleted
        g.players[1].battle.push(inst(11, &["T-O5"])); // cost 5 → survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Choose the Alphamon/Ouryumon condition, not the printed Black Lv.6 line.
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.intent,
                        PickIntent::DigivolveCost
                    );
                    assert_eq!(labels.len(), 2);
                    assert!(labels[0].en.contains("Alphamon"));
                    assert!(labels[0].en.contains("Ouryumon"));
                    assert!(labels[0].en.ends_with("→ Cost 3"));
                    assert!(labels[1].en.contains("Black") && labels[1].en.ends_with("→ Cost 7"));
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT9-111"),
            "digivolved into Ouryuken"
        );
        // cost-3 line paid: memory 5 − 3 = 2 (then §8-1-3 bonus draw, no memory effect).
        assert_eq!(c.memory, 2, "paid the cost-3 special line");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "highest-cost (12) opp deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 opp survives"
        );
    }

    // Regression: "the highest play cost" compares CURRENT play costs (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). A printed-12 under a −10 buff costs 2 NOW,
    // so the printed-5 is the highest and is deleted instead. (The printed read deleted the 12.)
    #[test]
    fn when_digivolving_deletes_the_digimon_whose_current_cost_is_highest() {
        let reg = Registry::new(vec![&CARD, &ALPHAMON, &OURYUMON, &OPP12, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OURY", "T-ALPHA"]));
        g.players[0].hand = vec!["BT9-111".into()];
        g.players[0].deck = vec!["T-ALPHA".into()];
        let mut o12 = inst(10, &["T-O12"]); // printed 12
        o12.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-10),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(o12);
        g.players[1].battle.push(inst(11, &["T-O5"])); // printed 5
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(0)], // the cost-3 special line
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost 12 − 10 = 2 NOW is not the highest ⇒ survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the printed-5 is the highest NOW ⇒ deleted"
        );
    }

    // [End of Your Turn]: return 2 [X-Antibody] non-Digi-Egg under-cards to the deck bottom, gain +2
    // memory. Driven via `Action::Pass` (memory deep on p0's side flips the turn → the end-of-turn
    // sweep fires the [End of Your Turn] box), the BT8-081 test pattern.
    #[test]
    fn end_of_turn_returns_x_antibody_under_cards_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ALPHAMON, &OURYUMON, &PLAINUNDER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn; Pass takes it to the genuine end (p0 is the turn player)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3; // deep on p0's side so Pass flips immediately, triggering end-of-turn
        g.next_iid = 50;
        let before_deck = g.players[0].deck.len();
        // Stack (bottom→top): Ouryumon (X), Alphamon (X), Plainmon (non-X), Ouryuken (top). Two
        // eligible [X-Antibody] under-cards (Ouryumon, Alphamon); Plainmon is NOT eligible.
        g.players[0]
            .battle
            .push(inst(1, &["T-OURY", "T-ALPHA", "T-PU", "BT9-111"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // return both eligible [X-Antibody] under-cards (display indices 0 and 1).
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().all(|o| o == "T-OURY" || o == "T-ALPHA") =>
                {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Indices(vec![]),
                ),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host survives");
        // Host kept the top (Ouryuken) + the non-X Plainmon under-card = 2 cards.
        assert_eq!(
            host.stack().len(),
            2,
            "the 2 [X-Antibody] under-cards were returned"
        );
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT9-111"),
            "top unchanged"
        );
        assert!(
            host.stack().contains(&"T-PU".to_string()),
            "the non-X Plainmon stayed"
        );
        assert_eq!(
            c.players[0].deck.len(),
            before_deck + 2,
            "2 cards landed on the deck bottom"
        );
        // (The +1-per-card memory gain is exercised by the M6 mechanism test; here the turn has
        // already handed over after Pass, so the committed memory marker is the next turn's reset
        // value — Q1926 only concerns whether the gain flips the turn back, which it does not.)
    }

    // §15-7-3: a chosen two-card return must complete before Q1926's per-card gain.

    #[test]
    fn memory_requires_every_selected_card_to_return() {
        let reg = Registry::new(vec![&CARD, &ALPHAMON, &OURYUMON, &PLAINUNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 3;
        g.players[0]
            .battle
            .push(inst(1, &["T-OURY", "T-ALPHA", "T-PU", "BT9-111"]));
        let answers = [Answer::Indices(vec![0, 1])];
        for actual in [0, 1, 2] {
            let ctx = Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("BT9-111".into()),
                0,
                crate::LiveEvent::TurnEnded,
                When::EndOfTurn,
                None,
                None,
                None,
                &answers,
                0,
            );
            let ctx = ctx.test_activation();
            let crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
                cost: ops,
                then,
                ..
            }) = CARD.effects[1].test_run(&ctx).expect("no pause")
            else {
                panic!("expected the two-step return-then-gain shape");
            };
            assert!(
                matches!(&(ops.as_slice()), [crate::OpData::ReturnDigivolutionCardsToDeckBottom { host: expected_instance_0,
 cards: crate::UnderCardSetData::Chosen(stack_indices), .. }] if expected_instance_0.eq(&1) && (stack_indices.len() == 2))
            );

            let outcome = then(
                &ctx,
                &crate::AppliedData::test_from_reports(vec![crate::OpReportData::dv_removed(
                    1, 2, actual,
                )]),
            )
            .expect("no pause");
            if actual < 2 {
                assert!(
                    matches!(outcome, crate::OutcomeData::Nothing),
                    "incomplete return: {outcome:?}"
                );
            } else {
                assert!(
                    matches!(outcome, crate::OutcomeData::Sequence(ref ops) if matches!(ops.as_slice(), [crate::OpData::GainMemory { player: 0, delta: 2 }])),
                    "complete two-card return: {outcome:?}"
                );
            }
        }
    }
}
