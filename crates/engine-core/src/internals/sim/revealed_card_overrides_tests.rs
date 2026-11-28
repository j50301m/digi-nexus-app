//! What a card is while a reveal is looking at it.
//!
//! Two cards say their identity changes while they are revealed from the deck, and for years
//! neither did anything: the reveal path read the printed `CardDef`, so nobody ever asked. These
//! pin both halves — the clause now works where it says it does, and nowhere else. The second half
//! is the one that matters: a name alias that leaked out of the reveal would make an opponent's
//! "delete 1 [Omnimon]" hit a card that is not Omnimon.

use crate::*;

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

/// Q2826, the reported case. BT3-051 Dokugumon reveals 3 and adds "1 level 5 and 1 level 6".
/// BT17-068 prints Lv.5 and is "also treated as level 6 while revealed from the deck", so it must
/// be offered for the Lv.6 pick.
#[test]
fn a_card_treated_as_another_level_while_revealed_can_be_taken_as_that_level() {
    let reg = Registry::new(crate::cards::all_cards());
    // Deck tail = top, so the reveal turns up ST1-09 (Lv.5), BT17-068 (Lv.5 AND, while revealed,
    // Lv.6) and ST1-03. Nothing here is a printed Lv.6, so the second pick can only be offered a
    // card if the reveal-scoped level is being read.
    let mut g = base(&["ST1-03", "BT17-068", "ST1-09"]);
    g.players[0].hand = vec!["BT3-051".into()];
    let mut e = Engine::new(g, &reg);

    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Merged the two adds into one window; the Lv.6 question is now the second ROLE.
    let d = e.decision().expect("the merged reveal window");
    let DecisionKind::ChooseRevealedRoles { options, roles, .. } = &d.kind else {
        panic!("the merged roles window, got {:?}", d.kind);
    };
    let ix = options
        .iter()
        .position(|c| c == "BT17-068")
        .expect("メフィスモン is among the revealed cards");
    let lv6 = roles.get(1).expect("the level 6 role");
    assert!(
        lv6.groups.iter().any(|g| g.eligible.contains(&ix)),
        "the Lv.5 メフィスモン is offered as a level 6 while revealed, eligible were {:?}",
        lv6.groups
    );
}

/// "ALSO treated as level 6" — it does not stop being level 5. An effect looking for a level 5
/// must still find it, or the clause has cost the card something instead of giving it something.
#[test]
fn the_extra_level_is_additive_not_a_replacement() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03", "ST1-03", "BT17-068"]); // Mephistomon on top
    g.players[0].hand = vec!["BT3-051".into()];
    let mut e = Engine::new(g, &reg);

    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let d = e.decision().expect("the merged reveal window");
    let DecisionKind::ChooseRevealedRoles { options, roles, .. } = &d.kind else {
        panic!("the merged roles window, got {:?}", d.kind);
    };
    let ix = options
        .iter()
        .position(|c| c == "BT17-068")
        .expect("メフィスモン is among the revealed cards");
    let lv5 = roles.first().expect("the level 5 role");
    assert!(
        lv5.groups.iter().any(|g| g.eligible.contains(&ix)),
        "still a level 5 while revealed, eligible were {:?}",
        lv5.groups
    );
}

/// Q2543: BT15-060 Omekamon answers to [Omnimon] while revealed. BT9-020 reveals the top 5 and
/// adds 1 card with [Omnimon] in its name.
#[test]
fn a_reveal_scoped_name_alias_is_matched_by_a_name_filter() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03", "ST1-03", "ST1-03", "ST1-03", "BT15-060"]);
    g.players[0].hand = vec!["BT9-020".into()];
    g.players[0].battle.push(on_field(1, "BT9-020"));
    let mut e = Engine::new(g, &reg);

    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the add-1-[オメガモン] pick pauses"
    );
    let d = e.decision().expect("a decision is open");
    // BT9-020 asks both adds as one merged window; the [Garurumon]/[Omnimon] group is
    // the one whose eligibility the alias decides.
    let DecisionKind::ChooseRevealedRoles { options, roles, .. } = &d.kind else {
        panic!("the merged roles window, got {:?}", d.kind);
    };
    let ix = options
        .iter()
        .position(|c| c == "BT15-060")
        .expect("オメカモン is among the revealed cards");
    let name_group = roles
        .iter()
        .flat_map(|role| role.groups.iter())
        .find(|g| matches!(&g.label, GroupLabel::Text(t) if t.ja.contains("ガルルモン")))
        .expect("the name group is offered at all");
    assert!(
        name_group.eligible.contains(&ix),
        "オメカモン answers to [Omnimon] while revealed; eligible were {:?}",
        name_group.eligible
    );
}

