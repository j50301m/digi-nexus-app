//! A pending effect knows where its card went (§15-4-4 / Q6819 / Q6815), and the
//! round-2 additions: the §16-27/§16-43 keyword reactions join the §15-4-3 batch
//! (Q6866/Q3648), and a deletion-triggered pending rides the ORIGINAL TOP CARD
//! (§15-8-3-5, ruling ㊳ 2026-08-25).
//!
//! > **Q6819** (EX12-047): 待發動的效果所在的卡，在待發動期間離開當下所在區域，該效果就不能再發動。
//! > **Q6815** (EX12-047): ……但若先發動＜Ascension＞使這張卡離開廢棄區，這張卡其他待發動的效果就不能再發動。
//! > **Q6866** (EX12-065): "The effects trigger simultaneously, so the player can choose the
//! > activation order. However, if you first activate ＜Fortitude＞ and this card is removed
//! > from the trash, the other effects on this card that were pending activation can no
//! > longer activate."
//!
//! What each test pins:
//! * `q6819_returning_the_deleted_card_strips_its_pending_on_deletion` — the EX12-047 shape:
//!   delete → "then" return that card to the deck bottom → its `[On Deletion]` never fires.
//! * `the_same_deletion_without_the_return_still_fires_on_deletion` — the control: the fixture
//!   CAN see the activation, so the silence above is the anchor working, not a broken fixture.
//! * `q6815_the_picker_offers_the_two_boxes_and_mover_first_kills_the_sibling` — two
//!   DISTINGUISHABLE pendings on one trash card (B1: the `(iid, source, effect_idx, kind)`
//!   key): the §15-4-3 picker asks; picking the self-mover first strips the sibling mid-batch.
//! * `q6815_the_picker_offers_the_two_boxes_and_draw_first_resolves_both` — the other order
//!   through the SAME picker: both resolve.
//! * `a_hand_anchored_pending_dies_when_that_hand_card_is_trashed` — the hand line of the ㉝
//!   ruling (＜Blast Digivolve＞'s zone): an effect trashing the anchored hand card kills it.
//! * `the_same_hand_anchored_pending_fires_when_its_card_stays_put` — the positive control:
//!   the same fixture CAN see the draw, so the silence above is the kill, not a blind board.
//! * `moving_the_other_copy_of_the_same_number_leaves_the_anchor_alive` — two same-number trash
//!   copies; moving the OTHER one shifts the anchor and the pending still fires (the anchor is a
//!   slot, never a card-number lookup — ADR 0009 red line 2).
//! * `a_deck_bottom_insert_shifts_an_existing_deck_anchor` — "place at the deck bottom" is an
//!   index-0 insert; anchors into that deck shift up through the one entry.
//! * `a_trash_reactors_pending_dies_when_its_copy_leaves_the_trash` /
//!   `the_same_trash_reactor_fires_when_its_card_stays_put` — the responder-channel anchor.
//! * `the_15_4_3_batch_never_lists_a_departed_pending` — the prune keeps dead options out.
//! * `an_inherited_on_deletion_pending_rides_the_original_top_card` /
//!   `moving_the_digivolution_card_leaves_the_inherited_pending_alive` — ruling ㊳
//!   (§15-8-3-5): the pending anchors to the deleted stack's TOP card, not to the
//!   digivolution card the inherited box is printed on.
//! * `q6866_kaguyamon_on_deletion_first_then_fortitude_replays` /
//!   `q6866_kaguyamon_fortitude_first_kills_its_own_on_deletion` — the real EX12-065: the
//!   picker offers ＜Fortitude＞ WITH the `[On Deletion]`; both orders behave per Q6866.
//! * `q6815_amaterasumon_on_deletion_first_then_ascension_ascends` /
//!   `q6815_amaterasumon_ascension_first_kills_its_own_on_deletion` /
//!   `q6815_amaterasumon_ask_each_declines_both` /
//!   `q6819_amaterasumon_on_deletion_returning_itself_kills_ascension` — the real EX12-047:
//!   ＜Ascension＞ rides the picker; accept/decline and both orders per Q6815, and the
//!   `[On Deletion]` hand-return kills the keyword pending through the same anchor.
//! * `a_partially_optional_on_deletion_files_as_mandatory` (BT14-102 / Q2487) —
//!   a decline that still moves a card cannot be offered as skippable.
//! * `a_two_independent_you_mays_row_files_as_skippable` (BT17-028 / Q2776) /
//!   `bt6_017_files_mandatory_because_declining_still_deletes` /
//!   `the_amaterasumon_row_keeps_its_class_when_a_free_play_target_appears` — round 5: the
//!   picker's 強制/任意 class is read off the TEXT (decline every leading question), not off
//!   what happens to be in hand.
//! * `every_declined_outcome_arm_pins_its_direction` — one synthetic effect per
//!   declined-outcome arm (`Err` / `Then` / `Prevent` / empty `Ops`).
//! * `the_skip_reaches_the_skippable_row_only` — the round-5 user ruling end to end: the skip
//!   button leaves the mandatory row's own question asked, and declines BOTH of the skippable
//!   row's independent you-mays.
//! * `an_anchor_survives_a_save_round_trip` / `an_old_save_without_the_field_loads_fail_open` —
//!   the serde contract: round-trip exact, absent field = `None` = the pre-fix behaviour.

use crate::sim::Sim;
use crate::*;

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

static PICK_DELETE: PromptRef = PromptRef::new(
    "Choose 1 of your opponent's Digimon to delete",
    "消滅させる相手のデジモンを1体選ぶ",
    "選擇要消滅的對方數碼寶貝 1 隻",
    "选择要消灭的对方数码宝贝 1 只",
);

/// The victim: a Digimon whose `[On Deletion]` draws its owner 1 card — an OBSERVABLE
/// activation (the owner's hand grows), which is what every assertion below reads.
static VICTIM: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S450-V", 3, 3000)
};

/// The EX12-047 shape (Q6819): `[Main]` delete 1 opponent Digimon; THEN return the deleted
/// card from the opponent's trash to the bottom of their deck (the fixture keeps the
/// opponent's trash empty, so the deleted card is slot 0).
static DELETER_RETURN: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(victim) = ctx.pick_digimon_prompt(
                    crate::FilterData::opponent_digimon(),
                    false,
                    &PICK_DELETE,
                )?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let opp = 1 - ctx.controller;
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Delete {
                        iid: victim.clone(),
                    }],
                    move |_, applied| {
                        if !applied.deleted(victim) {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Simultaneous(
                                crate::SimultaneousData::ReturnTrashToDeck {
                                    order: PlacementOrder::Choose,
                                    selections: vec![(opp, vec![0])],
                                    bottom: true,
                                },
                            ),
                        ]))
                    },
                ))
            },
        },
    )],
    ..dgm("S450-D", 6, 11000)
};

/// The control deleter: the same delete, no return.
static DELETER_PLAIN: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::opponent_digimon(),
                        false,
                        &PICK_DELETE,
                    )? {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("S450-DN", 6, 11000)
};

/// The Q6815 self-mover box: return THIS card (the fixture keeps the trash otherwise
/// empty, so it is slot 0) to the deck bottom — the ＜Ascension＞-like "leave the trash".
const MOVER: Effect = Effect::new(
    When::OnDeletion,
    EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                    order: PlacementOrder::Choose,
                    selections: vec![(ctx.controller, vec![0])],
                    bottom: true,
                }),
            ]))
        },
    },
);

/// The Q6815 sibling box: draw 1 (the observable half).
const SIBLING_DRAW: Effect = Effect::new(
    When::OnDeletion,
    EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        },
    },
);

