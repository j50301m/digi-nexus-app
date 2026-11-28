//! The reveals whose row stopped at the pick over the revealed cards.
//!
//! Gave the reveal row to every pick that chose FROM the reveal. It left a third family
//! alone: the questions a reveal SHAPES without being the thing chosen — where the leftovers go,
//! which of your Digimon the revealed card is placed under, which opponent Digimon a cap derived
//! from the reveal lets you delete. Those dialogs described a decision whose whole premise was
//! three cards the player could not see.

use crate::*;

fn base(cards: &[&str]) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].deck = cards
        .iter()
        .map(|c| c.to_string())
        .map(Into::into)
        .collect();
    g
}

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance {
        iid,
        stack: vec![StackCard::up((card.to_string()).into())],
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

fn opp_digimon(g: &mut Game, iid: Iid, card: &str) {
    g.players[1].battle.push(on_field(iid, card));
}

/// BT16-065 deletes an opponent Digimon "with as high or lower a play cost as 1 Digimon card among
/// them" — the cap IS the reveal. Without the row the player sees a filtered board and no account
/// of the number that filtered it.
#[test]
fn a_cap_taken_from_the_reveal_shows_the_cards_it_came_from() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03", "ST1-03", "BT11-068"]); // Mamemon, play cost 7 → cap 7
    g.players[0].hand = vec!["BT16-065".into()];
    opp_digimon(&mut g, 1, "ST1-03");
    opp_digimon(&mut g, 2, "BT11-068");
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the delete pick pauses");
    assert_eq!(
        d.prompt.revealed.len(),
        3,
        "the three cards that set the cap ride the prompt"
    );
    assert!(
        d.prompt.revealed.iter().all(|r| r.option_index.is_none()),
        "none of them is selectable — the pick is over the board, and marking a revealed card as \
         option k would point at a tile that is not there"
    );
}

/// BT24-063 asks where the leftovers go after the reveal. The question is entirely about cards the
/// dialog was not showing.
#[test]
fn a_question_about_the_leftovers_shows_the_leftovers() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03", "ST1-03", "BT24-055"]);
    g.players[0].hand = vec!["BT24-063".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // None of these cards qualifies for the optional play, so all three remain to route.
    let d = e
        .decision()
        .expect("the remaining cards share one destination choice");
    assert!(matches!(d.kind, DecisionKind::ChooseRevealedRoles { .. }));
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.card.as_str())
            .collect::<Vec<_>>(),
        vec!["BT24-055", "ST1-03", "ST1-03"],
        "the destination question shows the actual owned remainder"
    );
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.option_index)
            .collect::<Vec<_>>(),
        vec![Some(0), Some(1), Some(2)],
        "each remainder card is directly selectable"
    );
    assert!(e.game().players[0].deck.is_empty());
    e = Engine::restore(e.snapshot(), &reg);
    assert_eq!(
        e.answer_choice(Answer::RoleIndices(vec![vec![], vec![0, 1, 2]])),
        StepResult::Idle,
        "the destination answer already records the complete bottom order"
    );
    assert!(e.decision().is_none());
    assert_eq!(
        e.committed().players[0].deck,
        vec![
            "ST1-03".to_string(),
            "ST1-03".to_string(),
            "BT24-055".to_string()
        ]
    );
}

/// The other half of the rule. BT9-104 reveals 3 for clause (1), then clause (2) asks which card
/// to take from the TRASH — and that pool is read from the pre-op snapshot, so the cards clause (1)
/// is about to trash are NOT among the candidates. A row there would advertise options that are not
/// on offer, which is the same defect as hiding ones that are.
///
/// The reveal HAS happened by this point (clause (2) needs a host, and hosts are a subset of the
/// sources clause (1) needs), so this is a real absence, not a vacuous one: hoist the reveal into
/// scope and wrap this pick and the assertion fails.
#[test]
fn a_clause_the_reveal_did_not_shape_carries_no_row() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03", "ST1-03", "ST1-03"]);
    g.players[0].hand = vec!["BT9-104".into()];
    // A field [X-Antibody] Digimon: the source clause (1) needs AND the host clause (2) needs.
    g.players[0].battle.push(on_field(1, "EX8-015"));
    g.players[0].trash = vec!["EX8-015".into(), "EX8-054".into()];
    let mut e = Engine::new(g, &reg);
    // BT9-104 is an Option: it is USED from the hand, not played (§9-1).
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::AwaitDecision
    );
    // Walk to the trash pick of clause (2), answering whatever clause (1) asks on the way.
    let mut reached = false;
    for _ in 0..8 {
        let Some(d) = e.decision() else { break };
        if d.prompt
            .label
            .as_ref()
            .is_some_and(|t| t.en.contains("in your trash"))
        {
            assert!(
                d.prompt.revealed.is_empty(),
                "the trash pick shows no reveal row: those cards are not in this pool yet"
            );
            reached = true;
            break;
        }
        if e.answer_choice(Answer::Iids(vec![1])) != StepResult::AwaitDecision
            && e.answer_choice(Answer::Indices(vec![0])) != StepResult::AwaitDecision
        {
            break;
        }
    }
    assert!(reached, "reached clause (2)'s trash pick");
}