/// 🔴 The red line. The alias exists ONLY while the card is revealed from the deck. On the field
/// it is Omekamon, and an opponent's "delete 1 [Omnimon]" must not reach it — which is exactly
/// what a static `also_named` would have done.
#[test]
fn the_name_alias_does_not_leak_onto_the_field() {
    let reg = Registry::new(crate::cards::all_cards());
    let def = reg.get("BT15-060").expect("オメカモン is registered");
    assert!(
        !crate::card_def::name_is(def, "オメガモン"),
        "on the field / in hand / in the trash, this card is not [オメガモン]"
    );
    assert!(
        !crate::card_def::name_contains(def, "オメガモン"),
        "and it does not even contain the name — `also_named` would have made both true"
    );
    assert!(
        !def.also_named.contains(&"オメガモン"),
        "the alias must never be declared as a static one"
    );
}

/// The red line again, asked the way the ENGINE asks it. Every hand / trash / board / digivolution
/// read hands its predicate a `&CardDef` — that is the carrier for a card nobody is revealing — so
/// the question that decides whether an opponent's "delete 1 [Omnimon]" reaches Omekamon is
/// `CardFacts::name_is` on the definition. Same physical card, four zones, and only the one being
/// revealed from a deck answers yes.
#[test]
fn the_name_alias_is_invisible_to_every_carrier_but_the_reveal() {
    let reg = Registry::new(crate::cards::all_cards());
    let def = reg.get("BT15-060").expect("オメカモン is registered");

    // FIELD / HAND / TRASH all read the printed definition, directly or through the blanket
    // `impl CardFacts for &T` a `.filter(pred)` hands out.
    assert!(
        !CardFacts::matches_name(def, &crate::NameRef::test_exact("オメガモン")),
        "not [オメガモン] off-reveal"
    );
    assert!(!CardFacts::matches_name(
        def,
        &crate::NameRef::test_contains("オメガモン")
    ));
    assert!(
        !CardFacts::matches_name(&def, &crate::NameRef::test_exact("オメガモン")),
        "nor through `&&CardDef`"
    );

    // Put one copy in each of those zones AND one on top of the deck: only the deck one is
    // [Omnimon], and it is [Omnimon] only because a reveal is looking at it.
    let mut g = base(&["BT15-060"]);
    g.players[0].hand = vec!["BT15-060".into()];
    g.players[0].trash = vec!["BT15-060".into()];
    g.players[0].battle.push(on_field(1, "BT15-060"));
    for (zone, cards) in [("hand", &g.players[0].hand), ("trash", &g.players[0].trash)] {
        for c in cards.iter() {
            let d = reg.get(c).expect("registered");
            assert!(
                !CardFacts::matches_name(d, &crate::NameRef::test_exact("オメガモン")),
                "a card sitting in the {zone} is never [オメガモン]"
            );
        }
    }
    // The field carrier is now the LIVE view — with no override on the instance it
    // still answers from the print, and the reveal-scoped alias still does not reach it.
    assert!(
        crate::query_board(&g, 0, |board| {
            let top = crate::cards::common::top_card_def(board, &reg, 1)
                .expect("the field instance has a top card");
            !CardFacts::matches_name(&top, &crate::NameRef::test_exact("オメガモン"))
        })
        .expect("board query settles"),
        "nor is the one on the field"
    );

    let revealed = crate::revealed::reveal_fixture(&g, &reg, 0, 1);
    assert!(
        revealed[0].name_is("オメガモン"),
        "the deck one is [Omnimon] — that is the whole clause"
    );
}

/// §「約束」: "從卡組被翻開" — a SECURITY reveal is not a deck reveal. The accessor only ever
/// reads the deck, so a card sitting in security cannot pick the alias up no matter what turns it
/// face up.
#[test]
fn the_override_does_not_reach_a_security_reveal() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03"]); // an ordinary card on the deck top
    g.players[0].security = vec!["BT15-060".into(), "BT17-068".into()];

    let revealed = crate::revealed::reveal_fixture(&g, &reg, 0, 5);
    assert_eq!(
        revealed.len(),
        1,
        "only the DECK is revealed, never security"
    );
    assert!(!revealed[0].name_is("オメガモン"));

    // And the security cards themselves are read as printed, whoever turns them up.
    for sc in &g.players[0].security {
        let d = reg.get(&sc.card).expect("registered");
        assert!(!CardFacts::matches_name(
            d,
            &crate::NameRef::test_exact("オメガモン")
        ));
        assert!(
            !CardFacts::is_level(d, 6),
            "a security card is never the reveal-scoped level"
        );
    }
}

/// §「使用者故事」6: the clause says 「デッキから」/"from the deck" with no owner, so it holds when
/// the OPPONENT's effect reveals YOUR deck (the owned reveal batch). The accessor
/// takes the player explicitly for exactly this reason.
#[test]
fn the_override_applies_when_an_opponent_reveals_your_deck() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = base(&["ST1-03"]);
    g.players[1].deck = vec!["BT17-068".into(), "BT15-060".into()]; // tail = top

    let mine = crate::revealed::reveal_fixture(&g, &reg, 0, 1);
    assert!(
        !mine[0].name_is("オメガモン"),
        "my own top card is unrelated"
    );

    let theirs = crate::revealed::reveal_fixture(&g, &reg, 1, 2);
    assert!(
        theirs[0].name_is("オメガモン"),
        "offset 0 of the OPPONENT's deck is オメカモン, and the clause is owner-agnostic"
    );
    assert!(
        theirs[1].is_level(6),
        "and メフィスモン under it is a Lv.6 there too"
    );
}