/// The Q6815 victim: TWO `[On Deletion]` boxes, the self-MOVER first. Round 2 (B1): the two
/// pendings share `(card, iid)` but differ in `effect_idx`, so the §15-4-3 picker OFFERS
/// them — the order is the player's (Q6815/Q6866), and with anchors the order
/// decides whether the sibling lives.
static TWIN_VICTIM: CardDef = CardDef {
    effects: &[MOVER, SIBLING_DRAW],
    ..dgm("S450-W", 3, 3000)
};

/// A plain, effect-less Digimon — the top card of the ruling-㊳ stack and the inert
/// digivolution card under the real-card boards.
static PLAIN_TOP: CardDef = dgm("S450-A", 4, 4000);

/// A Digimon with printed ＜Fortitude＞ and no boxes — the A2 face-down-dv fixture.
static FORT: CardDef = CardDef {
    properties: &[Property::Fortitude],
    ..dgm("S450-F", 4, 4000)
};

/// A p0 Tamer whose [Main] grants iid 10 ＜Fortitude＞ (the round-3 `Kw` mirror) then
/// deletes it — the A2 card-type-gate fixture.
static FORT_GRANT_DELETER: CardDef = CardDef {
    number: "S450-GF",
    name: "S450-GF",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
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
                    crate::OpData::GrantKeyword {
                        targets: vec![ctx.game.test_reference(10)],
                        keyword: Kw::Fortitude,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// A Tamer victim carrying one under-Tamer card — deleted while GRANTED ＜Fortitude＞, it
/// must NOT be replayed (§16-27 is Digimon-scoped).
static TAMER_VICTIM: CardDef = CardDef {
    number: "S450-TM",
    name: "S450-TM",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

/// A `[Link Effect][On Deletion]` draw — the ruling-㊳ link-arm fixture (BT24-036 shape).
static LINK_DRAW: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Link,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S450-L", 3, 2000)
};

/// The absorbed-arm pair (Chaosdramon (X) shape): the carrier absorbs the TOP boxes of its
/// digivolution cards named "S450-AB"; the absorbed card's Top `[On Deletion]` draws 1.
static ABSORBER: CardDef = CardDef {
    effect_acquisitions: &[EffectAcquisition {
        turn: TurnScope::Unmarked,
        subset: EffectSubset::Upper,
        active_at: ActiveAt::Top,
        donors: EffectDonors::Names(AbsorbedNames::Contains(&["S450-AB"])),
    }],
    ..dgm("S450-ABS", 5, 7000)
};
static ABSORBED: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S450-AB", 4, 4000)
};

/// A card whose effects[0] draws 1 for its controller — the body behind the synthetic
/// off-field pendings the Sim-level tests enqueue directly.
static DRAWER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S450-T", 3, 2000)
};

/// A `{Trash}` reactor: while in the trash, reacts to "a security card was removed" with a
/// draw — the `collect_trash_responders` → `Responder.anchor` → `PendingEffect` channel.
static TRASH_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Trash,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S450-R", 3, 2000)
};

fn registry() -> Registry {
    Registry::new(vec![
        &VICTIM,
        &DELETER_RETURN,
        &DELETER_PLAIN,
        &TWIN_VICTIM,
        &PLAIN_TOP,
        &FORT,
        &FORT_GRANT_DELETER,
        &TAMER_VICTIM,
        &LINK_DRAW,
        &ABSORBER,
        &ABSORBED,
        &DRAWER,
        &TRASH_REACTOR,
    ])
}

/// Every real card PLUS the synthetic fixtures — the Q6866/Q6815 tests below drive the real
/// EX12-065 / EX12-047 through a synthetic deleter.
fn full_registry() -> Registry {
    let mut cards = crate::cards::all_cards();
    cards.push(&DELETER_PLAIN);
    cards.push(&PLAIN_TOP);
    cards.push(&FORT_GRANT_DELETER); // a Tamer body for the BT14-102 hatch-gate fixture
    Registry::new(cards)
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g
}

/// p0 fields `deleter` (iid 1); p1 fields the victim (iid 10) and holds `deck` + an empty
/// hand/trash, so a drawn card and a returned card are both unambiguous.
fn board(deleter: &'static str, victim: &'static str) -> Game {
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec![deleter.to_string()]));
    g.players[1]
        .battle
        .push(Instance::new(10, vec![victim.to_string()]));
    g.players[1].deck = vec![("S450-T".to_string()).into(), ("S450-T".to_string()).into()];
    g
}

/// A synthetic off-field pending on `source` effects\[0\], anchored at `anchor` — the shape
/// the seven production enqueue sites emit, constructed directly so the Sim-level tests can
/// aim it at an exact zone slot.
fn pending(source: &str, controller: Pid, anchor: Option<ZoneAnchor>) -> PendingEffect {
    PendingEffect {
        display_grant: None,
        processing: None,
        prior_position: None,
        origin: None,
        sequence: 0,
        iid: None,
        source: source.to_string(),
        effect_idx: 0,
        controller,
        event: crate::LiveEvent::TurnEnded,
        generation: 1,
        owned_scan: false,
        added_timing: None,
        granter: None,
        granted_source: None,
        anchor,
        kind: PendingKind::Effect,
    }
}

// ───────────────────────────── Q6819: the EX12-047 shape ─────────────────────────────

#[test]
fn q6819_returning_the_deleted_card_strips_its_pending_on_deletion() {
    let r = registry();
    let g = board("S450-D", "S450-V");
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "the delete pick pauses"
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    let g = e.game();
    // The deleted card went to the deck bottom (index 0) — it LEFT the trash while its
    // `[On Deletion]` was pending, so that effect never activated: no draw.
    assert_eq!(
        g.players[1].deck.first().map(|card| card.as_str()),
        Some("S450-V")
    );
    assert!(g.players[1].trash.is_empty(), "the victim left the trash");
    assert!(
        g.players[1].hand.is_empty(),
        "Q6819: the pending [On Deletion] must NOT fire once its card left the trash"
    );
    assert!(g.pending.is_empty(), "no dead pending lingers");
}

#[test]
fn the_same_deletion_without_the_return_still_fires_on_deletion() {
    let r = registry();
    let g = board("S450-DN", "S450-V");
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    let g = e.game();
    assert_eq!(
        g.players[1].trash.first().map(|card| card.as_str()),
        Some("S450-V"),
        "the victim stayed in the trash"
    );
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "the control fixture CAN see the [On Deletion] draw — the Q6819 silence above is \
         the anchor, not a blind fixture"
    );
}

// ───────────────────────────── Q6815: two pendings, one card ─────────────────────────────