/// Review raised the wire shape of `DecisionPrompt::revealed` as a save-compatibility risk:
/// it changed from `Vec<CardId>` to `Vec<RevealedView>`, so an old paused save would fail to
/// deserialize. It cannot — the prompt is never in a save. `Continuation` carries the committed
/// `Game`, the in-flight `Action` and the answers; resuming RE-RUNS the action and builds a fresh
/// `Decision`. This pins that, so the next person to widen a prompt field does not have to
/// re-derive it — and so the claim fails loudly if the save shape ever does start carrying it.
#[test]
fn a_paused_save_carries_no_prompt() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03", "ST1-03", "BT11-068"]);
    g.players[0].hand = vec!["BT13-074".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("paused on the reveal pick");
    assert_eq!(
        d.prompt.revealed.len(),
        3,
        "the prompt does carry the reveal"
    );

    let saved = serde_json::to_string(&e.snapshot()).expect("a continuation serializes");
    assert!(
        !saved.contains("\"revealed\""),
        "the save must not carry the prompt — it is rebuilt by replaying the action"
    );
    assert!(
        !saved.contains("option_index") && !saved.contains("also_level"),
        "nor any RevealedView field"
    );

    // And it round-trips: the reveal comes back because the action is re-run, not read back.
    let back: Continuation = serde_json::from_str(&saved).expect("round-trips");
    let mut e2 = Engine::new(back.committed.clone(), &reg);
    let mut r = e2.act(back.in_flight.clone().expect("an action was in flight"));
    for a in back.answers.clone() {
        if r != StepResult::AwaitDecision {
            break;
        }
        r = e2.answer_choice(a);
    }
    let d2 = e2
        .decision()
        .expect("the resumed engine pauses on the same question");
    assert_eq!(
        d2.prompt.revealed.len(),
        3,
        "the reveal row is reconstructed, not deserialized"
    );
}

/// The dialog in the smoke-test screenshot: a Digimon at 0 DP, offered its prevent, told the cause
/// was "the opponent's ⟨card⟩'s effect" — and shown a box of that card that cannot change anyone's
/// DP. The card was right; the box was not. A multi-box card gave the dialog only a name to go on,
/// so it quoted whichever slice the extractor returned.
///
/// Mirrors the rule-sweep fixture, which is the one shape that reaches this stamping site.
#[test]
fn a_dp_zero_cause_names_the_box_that_took_the_dp() {
    let reg = Registry::new(vec![
        &crate::cards::card_ex12_003::CARD,
        &crate::cards::card_ex12_010::CARD,
        &crate::cards::card_ex12_054::CARD,
        &crate::cards::card_ex12_055::CARD,
    ]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.next_iid = 100;
    let mut a = on_field(10, "EX12-054");
    a.buffs.push(Buff::rule(
        BuffKind::Dp(-9000),
        crate::DurationData::ThisTurn,
    ));
    let mut b = Instance {
        stack: vec!["EX12-003".into(), "EX12-010".into()],
        ..on_field(11, "EX12-010")
    };
    b.buffs.push(Buff::rule(
        BuffKind::Dp(-9000),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(a);
    g.players[0].battle.push(b);
    g.players[0].hand = vec!["EX12-055".into()];
    // One reducer, one box — the shape that can be named exactly. `when` is what the attribution
    // now carries and what the dialog was missing.
    for iid in [10, 11] {
        g.dp_attribution.push(DpAttribution {
            granted: false,
            effect_ref: None,
            iid,
            source: "EX12-076".into(),
            invoked_from: None,
            source_owner: 1,
            delta: -9000,
            expires: crate::DurationData::ThisTurn,
            when: Some(When::OnPlay),
            inherited: false,
            link: false,
            by_effect: None,
        });
    }
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
    let d = e.decision().expect("the rule sweep pauses");
    assert_eq!(
        d.prompt.cause.as_deref(),
        Some("EX12-076"),
        "the card was already right"
    );
    assert_eq!(
        d.prompt.cause_timing,
        Some(EffectTiming::OnPlay),
        "and now it says WHICH box — quoting an unrelated box was the bug"
    );
}
