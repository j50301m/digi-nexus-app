//! "did this question filter the reveal, and did this card fail?"
//!
//! The dialog used to answer that by looking at `option_index`, which is not the same question and
//! gets both families wrong in opposite directions:
//!
//! - a GROUPED pick offers every revealed card as a tile, so every one has an `option_index` — the
//!   card an earlier question already took sits there greyed out and unexplained;
//! - a CONTEXT-ONLY row offers none of them, so all of them would be stamped "doesn't
//!   qualify" — a test that never ran.
//!
//! `RevealedView::unavailable` is the engine's own answer, and the reveal entry points are split by
//! name (`with_revealed` vs `with_revealed_filtered`) so a caller cannot leave it to inference.

use crate::*;

fn base(deck: &[&str]) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
    g
}

/// The serial two-question shape this spec's `taken`/`unavailable` marks were built for: reveal 3
/// and ask twice, first for a card whose name contains [Greymon]/[Omnimon], then for an
/// [X Antibody] card among the REST. BT9-012 "Greymon (X Antibody)" satisfies both, so taking it
/// first removes it from the second question — the exact card that used to sit greyed out with
/// nothing said about it.
///
/// This used to drive BT9-008; merged that card's two questions into one window, so the
/// serial shape survives here as a local effect — it is still a live engine path (BT12-086 keeps
/// two questions by conditional dependency, and any single-question pick after a reveal shows the
/// same marks), and this pins its display contract.
fn serial_two_adds(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let name_offsets = crate::cards::common::revealed_offsets_where(&reveal, |d| {
                d.name_contains("グレイモン") || d.name_contains("オメガモン")
            });
            let name_chosen = ctx.pick_grouped_from_revealed_prompt(
                &reveal,
                vec![RevealGroup {
                    label: GroupLabel::Text(crate::HeadingRef::fixture(
                        crate::PromptText::uniform("greymonOmnimonName"),
                    )),
                    eligible: name_offsets,
                    min: 1,
                    max: 1,
                }],
                &SERIAL_Q,
            )?;
            let xab_offsets: Vec<DeckOffset> =
                crate::cards::common::revealed_offsets_where(&reveal, |d| {
                    d.effective_traits().any(|t| t == "X抗体")
                })
                .into_iter()
                .filter(|o| !name_chosen.contains(o))
                .collect();
            let xab_chosen = ctx.pick_grouped_from_revealed_prompt(
                &reveal,
                vec![RevealGroup {
                    label: GroupLabel::Text(crate::HeadingRef::fixture(
                        crate::PromptText::uniform("xAntibody"),
                    )),
                    eligible: xab_offsets,
                    min: 1,
                    max: 1,
                }],
                &SERIAL_Q,
            )?;
            let mut to_hand_offsets = name_chosen;
            to_hand_offsets.extend(xab_chosen);
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::RouteRevealed {
                    batch,
                    routes: vec![crate::RevealRouteData::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                },
            ]))
        },
    ))
}

static SERIAL_Q: PromptRef = PromptRef::new("serial add", "serial add", "serial add", "serial add");
static SERIAL_CARD: CardDef = CardDef {
    number: "T-SERIAL347",
    name: "Serialmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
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
            run: |ctx| serial_two_adds(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn a_grouped_second_question_says_the_first_one_took_that_card() {
    let mut cards = crate::cards::all_cards();
    cards.push(&SERIAL_CARD);
    let reg = Registry::new(cards);
    // `reveal_top` reads the deck TAIL as the top, so the reveal is BT9-012 / BT9-011 / ST1-03.
    let mut g = base(&["ST1-03", "BT9-011", "BT9-012"]);
    g.players[0].hand = vec!["T-SERIAL347".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );

    // Question 1 — the [Greymon]-name pick. Take BT9-012, which is also an [X Antibody].
    let d = e.decision().expect("the name pick pauses");
    let name_slot = d
        .prompt
        .revealed
        .iter()
        .position(|r| r.card == "BT9-012")
        .expect("BT9-012 is on the row");
    let opt = d.prompt.revealed[name_slot]
        .option_index
        .expect("and it is on offer");
    assert!(
        !d.prompt.revealed[name_slot].unavailable && !d.prompt.revealed[name_slot].taken,
        "on the first question nothing has been taken and this card is in the group"
    );
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![opt])),
        StepResult::AwaitDecision
    );

    // Question 2 — the [X Antibody] pick, over what is left.
    let d = e.decision().expect("the X-Antibody pick pauses");
    let taken = &d.prompt.revealed[name_slot];
    assert_eq!(taken.card, "BT9-012");
    assert!(taken.taken, "the engine recorded what question 1 consumed");
    assert!(
        taken.unavailable,
        "and this question is not offering it — without this the tile is greyed out in silence"
    );
    assert!(
        taken.option_index.is_some(),
        "a grouped pick tiles the WHOLE reveal, so `option_index` is present here — which is \
         exactly why it could never have carried this fact"
    );
    assert!(
        d.prompt
            .revealed
            .iter()
            .any(|r| r.card == "BT9-011" && !r.unavailable),
        "the remaining X-Antibody card is still on offer"
    );
}