/// Delete the twin victim, answer the §15-4-3 picker with `pick`, and return the settled
/// game. Round 2 (B1): the two pendings share `(card, iid)` but differ in `effect_idx`, so
/// the picker ASKS (they are different effects whose order decides which lives — Q6815);
/// option 0 = the self-mover (box 0), option 1 = the draw (box 1), queue order.
fn q6815_run(pick: i32) -> Game {
    let r = registry();
    let g = board("S450-DN", "S450-W");
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision,
        "B1: two distinguishable boxes on one off-field card — the §15-4-3 picker asks"
    );
    if pick == 3 {
        assert_eq!(
            e.answer_choice(Answer::Number(pick)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    } else {
        assert_eq!(e.answer_choice(Answer::Number(pick)), StepResult::Idle);
    }
    e.game().clone()
}

#[test]
fn q6815_the_picker_offers_the_two_boxes_and_mover_first_kills_the_sibling() {
    // The player picks the mover first: the card leaves the trash → the sibling pending on
    // the SAME card is crossed out mid-batch and never activates (Q6815's
    // ＜Ascension＞-first ruling, verbatim).
    let g = q6815_run(0);
    assert_eq!(
        g.players[1].deck.first().map(|card| card.as_str()),
        Some("S450-W")
    );
    assert!(
        g.players[1].hand.is_empty(),
        "Q6815: the sibling pending died when its card left the trash"
    );
    assert!(g.pending.is_empty());
}

#[test]
fn q6815_the_picker_offers_the_two_boxes_and_draw_first_resolves_both() {
    // The player picks the draw first (the card is still in the trash for it); the lone
    // surviving mover then resolves unasked — both resolve.
    let g = q6815_run(1);
    assert_eq!(g.players[1].hand.len(), 1, "the draw resolved first");
    assert_eq!(
        g.players[1].deck.first().map(|card| card.as_str()),
        Some("S450-W"),
        "the self-move still resolved after"
    );
}

// ───────────────────── the hand line + the slot-not-number proof ─────────────────────

/// The ㉝-ruling hand-line fixture: p1 holds one card, a pending anchored to that hand slot,
/// and a DECK — so the pending's draw is OBSERVABLE (round-2 A2: the original fixture had no
/// deck, so it stayed green even with the kill reverted — a fake regression test).
fn hand_anchor_board() -> Game {
    let mut g = main_game();
    g.players[1].hand = vec![("S450-T".to_string()).into()];
    g.players[1].deck = vec![("S450-V".to_string()).into()];
    g.pending.push(pending(
        "S450-T",
        1,
        Some(ZoneAnchor::Hand { owner: 1, ix: 0 }),
    ));
    g
}

#[test]
fn a_hand_anchored_pending_dies_when_that_hand_card_is_trashed() {
    // The ㉝ ruling's hand line (＜Blast Digivolve＞'s zone): a pending anchored to a hand
    // slot dies when an effect trashes that hand card. The pending is enqueued directly
    // (the production counter path stamps the same anchor at attack.rs's
    // `activate_hand_counter`); the trash rides the real `Op::TrashFromHand`.
    let r = registry();
    let mut g = hand_anchor_board();
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.apply_op(
        crate::OpData::TrashFromHand {
            player: 1,
            indices: vec![0],
        },
        None,
        1,
        1,
    )
    .expect("no pause");
    sim.settle().expect("no pause");
    drop(sim);
    assert!(g.pending.is_empty(), "the hand-anchored pending was swept");
    assert!(
        g.players[1].hand.is_empty(),
        "the hand card was trashed AND the pending's draw never happened"
    );
    assert_eq!(
        g.players[1].deck.len(),
        1,
        "the deck is untouched — the swept pending never drew"
    );
}

#[test]
fn the_same_hand_anchored_pending_fires_when_its_card_stays_put() {
    // The positive control (round-2 A2): with the anchored hand card untouched, the same
    // pending resolves and draws — so the silence above is the kill, not a blind fixture.
    let r = registry();
    let mut g = hand_anchor_board();
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.settle().expect("no pause");
    drop(sim);
    assert_eq!(
        g.players[1].hand.len(),
        2,
        "the pending resolved: the original card plus the drawn one"
    );
    assert!(g.players[1].deck.is_empty(), "the draw came off the deck");
    assert!(g.pending.is_empty());
}

#[test]
fn moving_the_other_copy_of_the_same_number_leaves_the_anchor_alive() {
    // ADR 0009 red line 2, proven: two same-number copies in the trash, the pending
    // anchored to the SECOND (ix 1). Moving the FIRST copy away shifts the anchor down —
    // and the pending still activates. A card-number lookup could not tell the copies
    // apart; the slot can.
    let r = registry();
    let mut g = main_game();
    g.players[1].trash = vec![("S450-T".to_string()).into(), ("S450-T".to_string()).into()];
    g.players[1].deck = vec![("S450-V".to_string()).into()];
    g.pending.push(pending(
        "S450-T",
        1,
        Some(ZoneAnchor::Trash { owner: 1, ix: 1 }),
    ));
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.apply_op(
        crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
            order: PlacementOrder::Choose,
            selections: vec![(1, vec![0])],
            bottom: true,
        }),
        None,
        1,
        1,
    )
    .expect("no pause");
    drop(sim);
    assert_eq!(
        g.pending.first().and_then(|pe| pe.anchor),
        Some(ZoneAnchor::Trash { owner: 1, ix: 0 }),
        "the anchor tracked its copy down one slot"
    );
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.settle().expect("no pause");
    drop(sim);
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "the anchored pending still activated — its own copy never left the trash"
    );
    assert!(g.pending.is_empty());
}

#[test]
fn a_deck_bottom_insert_shifts_an_existing_deck_anchor() {
    // "Place at the deck bottom" = an index-0 insert through the one entry — an anchor
    // into that deck shifts up rather than silently pointing at the inserted card.
    let r = registry();
    let mut g = main_game();
    g.players[1].trash = vec![("S450-T".to_string()).into()];
    g.players[1].deck = vec![("S450-V".to_string()).into()];
    g.pending.push(pending(
        "S450-T",
        1,
        Some(ZoneAnchor::Deck { owner: 1, ix: 0 }),
    ));
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.apply_op(
        crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
            order: PlacementOrder::Choose,
            selections: vec![(1, vec![0])],
            bottom: true,
        }),
        None,
        1,
        1,
    )
    .expect("no pause");
    drop(sim);
    assert_eq!(g.players[1].deck.len(), 2);
    assert_eq!(
        g.pending.first().and_then(|pe| pe.anchor),
        Some(ZoneAnchor::Deck { owner: 1, ix: 1 }),
        "the deck anchor shifted up past the bottom insert"
    );
}

/// Trash the top security card of p1 (waking the `{Trash}` reactor into a pending anchored
/// at its trash slot), optionally move the reactor's card out of the trash, settle, and
/// return the game.
fn trash_reactor_run(move_the_reactor: bool) -> Game {
    let r = registry();
    let mut g = main_game();
    g.players[1].trash = vec![("S450-R".to_string()).into()];
    g.players[1].security = vec![SecCard::down("S450-T".into())];
    g.players[1].deck = vec![("S450-V".to_string()).into()];
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.apply_op(
        crate::OpData::TrashSecurityTop { player: 1, n: 1 },
        None,
        1,
        1,
    )
    .expect("no pause");
    if move_the_reactor {
        sim.apply_op(
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(1, vec![0])],
                bottom: true,
            }),
            None,
            1,
            1,
        )
        .expect("no pause");
    }
    sim.settle().expect("no pause");
    drop(sim);
    g
}

#[test]
fn a_trash_reactors_pending_dies_when_its_copy_leaves_the_trash() {
    // The responder-channel anchor (`collect_trash_responders` → `Responder.anchor` →
    // `emit_trigger`): the reactor's own card leaves the trash while its trigger is
    // pending → the pending dies (Q6819's general wording, the `{Trash}` reactor shape).
    let g = trash_reactor_run(true);
    assert!(
        g.players[1].hand.is_empty(),
        "the {{Trash}} reactor's pending died with its card's slot"
    );
    assert!(g.pending.is_empty());
}

#[test]
fn the_same_trash_reactor_fires_when_its_card_stays_put() {
    let g = trash_reactor_run(false);
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "the control: with its card still in the trash, the reactor resolves"
    );
}

