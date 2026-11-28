//! One reveal, several roles, ONE window.
//!
//! The merged [`DecisionKind::ChooseRevealedRoles`] window merges the ASKING, not the rules:
//! every role's candidates, bounds and the cross-role exclusion must be exactly what the serial
//! two-question form enforced. These tests drive a serial card and its merged twin through the
//! full engine and require the same committed board, then attack the validator's edges
//! (double-take, drained role, arity, wrong variant) through the public resume path.

use crate::cards::common::revealed_offsets_where;
use crate::*;

static ROLE_A: PromptRef = PromptRef::new(
    "Add 1 Digimon card among the revealed cards to your hand",
    "オープンしたカードからデジモンカード1枚を手札に加える",
    "從翻開的卡片中將 1 張數碼寶貝卡加入手牌",
    "从翻开的卡牌中将 1 张数码宝贝卡牌加入手牌",
);
static ROLE_B: PromptRef = PromptRef::new(
    "Place 1 Digimon or Tamer card among the revealed cards on top of your security stack",
    "オープンしたカードからデジモンカードかテイマーカード1枚をセキュリティの上に置く",
    "從翻開的卡片中將 1 張數碼寶貝卡或馴獸師卡放到安全區上方",
    "从翻开的卡牌中将 1 张数码宝贝卡牌或驯兽师卡牌放到安防区上方",
);
static WINDOW: PromptRef = PromptRef::new(
    "Choose the revealed cards to add and to place in security",
    "オープンしたカードから手札に加えるカードとセキュリティに置くカードを選ぶ",
    "從翻開的卡片中選擇要加入手牌與要放入安全區的卡",
    "从翻开的卡牌中选择要加入手牌与要放入安防区的卡",
);

/// Role A: a Digimon card. Role B: a Digimon OR Tamer card — a strict superset of role A, so
/// the two roles OVERLAP (the exclusivity has real work to do) while an Option filler card
/// belongs to neither (the "passed no requirement" tile stays representable).
fn role_a_offsets(reveal: &[RevealedCard]) -> Vec<DeckOffset> {
    revealed_offsets_where(reveal, |r| r.is_digimon_card())
}
fn role_b_offsets(reveal: &[RevealedCard]) -> Vec<DeckOffset> {
    revealed_offsets_where(reveal, |r| {
        matches!(r.printed_card_type(), CardType::Digimon | CardType::Tamer)
    })
}

fn route_ops<I: crate::IdentityFamily>(
    batch: crate::RevealBatchData<I>,
    to_hand: Vec<DeckOffset>,
    to_security: Vec<DeckOffset>,
) -> crate::OpData<I> {
    crate::OpData::RouteRevealed {
        batch,
        routes: vec![
            crate::RevealRouteData::Hand(to_hand),
            crate::RevealRouteData::Security(to_security),
        ],
        rest: RevealRemainder::DeckBottom,
    }
}

/// The OLD shape: the same effect asked as two serial grouped questions, the second's
/// candidates recomputed to exclude what the first took (the corpus's dominant idiom).
fn serial_on_play(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let _look = reveal.len();
            let to_hand = ctx.pick_grouped_from_revealed_prompt(
                &reveal,
                vec![RevealGroup {
                    label: GroupLabel::Text(crate::HeadingRef::fixture(
                        crate::PromptText::uniform("toHand"),
                    )),
                    eligible: role_a_offsets(&reveal),
                    min: 1,
                    max: 1,
                }],
                &ROLE_A,
            )?;
            let remaining: Vec<DeckOffset> = role_b_offsets(&reveal)
                .into_iter()
                .filter(|o| !to_hand.contains(o))
                .collect();
            let to_security = ctx.pick_grouped_from_revealed_prompt(
                &reveal,
                vec![RevealGroup {
                    label: GroupLabel::Text(crate::HeadingRef::fixture(
                        crate::PromptText::uniform("toSecurity"),
                    )),
                    eligible: remaining,
                    min: 1,
                    max: 1,
                }],
                &ROLE_B,
            )?;
            Ok(crate::OutcomeData::Sequence(vec![route_ops(
                batch,
                to_hand,
                to_security,
            )]))
        },
    ))
}

