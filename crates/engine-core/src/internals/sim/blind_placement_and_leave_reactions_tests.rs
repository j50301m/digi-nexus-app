//! (EX10) mechanism tests. Each builds throwaway `CardDef` statics exercising the new
//! engine primitives and drives them through the REAL engine path (`Engine::act` / `resume`),
//! failing if the mechanism is reverted. Mirrors `ascension_and_link_provenance_tests.rs`.
//!
//! NEW-1  `When::LinkCardsTrashed` (self/host) + `When::AnyLinkCardsTrashed` (owner board) — the
//!        reactive "when effects trash link cards" trigger, emitted once per `Op::TrashLinks`/
//!        `Op::TrashLinkAt` (EX10-030 Cometmon / EX10-062 Yujin Ozora).
//! NEW-2  `CardDef::absorbs_all_turns_effects_of_trait_level` — DarknessBagramon gains only the
//!        `[All Turns]` boxes (not `[On Play]`) of a Lv6 [Bagra Army] under-card.
//! NEW-3  `Op::BlindPlaceOpponentHandCardUnder` — a blind opp-hand card placed FACE UP under an
//!        opponent Digimon (bottom digivolution card) or Tamer.

use crate::*;

fn on_field(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 0;
    g.next_iid = 100;
    g
}

// A plain Appmon link card (no effects of its own).
static LINK: CardDef = CardDef {
    number: "T-LINK",
    name: "T-LINK",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::APPMON],
    ..CardDef::EMPTY
};

// A p0 Tamer whose [Main] trashes link-card index 0 off battle iid 1.
static LINK_TRASHER: CardDef = CardDef {
    number: "T-LTRASH",
    name: "T-LTRASH",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashLinkAt {
                        iid: ctx.game.test_reference(1),
                        index: 0,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// ═══════════════════════════ NEW-1: LinkCardsTrashed (self/host) ═══════════════════════════

// A host Digimon whose own `[All Turns]` `When::LinkCardsTrashed` reacts by gaining 2 memory.
static SELF_HOST: CardDef = CardDef {
    number: "T-SELFHOST",
    name: "T-SELFHOST",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::APPMON],
    effects: &[Effect::new(
        When::LinkCardsTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn new1_self_host_reacts_to_own_link_trashed() {
    let reg = Registry::new(vec![&SELF_HOST, &LINK, &LINK_TRASHER]);
    let mut g = main_game();
    let mut host = on_field(1, &["T-SELFHOST"]);
    host.links = vec!["T-LINK".into()];
    g.players[0].battle.push(host);
    g.players[0].battle.push(on_field(2, &["T-LTRASH"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("host");
    assert!(host.links.is_empty(), "the link card was trashed");
    assert!(
        c.players[0].trash.iter().any(|x| x == "T-LINK"),
        "link went to trash"
    );
    assert_eq!(
        c.memory, 2,
        "the host's LinkCardsTrashed reactor gained 2 memory"
    );
}

// ═══════════════════════════ NEW-1: AnyLinkCardsTrashed (owner board) ═══════════════════════════

// A p0 Tamer board observer: `[All Turns]` `When::AnyLinkCardsTrashed` gains 3 memory.
static BOARD_OBS: CardDef = CardDef {
    number: "T-BOARDOBS",
    name: "T-BOARDOBS",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::AnyLinkCardsTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 3,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A plain host with a link but NO self-reactor (only the board observer should fire).
static PLAIN_HOST: CardDef = CardDef {
    number: "T-PLAINHOST",
    name: "T-PLAINHOST",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::APPMON],
    ..CardDef::EMPTY
};

#[test]
fn new1_board_observer_reacts_to_your_link_trashed() {
    let reg = Registry::new(vec![&PLAIN_HOST, &BOARD_OBS, &LINK, &LINK_TRASHER]);
    let mut g = main_game();
    let mut host = on_field(1, &["T-PLAINHOST"]);
    host.links = vec!["T-LINK".into()];
    g.players[0].battle.push(host);
    g.players[0].battle.push(on_field(2, &["T-LTRASH"]));
    g.players[0].battle.push(on_field(3, &["T-BOARDOBS"]));
    // An OPPONENT copy of the observer must NOT fire (owner-scoped sweep).
    g.players[1].battle.push(on_field(10, &["T-BOARDOBS"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.memory, 3,
        "only the p0 board observer fired (+3); the p1 copy did not (owner-scoped)"
    );
}

// ═══════════════════════════ NEW-2: absorb [All Turns] of a Lv6-trait under-card ═══════════════════════════

// A Lv6 [Bagra Army] under-card with TWO top boxes: an `[On Play]` (must NOT be absorbed) and an
// `[All Turns]` `When::WhenOpponentDigivolvesOrStackAdded` (MUST be absorbed).
static LV6_UNDER: CardDef = CardDef {
    number: "T-LV6UNDER",
    name: "T-LV6UNDER",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    traits: &[crate::TypeTrait::BAGRA_ARMY],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 5,
                        },
                    ]))
                },
            },
        ),
        Effect::new(
            When::WhenOpponentDigivolvesOrStackAdded,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 7,
                        },
                    ]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

// The carrier absorbs the `[All Turns]` effects of its Lv6 [Bagra Army] under-cards.
static ABSORBER: CardDef = CardDef {
    number: "T-ABSORBER",
    name: "T-ABSORBER",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    traits: &[crate::TypeTrait::BAGRA_ARMY],
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Traits {
            traits: &["バグラ軍"],
            level: Some(6),
        },
        subset: EffectSubset::AllTurns,
    }],
    ..CardDef::EMPTY
};