#[test]
fn the_15_4_3_batch_never_lists_a_departed_pending() {
    // Two pendings with DIFFERENT source cards would be a distinguishable two-option
    // §15-4-3 picker — but one of them is Departed, so the prune sweeps it and the lone
    // survivor resolves WITHOUT pausing. (Revert the prune's Departed arm and this settle
    // pauses on a picker offering a dead option.)
    let r = registry();
    let mut g = main_game();
    g.players[1].trash = vec![("S450-T".to_string()).into()];
    g.players[1].deck = vec![("S450-V".to_string()).into()];
    g.pending
        .push(pending("S450-V", 1, Some(ZoneAnchor::Departed)));
    g.pending.push(pending(
        "S450-T",
        1,
        Some(ZoneAnchor::Trash { owner: 1, ix: 0 }),
    ));
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.settle()
        .expect("no picker: the dead pending is swept before the batch is offered");
    drop(sim);
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "only the live pending resolved (its draw happened)"
    );
    assert!(g.pending.is_empty(), "both entries left the queue");
}

// ─────────────── ruling ㊳ (§15-8-3-5): the pending rides the ORIGINAL TOP CARD ───────────────

/// Delete p1's iid 10 — stack `[S450-T (inherited draw), S450-A (plain top)]` — then
/// optionally move ONE trash card before settling. After the delete the trash is
/// `[S450-T(0), S450-A(1)]`; §15-8-3-5 / ㊳ anchor the inherited `[On Deletion]` at slot 1
/// (the TOP card), NOT at slot 0 (the digivolution card it is printed on).
fn inherited_pending_run(move_ix: Option<usize>) -> Game {
    let r = registry();
    let mut g = main_game();
    g.players[1].battle.push(Instance::new(
        10,
        vec!["S450-T".to_string(), "S450-A".to_string()],
    ));
    g.players[1].deck = vec![("S450-V".to_string()).into()];
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.apply_op(crate::OpData::Delete { iid: 10 }, None, 0, 1)
        .expect("no pause");
    drop(sim);
    assert_eq!(
        g.pending.first().and_then(|pe| pe.anchor),
        Some(ZoneAnchor::Trash { owner: 1, ix: 1 }),
        "㊳/§15-8-3-5: the inherited [On Deletion] pends on the ORIGINAL TOP CARD's slot"
    );
    let mut sim = Sim::new(&mut g, &r, &[]);
    if let Some(ix) = move_ix {
        sim.apply_op(
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(1, vec![ix])],
                bottom: true,
            }),
            None,
            1,
            1,
        )
        .expect("no pause");
    }
    sim.settle().expect("no pause");
    drop(sim);
    g
}

#[test]
fn an_inherited_on_deletion_pending_rides_the_original_top_card() {
    // Moving the TOP card (slot 1) away kills the inherited pending — even though the card
    // the box is printed on (slot 0) is still in the trash.
    let g = inherited_pending_run(Some(1));
    assert!(
        g.players[1].hand.is_empty(),
        "㊳: the top card left the trash → the inherited [On Deletion] died with it"
    );
    assert!(g.pending.is_empty());
}

#[test]
fn moving_the_digivolution_card_leaves_the_inherited_pending_alive() {
    // Moving the DIGIVOLUTION CARD (slot 0 — the card the box is printed on!) away leaves
    // the pending alive: it rides the top card, which is still in the trash (㊳ row 2).
    let g = inherited_pending_run(Some(0));
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "㊳: the box's own card moved, but the pending rides the TOP card and still fires"
    );
    assert!(g.pending.is_empty());
}

// ─────────── Q6866 (EX12-065): ＜Fortitude＞ joins the §15-4-3 batch, both orders ───────────

/// p0's synthetic deleter [Main]-deletes p1's REAL Kaguyamon (EX12-065, ＜Fortitude＞ +
/// `[On Deletion]`) that has one digivolution card. Both pendings queue into one §15-4-3
/// batch; the picker asks p1 (option 0 = `[On Deletion]`, option 1 = ＜Fortitude＞, queue
/// order). Returns the committed game after answering `pick`.
fn kaguyamon_board() -> Game {
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S450-DN".to_string()]));
    g.players[1].battle.push(Instance::new(
        10,
        vec!["S450-A".to_string(), "EX12-065".to_string()],
    ));
    g
}

fn kaguyamon_run(pick: i32) -> Game {
    let r = full_registry();
    let mut e = Engine::new(kaguyamon_board(), &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "the deleter's target pick pauses"
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision,
        "Q6866: ＜Fortitude＞ and [On Deletion] trigger simultaneously — the picker asks"
    );
    // Round 3 (A6): the picker rows are LABELLED — the effect row by its timing, the
    // keyword row by the FE keyword identifier. Pinned here so a label swap reddens.
    {
        let d = e.decision().expect("the picker decision is readable");
        let DecisionKind::ChoosePendingEffect { options } = &d.kind else {
            panic!("expected the §15-4-3 picker, got {:?}", d.kind);
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            options[0].keyword, None,
            "the effect row carries no keyword tag"
        );
        assert_eq!(options[0].timing, Some(EffectTiming::OnDeletion));
        assert_eq!(
            options[1].keyword.as_deref(),
            Some("Fortitude"),
            "the keyword row names ＜Fortitude＞ (`play.kw.*` identifier)"
        );
        // Both required bodies still resolve after a batch decline; ordering remains a choice.
    }
    if pick == 3 {
        assert_eq!(
            e.answer_choice(Answer::Number(pick)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
    } else {
        assert_eq!(e.answer_choice(Answer::Number(pick)), StepResult::Idle);
    }
    e.game().clone()
}

#[test]
fn q6866_kaguyamon_on_deletion_first_then_fortitude_replays() {
    // [On Deletion] first: p0's lone (lowest-level) Digimon is bottom-decked, THEN the
    // mandatory ＜Fortitude＞ replays Kaguyamon from the trash — both effects happen.
    let g = kaguyamon_run(0);
    assert!(
        g.players[0].battle.is_empty(),
        "the [On Deletion] bottom-decked p0's lowest-level Digimon"
    );
    assert_eq!(
        g.players[0].deck.first().map(|card| card.as_str()),
        Some("S450-DN")
    );
    assert!(
        g.players[1]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|c| c == "EX12-065")),
        "＜Fortitude＞ still replayed Kaguyamon after"
    );
    assert_eq!(
        g.players[1].trash,
        vec!["S450-A".to_string()],
        "only the former digivolution card stayed in the trash"
    );
}

#[test]
fn q6866_kaguyamon_fortitude_first_kills_its_own_on_deletion() {
    // ＜Fortitude＞ first: Kaguyamon leaves the trash → "the other effects on this card
    // that were pending activation can no longer activate" (Q6866, verbatim) — p0's
    // Digimon stays.
    let g = kaguyamon_run(1);
    assert!(
        g.players[1]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|c| c == "EX12-065")),
        "the mandatory replay happened"
    );
    assert!(
        g.players[0].battle.iter().any(|i| i.iid == 1),
        "Q6866: the [On Deletion] died with the replay — p0's Digimon was NOT bottom-decked"
    );
    assert!(g.players[0].deck.is_empty());
}

// ───────────── round 3 (A2): the ＜Fortitude＞ gate — card type and face-down dv cards ─────────────