/// The NEW shape: the same two questions as roles of ONE window, each role handing the engine
/// its FULL eligible set — the cross-role exclusion is the window's own semantics now.
fn merged_on_play(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let _look = reveal.len();
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ROLE_A.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(crate::HeadingRef::fixture(
                                crate::PromptText::uniform("toHand"),
                            )),
                            eligible: role_a_offsets(&reveal),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ROLE_B.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(crate::HeadingRef::fixture(
                                crate::PromptText::uniform("toSecurity"),
                            )),
                            eligible: role_b_offsets(&reveal),
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &WINDOW,
            )?;
            let to_hand = sets.first().cloned().unwrap_or_default();
            let to_security = sets.get(1).cloned().unwrap_or_default();
            Ok(crate::OutcomeData::Sequence(vec![route_ops(
                batch,
                to_hand,
                to_security,
            )]))
        },
    ))
}

static SERIAL: CardDef = CardDef {
    number: "T-SERIAL",
    name: "Serialmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| serial_on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};
static MERGED: CardDef = CardDef {
    number: "T-MERGED",
    name: "Mergemon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| merged_on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

static DGM: CardDef = CardDef {
    number: "T-DGM",
    name: "Digimon A",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static TMR: CardDef = CardDef {
    number: "T-TMR",
    name: "Tamer B",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
static OPT: CardDef = CardDef {
    number: "T-OPT",
    name: "Option C",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

fn registry() -> Registry {
    Registry::new(vec![&SERIAL, &MERGED, &DGM, &TMR, &OPT])
}

/// A Main-phase board with `card` in hand and `deck` (first = bottom, last = top).
fn base(card: &str, deck: &[&str]) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].hand = vec![(card.to_string()).into()];
    g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
    g
}

fn security_cards(g: &Game) -> Vec<String> {
    g.players[0]
        .security
        .iter()
        .map(|s| s.card.number().clone())
        .collect()
}

// ── merged vs serial: the same rules, asked once ─────────────────────────────────────────────

// The merged window and the serial two-question form commit the SAME board for the same
// choices: T-DGM to the hand (role A), T-TMR to security (role B), the Option filler to the
// deck bottom. This is the spec's core constraint — merging the asking must not change any
// rule result.
#[test]
fn merged_window_matches_the_serial_questions() {
    let reg = registry();
    // Deck tail = top: offset 0 = T-DGM, offset 1 = T-TMR, offset 2 = T-OPT.
    let deck = ["T-OPT", "T-TMR", "T-DGM"];

    let mut serial = Engine::new(base("T-SERIAL", &deck), &reg);
    assert_eq!(
        serial.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Question 1 (role A): take option 0 (T-DGM).
    assert!(matches!(
        serial.decision().map(|d| &d.kind),
        Some(DecisionKind::ChooseGrouped { .. })
    ));
    assert_eq!(
        serial.answer_choice(Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    // Question 2 (role B, T-DGM excluded): take option 1 (T-TMR).
    assert_eq!(
        serial.answer_choice(Answer::Indices(vec![1])),
        StepResult::Idle
    );

    let mut merged = Engine::new(base("T-MERGED", &deck), &reg);
    assert_eq!(
        merged.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        merged.decision().map(|d| &d.kind),
        Some(DecisionKind::ChooseRevealedRoles { .. })
    ));
    assert_eq!(
        merged.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
        StepResult::Idle
    );

    let (s, m) = (serial.committed(), merged.committed());
    assert_eq!(s.players[0].hand, m.players[0].hand, "same hand");
    assert_eq!(security_cards(s), security_cards(m), "same security");
    assert_eq!(s.players[0].deck, m.players[0].deck, "same deck");
    assert_eq!(s.players[0].trash, m.players[0].trash, "same trash");
    assert_eq!(s.memory, m.memory, "same memory");
    // And both did what the effect says, not merely the same nothing.
    assert!(
        m.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"T-DGM".to_string())
    );
    assert_eq!(security_cards(m), vec!["T-TMR".to_string()]);
    assert_eq!(m.players[0].deck, vec!["T-OPT".to_string()]);
}

// ── the window's wire shape ──────────────────────────────────────────────────────────────────

// What ticket 06's frontend will read: the whole reveal as `options`, one labelled RevealRole
// per question with its own groups, the header label, and one reveal-row entry per card — the
// Option filler (in NO role's groups) marked as having passed no requirement.
#[test]
fn the_window_carries_roles_and_the_reveal_row() {
    let reg = registry();
    let mut e = Engine::new(base("T-MERGED", &["T-OPT", "T-TMR", "T-DGM"]), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("paused on the merged window");
    let DecisionKind::ChooseRevealedRoles { options, roles, .. } = &d.kind else {
        panic!("expected ChooseRevealedRoles, got {:?}", d.kind);
    };
    assert_eq!(
        options,
        &["T-DGM", "T-TMR", "T-OPT"],
        "the whole reveal, list order"
    );
    assert_eq!(roles.len(), 2);
    assert_eq!(roles[0].label, ROLE_A.text().clone());
    assert_eq!(roles[1].label, ROLE_B.text().clone());
    assert_eq!(roles[0].groups.len(), 1);
    assert_eq!(
        roles[0].groups[0].eligible,
        vec![0],
        "role A: the Digimon only"
    );
    assert_eq!((roles[0].groups[0].min, roles[0].groups[0].max), (1, 1));
    assert_eq!(
        roles[1].groups[0].eligible,
        vec![0, 1],
        "role B: Digimon or Tamer"
    );
    assert_eq!(
        d.prompt.label.as_ref(),
        Some(WINDOW.text()),
        "the header label"
    );
    // The reveal row: every card is a tile with an option slot; only the Option filler failed
    // every role's requirement.
    assert_eq!(d.prompt.revealed.len(), 3);
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.option_index)
            .collect::<Vec<_>>(),
        vec![Some(0), Some(1), Some(2)]
    );
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.unavailable)
            .collect::<Vec<_>>(),
        vec![false, false, true],
        "the Option filler passed no role's requirement"
    );
}

// ── engine-side validation through the public resume path ────────────────────────────────────

// The exclusivity MUTATION TARGET: one card taken by two roles must be rejected — the answer
// is dropped and the same window re-asked, exactly like every other invalid answer. Remove the
// `!taken.contains` filter in `valid_roles` and this test goes red (the double-take resolves).
#[test]
fn a_card_taken_by_two_roles_is_rejected_and_the_window_reasked() {
    let reg = registry();
    let mut e = Engine::new(base("T-MERGED", &["T-OPT", "T-TMR", "T-DGM"]), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Option 0 (T-DGM) is eligible for BOTH roles — but one card satisfies at most one role.
    assert_eq!(
        e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![0]])),
        StepResult::AwaitDecision,
        "the double-take must not resolve"
    );
    assert!(
        matches!(
            e.decision().map(|d| &d.kind),
            Some(DecisionKind::ChooseRevealedRoles { .. })
        ),
        "the same window is re-asked"
    );
    // A disjoint answer resolves, and the double-take left no trace.
    assert_eq!(
        e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"T-DGM".to_string())
    );
    assert_eq!(security_cards(c), vec!["T-TMR".to_string()]);
}