/// The same red line for the level: outside a reveal, Mephistomon is a Lv.5 and nothing else.
#[test]
fn the_extra_level_does_not_leak_outside_the_reveal() {
    let reg = Registry::new(crate::cards::all_cards());
    let def = reg.get("BT17-068").expect("メフィスモン is registered");
    assert_eq!(def.level, 5, "the printed level is untouched");
    assert_eq!(
        def.revealed_also_level,
        Some(6),
        "and the extra one lives in the reveal-scoped field, not in `level`"
    );
}

/// Two copies of the SAME card in one reveal are not interchangeable once an earlier pick has
/// taken one. The dialog used to work out "which revealed cards may I take" by matching card
/// NUMBERS against the pick's options, so it drew both copies as available while only the second
/// one was — the card-number answer cannot distinguish them. The prompt now carries the eligible
/// POSITIONS, which can.
/// Which POSITIONS in the reveal the pick is offering — the question `revealed_eligible` used to
/// answer directly, now derived from each entry's `option_index`.
fn offered(revealed: &[RevealedView]) -> Vec<usize> {
    revealed
        .iter()
        .enumerate()
        .filter(|(_, r)| r.option_index.is_some())
        .map(|(i, _)| i)
        .collect()
}

#[test]
fn a_second_pick_marks_only_the_copy_that_is_still_available() {
    // A Digimon that satisfies BOTH of BT19-017's slots ([Sea Animal] AND [LIBERATOR]) — no
    // printed card does, and the overlap is what makes the two copies confusable.
    static DUAL: CardDef = CardDef {
        number: "T-DUAL",
        name: "Dualmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL, crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The serial two-question shape (SEA then LIBERATOR) as a local effect — BT19-017 used to ask
    // it; merged that card into one window, and the serial path this test pins survives
    // through BT12-086 and every single-question pick after a reveal.
    static SERIAL_Q: PromptRef =
        PromptRef::new("serial add", "serial add", "serial add", "serial add");
    fn serial_sea_then_liberator(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::reveal(
            ctx.controller,
            3,
            RevealRemainder::DeckBottom,
            move |ctx, batch| {
                let reveal = ctx.revealed(&batch);
                let sea = crate::cards::common::pick_one_revealed_where(
                    ctx,
                    &reveal,
                    |r| r.has_trait("Aqua") || r.has_trait("水棲哺乳類型"),
                    &SERIAL_Q,
                )?;
                let lib = crate::cards::common::pick_one_revealed_where(
                    ctx,
                    &reveal,
                    |r| Some(r.offset) != sea && r.has_trait("リベレイター"),
                    &SERIAL_Q,
                )?;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::RouteRevealed {
                        batch,
                        routes: vec![crate::RevealRouteData::Hand(
                            sea.into_iter().chain(lib).collect(),
                        )],
                        rest: RevealRemainder::DeckBottom,
                    },
                ]))
            },
        ))
    }
    static SERIAL_CARD: CardDef = CardDef {
        number: "T-SERIAL340",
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
                run: |ctx| serial_sea_then_liberator(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&SERIAL_CARD, &DUAL, &PLAIN]);
    // Deck tail = top, so the reveal turns up DUAL (offset 0), DUAL (1), PLAIN (2).
    let mut g = base(&["T-PLAIN", "T-DUAL", "T-DUAL"]);
    g.players[0].hand = vec!["T-SERIAL340".into()];
    let mut e = Engine::new(g, &reg);

    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Slot 1 ([Aqua]/[Sea Animal]) offers both copies; take the deck-top one.
    let d = e.decision().expect("the first add pauses");
    assert_eq!(
        offered(&d.prompt.revealed),
        vec![0, 1],
        "both copies qualify for the first slot"
    );
    e.answer_choice(Answer::Indices(vec![0]));

    let d = e.decision().expect("the [LIBERATOR] add follows");
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.card.clone())
            .collect::<Vec<_>>(),
        vec![
            "T-DUAL".to_string(),
            "T-DUAL".to_string(),
            "T-PLAIN".to_string()
        ],
        "the player still sees all three"
    );
    assert_eq!(
        offered(&d.prompt.revealed),
        vec![1],
        "only the copy the first slot did NOT take is still available"
    );
}

/// A "reveal 3" on a 2-card deck reveals 2 — the truncation every reveal card used to write for
/// itself, now in one place, where it cannot underflow.
#[test]
fn a_reveal_never_looks_past_the_end_of_the_deck() {
    let reg = Registry::new(crate::cards::all_cards());
    let g = base(&["ST1-03", "ST1-11"]);
    assert_eq!(crate::revealed::reveal_fixture(&g, &reg, 0, 5).len(), 2);
    assert_eq!(crate::revealed::reveal_fixture(&g, &reg, 0, 0).len(), 0);
    // An out-of-range player id is a no-op, never an index panic.
    assert_eq!(crate::revealed::reveal_fixture(&g, &reg, 9, 3).len(), 0);
}