#[test]
fn a_granted_fortitude_on_a_deleted_tamer_does_not_replay() {
    // §16-27 "when a DIGIMON ... is deleted" is Digimon-scoped — a TAMER deleted while
    // carrying a GRANTED ＜Fortitude＞ and an under-Tamer card must not be replayed
    // (round-2 lens-2 probe: it was). Mirrors a Tamer's granted ＜Ascension＞
    // regression; revert the shared `top_is_digimon` gate on the Fortitude arm → red.
    let r = registry();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S450-GF".to_string()]));
    g.players[1].battle.push(Instance::new(
        10,
        vec!["S450-A".to_string(), "S450-TM".to_string()],
    ));
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle,
        "no replay window for a deleted Tamer"
    );
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid > 10),
        "nothing was replayed"
    );
    assert_eq!(
        c.players[1].trash,
        vec!["S450-A".to_string(), "S450-TM".to_string()],
        "the Tamer and its under-card stay in the trash"
    );
    assert!(c.pending.is_empty());
}

#[test]
fn fortitude_replays_a_digimon_whose_only_dv_cards_are_face_down() {
    // §4-3-2: face-down digivolution cards ARE digivolution cards (the engine's single
    // count source already adds them) — a ＜Fortitude＞ Digimon whose only dv card is the
    // face-down pile satisfies §16-27's "with digivolution cards" and replays. Revert the
    // gate to `stack.len() >= 2` → red.
    let r = registry();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S450-DN".to_string()]));
    let mut victim = Instance::new(10, vec!["S450-F".to_string()]);
    victim.set_facedown_digivolution(vec!["S450-A".to_string()]);
    g.players[1].battle.push(victim);
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "the deleter's target pick pauses"
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    let c = e.game();
    assert!(
        c.players[1]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|c| c == "S450-F")),
        "＜Fortitude＞ replayed the Digimon — its face-down pile counted as dv cards"
    );
    assert_eq!(
        c.players[1].trash,
        vec!["S450-A".to_string()],
        "the former face-down dv card stays in the trash"
    );
}

#[test]
fn bt2_083_had_digivolution_counts_face_down_cards() {
    // The `Event::Deleted.had_digivolution` twin (A2 ii): BT2-083's [On Deletion] reads
    // "if this card had digivolution cards" — a face-down-only pile now satisfies it
    // (§4-3-2), so the free-replay gate is OFFERED where it used to skip silently.
    let r = full_registry();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S450-DN".to_string()]));
    let mut victim = Instance::new(10, vec!["BT2-083".to_string()]);
    victim.set_facedown_digivolution(vec!["S450-A".to_string()]);
    g.players[1].battle.push(victim);
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision,
        "the [On Deletion] gate IS offered — the face-down pile counted"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.game();
    assert!(
        c.players[1]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|c| c == "BT2-083")),
        "the free replay went through"
    );
}

// ───────── round 3 (A5): ruling ㊳'s absorbed and link arms, pinned by their own matrix ─────────

/// Delete p1's iid 10 — stack `[S450-AB (absorbed Top [On Deletion] draw), S450-ABS
/// (absorber top)]` — then optionally move ONE trash card before settling. Trash after the
/// delete: `[S450-AB(0), S450-ABS(1)]`; ㊳ anchors the absorbed pending at slot 1 (the TOP).
fn absorbed_pending_run(move_ix: Option<usize>) -> Game {
    let r = registry();
    let mut g = main_game();
    g.players[1].battle.push(Instance::new(
        10,
        vec!["S450-AB".to_string(), "S450-ABS".to_string()],
    ));
    g.players[1].deck = vec![("S450-V".to_string()).into()];
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.apply_op(crate::OpData::Delete { iid: 10 }, None, 0, 1)
        .expect("no pause");
    drop(sim);
    assert_eq!(
        g.pending.first().and_then(|pe| pe.anchor),
        Some(ZoneAnchor::Trash { owner: 1, ix: 1 }),
        "㊳/§15-8-3-5: the ABSORBED [On Deletion] pends on the ORIGINAL TOP CARD's slot"
    );
    let mut sim = Sim::new(&mut g, &r, &[]);
    if let Some(ix) = move_ix {
        sim.apply_op(
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(1, vec![ix])],
                bottom: true,
            }),
            None,
            1,
            1,
        )
        .expect("no pause");
    }
    sim.settle().expect("no pause");
    drop(sim);
    g
}

#[test]
fn an_absorbed_on_deletion_pending_rides_the_original_top_card() {
    let g = absorbed_pending_run(Some(1)); // move the TOP (absorber) away
    assert!(
        g.players[1].hand.is_empty(),
        "㊳: the top card left the trash → the absorbed pending died with it"
    );
    assert!(g.pending.is_empty());
}

#[test]
fn moving_the_absorbed_source_card_leaves_the_pending_alive() {
    let g = absorbed_pending_run(Some(0)); // move the ABSORBED source card away
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "㊳: the box's own card moved, but the pending rides the TOP card and still fires"
    );
    assert!(g.pending.is_empty());
}

/// The link twin (Q5615/Q5648 — DIRECT precedent: "it will only be pending activation for
/// the [linked] Digimon card"; leaving the trash kills it). Stack `[S450-A]` + link
/// `[S450-L (Link [On Deletion] draw)]`; trash after the delete: `[S450-A(0), S450-L(1)]`;
/// the link pending anchors at slot 0 (the deleted Digimon card), NOT the link card's slot.
fn link_pending_run(move_ix: Option<usize>) -> Game {
    let r = registry();
    let mut g = main_game();
    let mut victim = Instance::new(10, vec!["S450-A".to_string()]);
    victim.links = vec![("S450-L".to_string()).into()];
    g.players[1].battle.push(victim);
    g.players[1].deck = vec![("S450-V".to_string()).into()];
    let mut sim = Sim::new(&mut g, &r, &[]);
    sim.apply_op(crate::OpData::Delete { iid: 10 }, None, 0, 1)
        .expect("no pause");
    drop(sim);
    assert_eq!(
        g.pending.first().and_then(|pe| pe.anchor),
        Some(ZoneAnchor::Trash { owner: 1, ix: 0 }),
        "Q5615/Q5648: the link [On Deletion] pends on the deleted DIGIMON card's slot"
    );
    let mut sim = Sim::new(&mut g, &r, &[]);
    if let Some(ix) = move_ix {
        sim.apply_op(
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(1, vec![ix])],
                bottom: true,
            }),
            None,
            1,
            1,
        )
        .expect("no pause");
    }
    sim.settle().expect("no pause");
    drop(sim);
    g
}

#[test]
fn a_link_on_deletion_pending_rides_the_deleted_digimon_card() {
    let g = link_pending_run(Some(0)); // move the deleted DIGIMON card away
    assert!(
        g.players[1].hand.is_empty(),
        "Q5615: the pending's carrier left the trash → the link effect can no longer activate"
    );
    assert!(g.pending.is_empty());
}

#[test]
fn moving_the_link_card_leaves_the_link_pending_alive() {
    let g = link_pending_run(Some(1)); // move the LINK card itself away
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "Q5615: the pending rides the Digimon card, not the link card it is printed on"
    );
    assert!(g.pending.is_empty());
}

// ─────────────── round 3 (A6 ii) / round 6: what the skip sentinel does to mandatory rows ───────────────