// A role whose only candidate an earlier role took accepts ONLY the empty set — the serial
// form's second question would have auto-skipped over its recomputed empty candidates, and the
// merged window must reproduce that do-what-you-can outcome, not dead-lock on the role's min.
#[test]
fn a_role_drained_by_an_earlier_role_accepts_only_empty() {
    let reg = registry();
    let mut e = Engine::new(base("T-MERGED", &["T-DGM"]), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Role A is mandatory (min 1 with a candidate): skipping it to feed role B is illegal —
    // exactly as the serial form forced question 1 first.
    assert_eq!(
        e.answer_choice(Answer::RoleIndices(vec![vec![], vec![0]])),
        StepResult::AwaitDecision
    );
    // Role A takes the only card; role B is drained and must answer empty.
    assert_eq!(
        e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![]])),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"T-DGM".to_string())
    );
    assert!(security_cards(c).is_empty(), "role B took nothing");
}

// Malformed answers — wrong arity, out-of-range index, the wrong Answer variant — are all
// dropped and re-asked, never a panic, never a partial application.
#[test]
fn malformed_answers_are_dropped_and_reasked() {
    let reg = registry();
    let mut e = Engine::new(base("T-MERGED", &["T-OPT", "T-TMR", "T-DGM"]), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    for bad in [
        Answer::RoleIndices(vec![vec![0]]), // arity: one set for two roles
        Answer::RoleIndices(vec![vec![0], vec![9]]), // out-of-range option index
        Answer::RoleIndices(vec![vec![2], vec![1]]), // an index outside role A's groups
        Answer::Indices(vec![0]),           // the wrong Answer variant
    ] {
        assert_eq!(
            e.answer_choice(bad),
            StepResult::AwaitDecision,
            "must be rejected"
        );
        assert!(matches!(
            e.decision().map(|d| &d.kind),
            Some(DecisionKind::ChooseRevealedRoles { .. })
        ));
    }
    assert_eq!(
        e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
        StepResult::Idle
    );
}

// No role has a candidate (nothing revealed) → the window never pauses, mirroring the serial
// questions' own auto-skip. The effect commits as a no-op instead of stranding the action.
#[test]
fn an_empty_reveal_skips_the_window() {
    let reg = registry();
    let mut e = Engine::new(base("T-MERGED", &[]), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle,
        "no candidates → no pause"
    );
    let c = e.committed();
    assert!(c.players[0].hand.is_empty());
    assert!(security_cards(c).is_empty());
}

// One role empty does NOT skip the window: only ALL roles empty may auto-skip. A Tamer-only
// reveal leaves role A (Digimon) with no candidate, yet role B must still be asked — the
// serial form would have auto-skipped question 1 and still paused on question 2.
#[test]
fn one_empty_role_still_pauses_for_the_other() {
    let reg = registry();
    let mut e = Engine::new(base("T-MERGED", &["T-TMR"]), &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision,
        "role B has a candidate → the window must pause"
    );
    // Role A is empty (min capped to 0) and can only answer empty; role B takes the Tamer.
    assert_eq!(
        e.answer_choice(Answer::RoleIndices(vec![vec![], vec![0]])),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(c.players[0].hand.is_empty(), "the empty role added nothing");
    assert_eq!(security_cards(c), vec!["T-TMR".to_string()]);
}

// ── the validator's own truth table (the pure function, every edge) ──────────────────────────

#[test]
fn valid_roles_truth_table() {
    use crate::ctx::valid_roles;
    let role = |eligible: Vec<usize>, min: u8, max: u8| RevealRole {
        label: PromptText::uniform("r"),
        groups: vec![PickGroup {
            label: GroupLabel::Text(crate::PromptText::uniform("g")),
            eligible,
            min,
            max,
        }],
    };
    // Role X: {0,2} pick 1; role Y: {0,1,2} pick 1 (overlapping).
    let roles = vec![role(vec![0, 2], 1, 1), role(vec![0, 1, 2], 1, 1)];
    let ok = |sets: &[Vec<usize>]| valid_roles(sets, &roles, 3);
    assert!(ok(&[vec![0], vec![1]]));
    assert!(ok(&[vec![2], vec![0]]));
    assert!(!ok(&[vec![0]]), "arity: one set per role");
    assert!(!ok(&[vec![0], vec![1], vec![]]), "arity: no extra sets");
    assert!(!ok(&[vec![5], vec![1]]), "out of range");
    assert!(
        !ok(&[vec![1], vec![0]]),
        "an index outside the role's groups"
    );
    assert!(!ok(&[vec![0], vec![1, 2]]), "over a group's max");
    assert!(!ok(&[vec![], vec![1]]), "under a satisfiable min");
    assert!(!ok(&[vec![0], vec![0]]), "cross-role exclusivity");
    assert!(
        !ok(&[vec![2], vec![2]]),
        "cross-role exclusivity, either card"
    );
    // Drained: both roles want the one card — the later role caps at its emptied pool.
    let drained = vec![role(vec![0], 1, 1), role(vec![0], 1, 1)];
    assert!(valid_roles(&[vec![0], vec![]], &drained, 1));
    assert!(!valid_roles(&[vec![0], vec![0]], &drained, 1));
    assert!(!valid_roles(&[vec![], vec![0]], &drained, 1));
}

// ── serde: the additive-only Answer discipline ───────────────────────────────────────────────

// `answers` persist inside a Continuation, so the new variant must round-trip and must not
// disturb how the existing variants read — an old save (no RoleIndices anywhere) keeps loading.
#[test]
fn role_indices_answer_round_trips_and_stays_additive() {
    let answers = vec![
        Answer::Iids(vec![3]),
        Answer::Indices(vec![0, 2]),
        Answer::Number(1),
        Answer::Bool(true),
        Answer::RoleIndices(vec![vec![0], vec![], vec![1, 2]]),
    ];
    let json = serde_json::to_string(&answers).expect("serialize");
    let back: Vec<Answer> = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(answers, back);
    // The wire spelling old code would choke on — pinned so a rename shows up as what it is:
    // a Continuation-format break, not a refactor.
    assert!(
        json.contains("\"RoleIndices\":[[0],[],[1,2]]"),
        "json = {json}"
    );
}