// A p0 Tamer whose [Main] places its own hand card under the OPPONENT's Digimon (iid 10) — the
// under-add fires `WhenOpponentDigivolvesOrStackAdded` for p0's absorbing carrier.
static OPP_STACK_ADDER: CardDef = CardDef {
    number: "T-OPPADD",
    name: "T-OPPADD",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceHandCardUnderAsDigivolution {
                        host: ctx.game.test_reference(10),
                        hand_index: 0,
                        bottom: true,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

static FILL: CardDef = CardDef {
    number: "T-FILL",
    name: "T-FILL",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

#[test]
fn new2_absorbs_only_all_turns_box_of_lv6_trait_under_card() {
    let reg = Registry::new(vec![&ABSORBER, &LV6_UNDER, &OPP_STACK_ADDER, &FILL]);
    let mut g = main_game();
    // p0 carrier (iid 1) with the Lv6 [Bagra Army] under-card buried below it.
    g.players[0]
        .battle
        .push(on_field(1, &["T-LV6UNDER", "T-ABSORBER"]));
    g.players[0].battle.push(on_field(2, &["T-OPPADD"]));
    // p1 (opponent) Digimon whose stack will grow; its owner's hand supplies the placed card.
    g.players[1].battle.push(on_field(10, &["T-FILL"]));
    g.players[1].hand = vec!["T-FILL".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    // Only the absorbed [All Turns] box fired (+7). The [On Play] box was NOT absorbed (and could not
    // fire here anyway) — memory is exactly 7, never 12.
    assert_eq!(
        c.memory, 7,
        "carrier gained the absorbed [All Turns] box (+7); the [On Play] box (+5) was not absorbed"
    );
}

#[test]
fn new2_wrong_level_under_card_not_absorbed() {
    // Same setup but the under-card is Lv5 (spec wants Lv6) → nothing absorbed, no +7.
    static LV5_UNDER: CardDef = CardDef {
        number: "T-LV5UNDER",
        name: "T-LV5UNDER",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        effects: &[Effect::new(
            When::WhenOpponentDigivolvesOrStackAdded,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 7,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&ABSORBER, &LV5_UNDER, &OPP_STACK_ADDER, &FILL]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(on_field(1, &["T-LV5UNDER", "T-ABSORBER"]));
    g.players[0].battle.push(on_field(2, &["T-OPPADD"]));
    g.players[1].battle.push(on_field(10, &["T-FILL"]));
    g.players[1].hand = vec!["T-FILL".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    assert_eq!(
        e.committed().memory,
        0,
        "a Lv5 under-card is not absorbed (level mismatch)"
    );
}

// ═══════════════════════════ NEW-3: blind opp-hand card under opp Digimon / Tamer ═══════════════════════════

// A p0 Tamer whose [Main] blind-places 1 card from the opponent's hand under their iid-10 host.
static BLIND_PLACER: CardDef = CardDef {
    number: "T-BLINDPLACE",
    name: "T-BLINDPLACE",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::BlindPlaceOpponentHandCardUnder {
                        host: ctx.game.test_reference(10),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

static OPP_TAMER: CardDef = CardDef {
    number: "T-OPPTAMER",
    name: "T-OPPTAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

#[test]
fn new3_blind_place_under_opponent_digimon() {
    let reg = Registry::new(vec![&BLIND_PLACER, &FILL, &LINK]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-BLINDPLACE"]));
    g.players[1].battle.push(on_field(10, &["T-FILL"]));
    g.players[1].hand = vec!["T-LINK".into()]; // the blind card (index 0)
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[1].hand.is_empty(),
        "the blind hand card was taken"
    );
    let host = c.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("opp host");
    // Placed FACE UP as the §4-4-2 bottom digivolution card (index 0), below the host's top.
    assert_eq!(
        host.stack(),
        vec!["T-LINK".to_string(), "T-FILL".to_string()]
    );
}

#[test]
fn new3_blind_place_under_opponent_tamer() {
    let reg = Registry::new(vec![&BLIND_PLACER, &OPP_TAMER, &LINK]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-BLINDPLACE"]));
    g.players[1].battle.push(on_field(10, &["T-OPPTAMER"]));
    g.players[1].hand = vec!["T-LINK".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[1].hand.is_empty(),
        "the blind hand card was taken"
    );
    let host = c.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("opp tamer");
    assert_eq!(
        host.stack(),
        vec!["T-LINK".to_string(), "T-OPPTAMER".to_string()]
    );
}

#[test]
fn new3_empty_opponent_hand_is_noop() {
    let reg = Registry::new(vec![&BLIND_PLACER, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-BLINDPLACE"]));
    g.players[1].battle.push(on_field(10, &["T-FILL"]));
    // p1 hand empty → nothing to place.
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    let host = c.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("opp host");
    assert_eq!(
        host.stack(),
        vec!["T-FILL".to_string()],
        "no placement from an empty hand"
    );
}

// ═══════════════════════════ NEW-4: StagePlaySecurityCardsUnder ═══════════════════════════

// A Digimon whose `When::WouldBePlayed` stages 2 face-up security cards under itself (as bottom
// digivolution cards) and reduces its play cost by 8 — the EX10-061 Apocalymon shape, isolated.
static STAGER: CardDef = CardDef {
    number: "T-STAGER",
    name: "T-STAGER",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(10),
    effects: &[Effect::hand(
        HandTiming::WouldBePlayed,
        EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::StagePlaySecurityCardsUnder {
                        order: PlacementOrder::Choose,
                        player: ctx.controller,
                        indices: vec![0, 1],
                    }],
                    replace: crate::ReplaceData::ReducePlayCost(8),
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn new4_stages_security_cards_under_played_card_and_reduces_cost() {
    let reg = Registry::new(vec![&STAGER, &FILL]);
    let mut g = main_game();
    g.turn_count = 5;
    g.memory = 5; // reduced cost 10 - 8 = 2 ≤ 5
    g.players[0].hand = vec!["T-STAGER".into()];
    g.players[0].security = vec![SecCard::up("T-FILL".into()), SecCard::up("T-FILL".into())];
    let mut e = Engine::new(g, &reg);
    let mut r = crate::cards::common::act_with_placement_order(
        &mut e,
        Action::PlayFromHand { player: 0, idx: 0 },
    );
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)); // accept the stage gate
    }
    let c = e.committed();
    // Both face-up security cards were staged OUT of security, UNDER the played card.
    assert!(
        c.players[0].security.is_empty(),
        "both security cards staged out"
    );
    let staged = c.players[0]
        .battle
        .iter()
        .find(|i| i.stack_top().map(String::as_str) == Some("T-STAGER"))
        .expect("STAGER entered the field");
    assert_eq!(
        staged
            .stack()
            .iter()
            .filter(|x| x.as_str() == "T-FILL")
            .count(),
        2,
        "both security cards became this card's digivolution cards"
    );
    assert_eq!(
        c.memory, 3,
        "reduced play cost 2 paid (10 - 8), memory 5 -> 3"
    );
}

// ═══════════════════════════ NEW-5: WouldLeave responder Ops applied + leave proceeds ═══════════════════════════

// A Digimon whose `When::WouldLeave` returns `Outcome::Sequence` (a board op) instead of `Prevent` — the
// EX10-052 "opponent deletes one of theirs → the leave PROCEEDS and the op applies" shape. Deletes
// opponent iid 10 on leaving.
static LEAVE_OPS: CardDef = CardDef {
    number: "T-LEAVEOPS",
    name: "T-LEAVEOPS",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldLeave { ref iid, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if Some(iid) != ctx.self_iid.as_ref() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                // Run a board op (delete opp iid 10) and let the leave PROCEED (Ops, not Prevent).
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(10),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A p0 Tamer whose [Main] deletes battle iid 1 (opening its would-leave window).
static DELETER5: CardDef = CardDef {
    number: "T-DEL5",
    name: "T-DEL5",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn new5_would_leave_ops_applied_and_leave_proceeds() {
    let reg = Registry::new(vec![&LEAVE_OPS, &DELETER5, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-LEAVEOPS"]));
    g.players[0].battle.push(on_field(2, &["T-DEL5"]));
    g.players[1].battle.push(on_field(10, &["T-FILL"]));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 2 });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        r = e.answer_choice(Answer::Bool(true));
    }
    let c = e.committed();
    // The would-leave responder's Ops were applied (opp iid 10 deleted) AND the leave PROCEEDED
    // (iid 1 is gone). Reverting NEW-5 drops the Ops → iid 10 would survive.
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "the leaver left (not prevented)"
    );
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the would-leave Ops were applied"
    );
}