#[test]
fn q6866_kaguyamon_skip_all_still_resolves_both_mandatory_pendings() {
    // The skip sentinel (k == n+1) on an ALL-mandatory batch: Kaguyamon's [On Deletion] is
    // mandatory (its decline still bottom-decks) and ＜Fortitude＞ is 強制処理 (§16-27-3),
    // so the skippable section is empty and the press covers NOTHING. Both rows still
    // resolve, in default order — the engine's tolerance of a sentinel the two-section UI
    // cannot produce (round-4 N-6), which round 7 restored: round 6 briefly answered a
    // coverage-empty skip by handing the batch back to the picker, which re-raised the
    // IDENTICAL picker forever (SF-1). The user-ruled hand-back is untouched; it fires
    // after a skip that actually consumed rows (`after_the_skip_*`).
    let g = kaguyamon_run(3);
    assert!(
        g.players[0].battle.is_empty(),
        "the mandatory [On Deletion] still bottom-decked p0's Digimon under the skip"
    );
    assert!(
        g.players[1]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|c| c == "EX12-065")),
        "the mandatory ＜Fortitude＞ still replayed under the skip"
    );
    assert!(g.pending.is_empty(), "and the batch drained");
}

/// Two boxes that always do something and ask nothing — an all-mandatory batch, i.e. the
/// shape whose pending sequences have no optional part, but still require ordering.
static TWO_MANDATORY_VICTIM: CardDef = CardDef {
    effects: &[DRAW_TWO, SIBLING_DRAW],
    ..dgm("S450-MM", 3, 3000)
};

#[test]
fn a_declined_all_required_batch_still_asks_order_once() {
    // SF-1 as a regression, on a synthetic all-mandatory pair so it does not depend on the
    // §16 keyword machinery: press the skip sentinel and the batch must DRAIN. Before the
    // fix each press produced the same picker again (the review measured 8/8 rounds of no
    // progress) while permanently appending one `Answer` to the stored `Continuation` —
    // reachable from `POST /v1/matches/{id}/answer` even though the FE hides the button.
    let r = Registry::new(vec![&DELETER_PLAIN, &TWO_MANDATORY_VICTIM, &PLAIN_TOP]);
    let mut g = board("S450-DN", "S450-MM");
    g.players[1].deck = vec![("S450-A".to_string()).into(); 4];
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision
    );
    {
        let d = e.decision().expect("the picker decision is readable");
        let DecisionKind::ChoosePendingEffect { options } = &d.kind else {
            panic!("expected the §15-4-3 picker, got {:?}", d.kind);
        };
        assert_eq!(options.len(), 2);
    }
    assert_eq!(
        e.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Number(2)),
        StepResult::Idle,
        "default ordering then resolves both required bodies"
    );
    let g = e.game();
    assert_eq!(g.players[1].hand.len(), 3, "both mandatory rows resolved");
    assert!(g.pending.is_empty());
}

// ─────────────── round 3 (A7): the ＜Ascension＞ anchor tracks a mid-batch shift ───────────────

#[test]
fn ascension_ascends_the_deleted_card_after_its_anchor_shifted() {
    // A LOWER [TB] card (EX12-065) sits in the trash below the deleted EX12-047. The
    // [On Deletion] returns the LOWER card to the hand — the keyword pending's anchor
    // shifts Trash{1,1}→Trash{1,0} through the exit — and the accepted ＜Ascension＞ must
    // ascend EX12-047 itself, never the card that used to sit at its slot number.
    // (Revert the exit's shift-down arm → the stale slot points past the end → no ascend.)
    let r: &'static Registry = Box::leak(Box::new(full_registry()));
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S450-DN".to_string()]));
    g.players[1]
        .battle
        .push(Instance::new(10, vec!["EX12-047".to_string()]));
    g.players[1].trash = vec![("EX12-065".to_string()).into()];
    let mut e = Engine::new(g, r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision
    );
    // Picker: option 0 = [On Deletion]; its trash-return gate accepted; the pick takes the
    // LOWER [TB] card (index 0 = EX12-065).
    assert_eq!(
        e.answer_choice(Answer::Number(0)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    // The free-play gate never asks (EX12-065 is level 6 > 5) — this pause is the lone
    // ＜Ascension＞'s own you-may. Accept it.
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let g = e.game();
    assert_eq!(
        g.players[1]
            .security
            .last()
            .map(|s| (s.card.as_str(), s.faceup)),
        Some(("EX12-047", false)),
        "the ascended card IS the deleted EX12-047 — the anchor tracked the shift"
    );
    assert_eq!(
        g.players[1].hand,
        vec!["EX12-065".to_string()],
        "the [On Deletion] returned the LOWER card to the hand"
    );
    assert!(g.players[1].trash.is_empty());
}

// ────────── Q6815 (EX12-047): ＜Ascension＞ joins the §15-4-3 batch, accept/decline ──────────

/// p0's synthetic deleter [Main]-deletes p1's REAL Amaterasumon (EX12-047, ＜Ascension＞ +
/// `[On Deletion]`). Both pendings queue into one batch; the picker asks p1 (option 0 =
/// `[On Deletion]`, option 1 = ＜Ascension＞). Returns the paused engine right after the
/// picker answer `pick`.
fn amaterasumon_engine(pick: i32) -> (Engine<'static>, StepResult) {
    // `full_registry` leaks nothing: `Registry` holds `&'static CardDef`s, and the Engine
    // borrows the registry — keep it alive via Box::leak for the test's lifetime.
    let r: &'static Registry = Box::leak(Box::new(full_registry()));
    let mut g = main_game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["S450-DN".to_string()]));
    g.players[1]
        .battle
        .push(Instance::new(10, vec!["EX12-047".to_string()]));
    let mut e = Engine::new(g, r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision,
        "Q6815: the two pendings trigger simultaneously — the picker asks"
    );
    // Round 3 (A6): pin the keyword row's label (a Fortitude/Ascension swap must redden).
    {
        let d = e.decision().expect("the picker decision is readable");
        let DecisionKind::ChoosePendingEffect { options } = &d.kind else {
            panic!("expected the §15-4-3 picker, got {:?}", d.kind);
        };
        assert_eq!(options.len(), 2);
        assert_eq!(options[0].keyword, None);
        assert_eq!(
            options[1].keyword.as_deref(),
            Some("Ascension"),
            "the keyword row names ＜Ascension＞ (`play.kw.*` identifier)"
        );
        // ＜Ascension＞ is 任意処理 (§16-43-3): no mandatory mark — its you-may gate asks.

        // MF-1 negative direction (final pass; round-4 review caught this assertion as
        // CLAIMED-but-absent — it lands here for real): EX12-047's [On Deletion] is two
        // "you may"s (the trash return, then the free play), so declining every leading
        // question collapses the whole run — genuinely fully optional, and it files in the
        // skippable bottom section. Round 5 made that answer independent of what is in
        // hand (`the_amaterasumon_row_keeps_its_class_when_a_free_play_target_appears`).
        // Force the derivation to constant `true` and this reddens.
    }
    let sr = e.answer_choice(Answer::Number(pick));
    (e, sr)
}

#[test]
fn q6815_amaterasumon_on_deletion_first_then_ascension_ascends() {
    // [On Deletion] first, its trash-return DECLINED (the card must stay put for the
    // keyword), then the lone ＜Ascension＞ asks its own "you may" — accepted: the card
    // goes to the security top face down.
    let (mut e, sr) = amaterasumon_engine(0);
    // The [On Deletion]'s first gate: "return 1 [TB] card from your trash to the hand?"
    // (EX12-047 itself is a [TB] card sitting in the trash, so the gate IS asked).
    assert_eq!(sr, StepResult::AwaitDecision, "the trash-return gate");
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![])),
        StepResult::AwaitDecision,
        "declined — the lone ＜Ascension＞ then asks its own you-may"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    // Round 3 (A9): the accepted ascend is ATTRIBUTED (keyword line).
    assert!(
        e.completed_steps()[0].events.iter().any(|ev| matches!(
            ev,
            ClientEvent::KeywordActivated {
                keyword: Kw::Ascension,
                ..
            }
        )),
        "the accepted ＜Ascension＞ emits its KeywordActivated attribution line"
    );
    let g = e.game();
    assert_eq!(
        g.players[1]
            .security
            .last()
            .map(|s| (s.card.as_str(), s.faceup)),
        Some(("EX12-047", false)),
        "＜Ascension＞: the deleted card became the TOP security card, face down"
    );
    assert!(g.players[1].trash.is_empty());
}