/// The busiest of the four entry points, and the one the other three tests walk PAST rather than
/// into: `pick_from_revealed_counted` (~69 direct card callers). BT7-105 reveals 3 and offers the
/// black Digimon costing 4 or less among them; the ones that don't qualify really were tested.
///
/// Without this, changing that call site back to `tested: None` — regressing the highest-traffic
/// reveal pick to "no filter ran" — leaves the whole suite green.
#[test]
fn a_counted_pick_over_the_reveal_labels_what_its_filter_rejected() {
    let reg = Registry::new(crate::cards::all_cards());
    // Deck TAIL is the top: the reveal is ST5-02 (black, cost 2 — qualifies) / ST1-03 / ST1-03.
    let mut g = base(&["ST1-03", "ST1-03", "ST5-02"]);
    g.players[0].hand = vec!["BT7-105".into()];
    // §4-22: using a black Option needs a black Digimon or Tamer on the field.
    g.players[0].battle.push(Instance {
        iid: 1,
        stack: vec!["ST5-02".into()],
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    });
    let mut e = Engine::new(g, &reg);
    // BT7-105 is an Option: it is USED from the hand, not played (§9-1).
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::AwaitDecision
    );
    // The optional pick directly carries the whole reveal.
    assert!(matches!(
        e.decision().map(|d| d.kind.selection_kind().clone()),
        Some(DecisionKind::ChooseCards { min: 0, max: 1, .. })
    ));

    let d = e.decision().expect("the counted pick pauses");
    let rejected: Vec<_> = d
        .prompt
        .revealed
        .iter()
        .filter(|r| r.unavailable)
        .map(|r| r.card.clone())
        .collect();
    assert_eq!(
        rejected,
        vec!["ST1-03".to_string(), "ST1-03".to_string()],
        "the two red Digimon were tested against 'black, cost 4 or less' and failed"
    );
    assert!(
        d.prompt
            .revealed
            .iter()
            .any(|r| r.card == "ST5-02" && !r.unavailable && r.option_index.is_some()),
        "the one that passed is on offer and unlabelled"
    );
}

/// The opposite direction. BT14-064 filters the reveal and only then asks its gate, so the cards
/// that failed the filter really did fail one and saying so is correct. A rule that keyed off the
/// FUNCTION ("a gate never filters") would erase this true label.
#[test]
fn a_gate_that_filtered_first_keeps_saying_which_cards_failed() {
    let reg = Registry::new(crate::cards::all_cards());
    // BT14-064's gate accepts green Lv.3 or lower Digimon; ST1-03 (red Lv.4) fails it.
    let mut g = base(&["ST1-03", "ST1-03", "BT14-060"]);
    g.players[0].hand = vec!["BT14-064".into()];
    g.memory = 8;
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the play gate pauses");
    assert_eq!(d.prompt.revealed.len(), 3, "all three ride the gate");
    assert!(
        d.prompt.revealed.iter().any(|r| r.unavailable),
        "a card that failed the filter is labelled as having failed it"
    );
    assert!(
        d.prompt.revealed.iter().any(|r| !r.unavailable),
        "and the one that passed is not"
    );
}

///  family, held in place. BT16-065 reveals three cards only to derive a play-cost cap
/// and then asks about the BOARD — nothing in the reveal was tested, so no tile may claim to have
/// failed a test. This is the assertion that fails if `unavailable` is ever re-derived from a
/// missing `option_index`: all three tiles lack one, and all three are innocent.
///
/// Same board as `reveal_prompt_provenance_tests::a_cap_taken_from_the_reveal_shows_the_cards_it_came_from`.
#[test]
fn a_reveal_that_only_explains_the_question_labels_nothing() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03", "ST1-03", "BT11-068"]);
    g.players[0].hand = vec!["BT16-065".into()];
    for (iid, card) in [(1, "ST1-03"), (2, "BT11-068")] {
        g.players[1].battle.push(Instance {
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
        });
    }
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the delete pick pauses");
    assert_eq!(d.prompt.revealed.len(), 3);
    assert!(
        d.prompt.revealed.iter().all(|r| r.option_index.is_none()),
        "the pick is over the board — none of the revealed cards is an option"
    );
    assert!(
        d.prompt.revealed.iter().all(|r| !r.unavailable),
        "and none of them was ever tested against a filter, so none may say it failed one"
    );
}