#[test]
fn q6815_amaterasumon_ascension_first_kills_its_own_on_deletion() {
    // ＜Ascension＞ picked first: the picker click IS the you-may (§15-6 intent, —
    // no second confirmation), the card leaves the trash, and the pending [On Deletion]
    // dies mid-batch (Q6815, verbatim) — its trash-return gate is NEVER asked.
    let (e, sr) = amaterasumon_engine(1);
    assert_eq!(
        sr,
        StepResult::Idle,
        "no further questions: the [On Deletion] died with the ascend"
    );
    let g = e.game();
    assert_eq!(
        g.players[1]
            .security
            .last()
            .map(|s| (s.card.as_str(), s.faceup)),
        Some(("EX12-047", false))
    );
    assert!(
        g.players[1].hand.is_empty(),
        "the dead [On Deletion] moved nothing"
    );
    assert!(g.players[1].trash.is_empty());
    assert!(g.pending.is_empty());
}

#[test]
fn q6815_amaterasumon_ask_each_declines_both() {
    // The AskEach sentinel (the bot's standing answer, k == n): default queue order, each
    // gate asked — decline the [On Deletion]'s return AND the ＜Ascension＞ you-may: the
    // card simply stays in the trash.
    let (mut e, sr) = amaterasumon_engine(2);
    assert_eq!(sr, StepResult::AwaitDecision, "the trash-return gate");
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![])),
        StepResult::AwaitDecision,
        "the ＜Ascension＞ you-may still asks under AskEach"
    );
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    let g = e.game();
    assert_eq!(
        g.players[1].trash,
        vec!["EX12-047".to_string()],
        "declined ＜Ascension＞ leaves the card in the trash"
    );
    assert!(g.players[1].security.is_empty());
}

#[test]
fn q6819_amaterasumon_on_deletion_returning_itself_kills_ascension() {
    // The reverse direction through the SAME anchor: the [On Deletion]'s trash-return is
    // ACCEPTED and takes EX12-047 itself to the hand — the pending ＜Ascension＞'s card
    // left the trash, so the keyword never asks (Q6819's general wording).
    let (mut e, sr) = amaterasumon_engine(0);
    assert_eq!(sr, StepResult::AwaitDecision, "the trash-return gate");
    let mut r = e.answer_choice(Answer::Bool(true));
    // The return pick (its lone candidate is EX12-047 itself), then possibly the free-play
    // gate (no level ≤5 [TB] Digimon in hand — EX12-047 is level 6 — so it never asks).
    if r == StepResult::AwaitDecision {
        r = e.answer_choice(Answer::Indices(vec![0]));
    }
    assert_eq!(
        r,
        StepResult::Idle,
        "＜Ascension＞ never asked — its card left the trash"
    );
    let g = e.game();
    assert_eq!(
        g.players[1].hand,
        vec!["EX12-047".to_string()],
        "the [On Deletion] returned its own card to the hand"
    );
    assert!(g.players[1].security.is_empty(), "no ascend happened");
    assert!(g.pending.is_empty());
}

static MAY: PromptRef = PromptRef::new("may?", "may?", "may?", "may?");

/// Box 0 of the round-5 scoped-skip victim: a leading "draw 1 more?" over a draw that
/// happens either way — 強制發動 (the BT6-017 / ST24-13 shape).
const MANDATORY_TAILED: Effect = Effect::new(
    When::OnDeletion,
    EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            let extra = ctx.pick_yesno_prompt(&MAY)?;
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                player: ctx.controller,
                n: if extra { 2 } else { 1 },
            }]))
        },
    },
);

/// Box 1: the BT17-028 shape — two INDEPENDENT "you may"s, nothing if both are declined.
const TWO_INDEPENDENT_MAYS: Effect = Effect::new(
    When::OnDeletion,
    EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            let mut ops = Vec::new();
            if ctx.pick_yesno_prompt(&MAY)? {
                ops.push(crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                });
            }
            if ctx.pick_yesno_prompt(&MAY)? {
                ops.push(crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                });
            }
            Ok(if ops.is_empty() {
                crate::OutcomeData::Nothing
            } else {
                crate::OutcomeData::Sequence(ops)
            })
        },
    },
);

static SCOPE_VICTIM: CardDef = CardDef {
    effects: &[MANDATORY_TAILED, TWO_INDEPENDENT_MAYS],
    ..dgm("S450-SK", 3, 3000)
};

/// The round-6 ordering victim (the Q6866 shape with a skippable row wedged in): box 0 moves
/// THIS card out of the trash (mandatory, and it kills whatever is still pending on the
/// card), box 1 is the fully optional pair of you-mays, box 2 is a mandatory draw. After the
/// player resolves box 1 first, the ORDER of boxes 0 and 2 decides whether the draw happens.
static ORDER_VICTIM: CardDef = CardDef {
    effects: &[MOVER, TWO_INDEPENDENT_MAYS, SIBLING_DRAW],
    ..dgm("S450-OV", 3, 3000)
};

/// Delete the ordering victim, press the skip (3 options → `Number(4)`), and assert the
/// player can process the declined optional row, leaving two ordered rows. Returns the engine paused on
/// that second picker.
fn order_victim_after_skip() -> Engine<'static> {
    let r: &'static Registry = Box::leak(Box::new(Registry::new(vec![
        &DELETER_PLAIN,
        &ORDER_VICTIM,
        &PLAIN_TOP,
    ])));
    let mut g = board("S450-DN", "S450-OV");
    g.players[1].deck = vec![("S450-A".to_string()).into(); 4];
    let mut e = Engine::new(g, r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision,
        "three distinguishable boxes on the deleted card — the picker asks"
    );
    {
        let d = e.decision().expect("the picker decision is readable");
        let DecisionKind::ChoosePendingEffect { options } = &d.kind else {
            panic!("expected the §15-4-3 picker, got {:?}", d.kind);
        };
        assert_eq!(options.len(), 3);
    }
    assert_eq!(
        e.answer_choice(Answer::Number(4)),
        StepResult::AwaitDecision,
        "decline does not choose a processing order"
    );
    assert_eq!(
        e.answer_choice(Answer::Number(1)),
        StepResult::AwaitDecision,
        "choose the optional row first, before any draw"
    );
    {
        let d = e.decision().expect("the second picker is readable");
        let DecisionKind::ChoosePendingEffect { options } = &d.kind else {
            panic!("expected the §15-4-3 picker again, got {:?}", d.kind);
        };
        assert_eq!(options.len(), 2, "only the two unprocessed rows remain");
    }
    e
}

#[test]
fn after_the_skip_the_remaining_rows_still_choose_their_order_draw_first() {
    // Round 6 (user ruling 「我選a」), the order that keeps both: the draw resolves while the
    // card is still in the trash, then the self-mover moves it.
    let mut e = order_victim_after_skip();
    assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
    let g = e.game();
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "the draw row resolved first — and the skipped row drew nothing"
    );
    assert_eq!(
        g.players[1].deck.first().map(|card| card.as_str()),
        Some("S450-OV"),
        "the self-mover still ran after it"
    );
    assert!(g.pending.is_empty());
}

#[test]
fn after_the_skip_the_remaining_rows_still_choose_their_order_mover_first() {
    // The other order, through the SAME re-raised picker: the self-mover takes the card out
    // of the trash first, so the draw row's pending dies with it (Q6866/Q6819). This is the
    // decision one press used to make for the player.
    let mut e = order_victim_after_skip();
    assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
    let g = e.game();
    assert!(
        g.players[1].hand.is_empty(),
        "the draw row died when its card left the trash"
    );
    assert_eq!(
        g.players[1].deck.first().map(|card| card.as_str()),
        Some("S450-OV")
    );
    assert!(g.pending.is_empty());
}

#[test]
fn declining_independent_optionals_keeps_required_tail() {
    // Resolve the independent optional row first, then preserve the unconditional draw.
    let r = Registry::new(vec![&DELETER_PLAIN, &SCOPE_VICTIM, &PLAIN_TOP]);
    let mut g = board("S450-DN", "S450-SK");
    g.players[1].deck = vec![("S450-A".to_string()).into(); 4];
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision,
        "two distinguishable boxes on the deleted card — the §15-4-3 picker asks"
    );
    {
        let d = e.decision().expect("the picker decision is readable");
        let DecisionKind::ChoosePendingEffect { options } = &d.kind else {
            panic!("expected the §15-4-3 picker, got {:?}", d.kind);
        };
        assert_eq!(options.len(), 2);
    }
    // Skip (2 options → Number 3).
    assert_eq!(
        e.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision,
        "ordering remains necessary"
    );
    assert_eq!(
        e.answer_choice(Answer::Number(1)),
        StepResult::Idle,
        "the skippable row asks NEITHER of its two you-mays"
    );
    let g = e.game();
    assert_eq!(
        g.players[1].hand.len(),
        1,
        "only the mandatory row's unconditional draw happened"
    );
    assert!(g.pending.is_empty());
}

/// Box 0 of the round-6 residue victim: an unconditional draw of 2, no questions at all —
/// 強制発動, and the thing that would change the board under the OLD interleaved order.
const DRAW_TWO: Effect = Effect::new(
    When::OnDeletion,
    EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                player: ctx.controller,
                n: 2,
            }]))
        },
    },
);

/// Box 1: skippable ON THE PICKER'S BOARD (an empty hand makes the declined branch trivial),
/// but its "if you don't" tail reaches a REAL pick the moment the hand has cards.
const DECLINE_NEEDS_AN_EMPTY_HAND: Effect = Effect::new(
    When::OnDeletion,
    EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            if ctx.pick_yesno_prompt(&MAY)? {
                return Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]));
            }
            let hand = ctx.game.own_hand().len();
            if hand < 2 {
                return Ok(crate::OutcomeData::Nothing);
            }
            let indices = ctx.pick_cards(ctx.controller, CardZone::Hand, 1, 1)?;
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashFromHand {
                    player: ctx.controller,
                    indices,
                },
            ]))
        },
    },
);

static RESIDUE_VICTIM: CardDef = CardDef {
    effects: &[DRAW_TWO, DECLINE_NEEDS_AN_EMPTY_HAND],
    ..dgm("S450-RS", 3, 3000)
};

#[test]
fn the_player_can_resolve_declined_row_before_information_acquisition() {
    // The player, not the skip policy, chooses to process this row before drawing.
    let r = Registry::new(vec![&DELETER_PLAIN, &RESIDUE_VICTIM, &PLAIN_TOP]);
    let mut g = board("S450-DN", "S450-RS");
    g.players[1].deck = vec![("S450-A".to_string()).into(); 4];
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision
    );
    {
        let d = e.decision().expect("the picker decision is readable");
        let DecisionKind::ChoosePendingEffect { .. } = &d.kind else {
            panic!("expected the §15-4-3 picker, got {:?}", d.kind);
        };
    }
    assert_eq!(
        e.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Number(1)),
        StepResult::Idle,
        "the chosen declined row resolves before the mandatory draw"
    );
    let g = e.game();
    assert_eq!(g.players[1].hand.len(), 2, "only the mandatory draw ran");
    assert!(g.pending.is_empty());
}

// ───────────────────────────── the serde contract ─────────────────────────────

#[test]
fn an_anchor_survives_a_save_round_trip() {
    let mut g = main_game();
    g.pending.push(pending(
        "S450-T",
        1,
        Some(ZoneAnchor::Trash { owner: 1, ix: 3 }),
    ));
    g.pending
        .push(pending("S450-T", 0, Some(ZoneAnchor::Departed)));
    let json = serde_json::to_string(&g).expect("serialize");
    let back: Game = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(
        back.pending.first().and_then(|pe| pe.anchor),
        Some(ZoneAnchor::Trash { owner: 1, ix: 3 })
    );
    assert_eq!(
        back.pending.get(1).and_then(|pe| pe.anchor),
        Some(ZoneAnchor::Departed),
        "a crossed-out note stays crossed out across a save"
    );
}

#[test]
fn an_old_save_without_the_field_loads_fail_open() {
    // A legacy save has pendings with no `anchor` key at all: it must load with
    // `anchor: None` — the fail-open pre-fix behaviour for one resume window.
    let mut g = main_game();
    g.pending.push(pending(
        "S450-T",
        1,
        Some(ZoneAnchor::Trash { owner: 1, ix: 3 }),
    ));
    let mut v: serde_json::Value = serde_json::to_value(&g).expect("to_value");
    let Some(pe) = v
        .get_mut("pending")
        .and_then(|p| p.get_mut(0))
        .and_then(|p| p.as_object_mut())
    else {
        panic!("pending[0] is not an object");
    };
    assert!(
        pe.remove("anchor").is_some(),
        "the field was present to strip"
    );
    // Round 3 (A8): a pre-round-2 save also predates `kind` — strip it too.
    assert!(
        pe.remove("kind").is_some(),
        "the kind field was present to strip"
    );
    let back: Game = serde_json::from_value(v).expect("an old save still loads");
    assert_eq!(
        back.pending.first().and_then(|pe| pe.anchor),
        None,
        "absent anchor reads as None (fail open, the pre-fix behaviour)"
    );
    assert_eq!(
        back.pending.first().map(|pe| pe.kind.clone()),
        Some(PendingKind::Effect),
        "absent kind reads as Effect (every pre-fix pending was one)"
    );
}

#[test]
fn keyword_pendings_serialize_their_kind_on_the_wire() {
    // Round 3 (A8): the kind must actually LAND in a save — a `skip_serializing` slip would
    // silently downgrade every paused keyword pending to an effect-box lookup on resume.
    let mut g = main_game();
    let mut fort = pending("S450-F", 1, Some(ZoneAnchor::Trash { owner: 1, ix: 0 }));
    fort.kind = PendingKind::Fortitude;
    let mut asc = pending("S450-F", 1, Some(ZoneAnchor::Trash { owner: 1, ix: 0 }));
    asc.kind = PendingKind::Ascension;
    g.pending.push(fort);
    g.pending.push(asc);
    let json = serde_json::to_string(&g).expect("serialize");
    assert!(
        json.contains("\"Fortitude\""),
        "the Fortitude kind is on the wire"
    );
    assert!(
        json.contains("\"Ascension\""),
        "the Ascension kind is on the wire"
    );
    let back: Game = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(
        back.pending.first().map(|pe| pe.kind.clone()),
        Some(PendingKind::Fortitude)
    );
    assert_eq!(
        back.pending.get(1).map(|pe| pe.kind.clone()),
        Some(PendingKind::Ascension)
    );
}
