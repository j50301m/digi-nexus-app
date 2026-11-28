//! (BT25) Batch A — trigger / `When` family mechanism tests. Each builds throwaway
//! `CardDef` statics with the new `When`s / `Property` / provenance flags and drives them through
//! the REAL engine path (`Engine::act` / `resume`), failing if the mechanism is reverted.
//! Mirrors `tamer_evolution_and_progress_tests.rs` / `hand_trash_and_evolution_cost_tests.rs`.
//!
//! A1  ＜Ascension＞ (`Property::Ascension` + `Kw::Ascension`): optional trash→security-top on deletion.
//! A2  `When::OpponentHandAddedOrUnderTamerTrashed` — one box, two event kinds, one OPT key.
//! A3  `When::AnyLinkedOrUnsuspended` — one box, link + unsuspend halves, one OPT key.
//! A4  by-effect provenance (`Event::AnyPlayed`/`Event::Digivolved` `by_effect`, the `Instance`
//!     flags) + `When::AnyPlayedOrAnyDigivolved` + `When::DigimonPlayedOrDigivolvedByEffect`.

use crate::*;

// ───────────────────────────── shared test-card builders ─────────────────────────────

const fn dgm(number: &'static str, colors: &'static [Color], level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors,
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 20;
    g.next_iid = 100;
    g
}

// A no-effect filler Digimon (deck stock / play fodder).
static FILL: CardDef = dgm("T-FILL", &[Color::Red], 3, 3000);

// ═══════════════════════════ A1: ＜Ascension＞ ═══════════════════════════
//
// BT25-034 Angemon: "＜Ascension＞ (When this Digimon is deleted, you may place this card as the
// top security card.)" — the ＜Fortitude＞-sibling deletion-site reaction. Unlike ＜Fortitude＞ it
// has NO digivolution-card requirement (a single-card stack qualifies) and it is OPTIONAL.

static ASC: CardDef = CardDef {
    properties: &[Property::Ascension],
    ..dgm("T-ASC", &[Color::Yellow], 4, 5000)
};
// A p0 Tamer whose [Main] deletes the opponent's iid-10 Digimon by effect.
static DELETER: CardDef = CardDef {
    number: "T-DELETER",
    name: "T-DELETER",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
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
                    iid: ctx.game.test_reference(10),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
// A p0 Tamer whose [Main] grants iid 10 ＜Ascension＞ (the Kw mirror) then deletes it.
static GRANT_DELETER: CardDef = CardDef {
    number: "T-GRDEL",
    name: "T-GRDEL",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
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
                        keyword: Kw::Ascension,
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

fn a1_game(reg_cards: &[&'static CardDef], victim: &str) -> (Game, Registry) {
    let reg = Registry::new(reg_cards.to_vec());
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-DELETER"));
    g.players[1].battle.push(on_field(10, victim));
    (g, reg)
}

// Yes: the deleted single-card stack goes from the trash to the OWNER's security TOP, face down.
// Revert the ＜Ascension＞ enqueue in `enqueue_deletion_triggers` → no prompt, the card stays
// trashed (round 2: the reaction rides the §15-4-3 batch, not the delete tail).
#[test]
fn a1_ascension_yes_places_deleted_card_on_owners_security_top_face_down() {
    let (mut g, _) = a1_game(&[&ASC, &DELETER], "T-ASC");
    // Pre-existing security card so "top" (Vec tail) is distinguishable from "bottom".
    g.players[1].security = vec![SecCard::down("T-FILL".into())];
    let reg = Registry::new(vec![&ASC, &DELETER, &FILL]);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "＜Ascension＞ asks the owner (optional 'you may')"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the Digimon was deleted"
    );
    assert!(
        !c.players[1].trash.iter().any(|t| t == "T-ASC"),
        "the deleted card left the trash"
    );
    assert_eq!(c.players[1].security.len(), 2);
    let top = c.players[1].security.last().expect("security top");
    assert_eq!(top.card, "T-ASC", "placed on TOP of the OWNER's security");
    assert!(!top.faceup, "placed face down (§3-1-3-5)");
}

// No: declining leaves the card in the trash (the "you may" half).
#[test]
fn a1_ascension_declined_leaves_card_in_trash() {
    let (g, reg) = a1_game(&[&ASC, &DELETER], "T-ASC");
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[1].trash.iter().any(|t| t == "T-ASC"),
        "declined — the card stays in the trash"
    );
    assert!(c.players[1].security.is_empty(), "no security add");
}

// A GRANTED ＜Ascension＞ (`Kw::Ascension` buff, no printed icon) fires too — the keyword presence
// is captured via the single `has_keyword` WHILE the instance is live (the ＜Fortitude＞ BUG-8
// rule). Revert the live capture (re-read after removal) or drop the `Kw` mirror → no prompt.
#[test]
fn a1_granted_ascension_fires() {
    let reg = Registry::new(vec![&FILL, &GRANT_DELETER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-GRDEL"));
    g.players[1].battle.push(on_field(10, "T-FILL")); // no printed ＜Ascension＞
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision,
        "granted ＜Ascension＞ still offers the placement"
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1].security.last().map(|s| s.card.as_str()),
        Some("T-FILL"),
        "the granted-keyword card ascended to the security top"
    );
}

// Lens-2 P2-1 regression (revert-proof: remove the Digimon gate on the ＜Ascension＞ enqueue in
// `enqueue_deletion_triggers` and this fails): "when this DIGIMON is deleted" is Digimon-scoped
// — a TAMER deleted while carrying a granted ＜Ascension＞ must NOT be offered the ascend (it
// stays in the trash).
#[test]
fn a1_granted_ascension_on_a_tamer_does_not_fire() {
    static TAMER_VICTIM: CardDef = CardDef {
        number: "T-TAMV",
        name: "T-TAMV",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&TAMER_VICTIM, &GRANT_DELETER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-GRDEL"));
    g.players[1].battle.push(on_field(10, "T-TAMV"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle,
        "no ascend offer for a deleted Tamer"
    );
    let c = e.committed();
    assert!(c.players[1].security.is_empty(), "nothing ascended");
    assert_eq!(
        c.players[1].trash,
        vec!["T-TAMV".to_string()],
        "the Tamer stays in the trash"
    );
}

// ═══════════ A2: When::OpponentHandAddedOrUnderTamerTrashed — one box, one OPT key ═══════════
//
// BT25-029 MirageGaogamon: "[All Turns] [Once Per Turn] When effects add cards to your opponent's
// hand or trash cards from under your Tamers, …". The draw is the trigger canary.

static A2_REACT: CardDef = CardDef {
    effects: &[Effect::new(
        When::OpponentHandAddedOrUnderTamerTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("T-A2R", &[Color::Blue], 6, 12000)
};
// p0 Tamer: [Main] the controller's EFFECT adds 1 card to the OPPONENT's hand.
static OPP_DRAW: CardDef = CardDef {
    number: "T-OPPDRAW",
    name: "T-OPPDRAW",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller ^ 1,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
// p0 Tamer: [Main] trash the bottom stored face-down card of the controller's first stocked Tamer.
static UT_TRASHER: CardDef = CardDef {
    number: "T-UTTRASH",
    name: "T-UTTRASH",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let ops = ctx
                    .game
                    .battle(ctx.controller)
                    .find(|i| i.face_down_under_count() > 0)
                    .map(|i| vec![crate::OpData::TrashUnderTamerFacedownBottom { tamer: i.iid() }])
                    .unwrap_or_default();
                Ok(crate::OutcomeData::Sequence(ops))
            },
        },
    )],
    ..CardDef::EMPTY
};
// A plain storage Tamer.
static STORE: CardDef = CardDef {
    number: "T-STORE",
    name: "T-STORE",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

fn a2_game() -> (Game, Registry) {
    let reg = Registry::new(vec![&A2_REACT, &OPP_DRAW, &UT_TRASHER, &STORE, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-A2R")); // the combined reactor
    g.players[0].battle.push(on_field(2, "T-OPPDRAW"));
    g.players[0].battle.push(on_field(3, "T-UTTRASH"));
    let mut store = on_field(4, "T-STORE");
    store.set_stored_facedown(vec!["T-FILL".into()]);
    g.players[0].battle.push(store);
    g.players[0].deck = vec!["T-FILL".into(); 6];
    g.players[1].deck = vec!["T-FILL".into(); 6];
    (g, reg)
}

// The opponent-hand-add half fires (delivered by the bespoke hand-add opponent-side scan via
// `responds_to`); a second trigger of the OTHER half the same turn is swallowed by the ONE
// §15-14-1 OPT key. Revert the `responds_to` arm → no draw; split the box into two effects →
// the second activation draws again and the OPT assertion fails.
#[test]
fn a2_hand_add_half_fires_and_shares_one_opt_key_with_under_tamer_half() {
    let (g, reg) = a2_game();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1].hand.len(),
        1,
        "the effect drew for the opponent"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the hand-add half fired (+1 draw)"
    );
    // Same turn, the OTHER half: the under-Tamer trash must NOT re-fire the one box.
    assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 4)
            .is_some_and(|i| i.stored_facedown().is_empty()),
        "the stored card was trashed"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "[Once Per Turn] is ONE key across both halves — no second draw"
    );
}

// The under-Tamer-trash half fires on its own (delivered by the bespoke owner-board sweep).
#[test]
fn a2_under_tamer_half_fires_alone() {
    let (g, reg) = a2_game();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the under-Tamer half fired (+1 draw)"
    );
}

// Scoping negative: the reactor reacts to the OPPONENT's hand growing — the same box sitting on
// the GROWER's own field must not fire (the sweep scans it only for the own-side `When`s).
#[test]
fn a2_growers_own_combined_box_does_not_fire() {
    let reg = Registry::new(vec![&A2_REACT, &OPP_DRAW, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(2, "T-OPPDRAW"));
    g.players[1].battle.push(on_field(10, "T-A2R")); // the reactor on the GROWER's side
    g.players[1].deck = vec!["T-FILL".into(); 6];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1].hand.len(),
        1,
        "only the effect's own draw — the grower-side combined box must NOT fire on its OWN hand"
    );
}

// ═══════════ A3: When::AnyLinkedOrUnsuspended — one box, one OPT key ═══════════
//
// BT25-060 Rebootmon: "[All Turns] [Once Per Turn] When this Digimon gets linked or unsuspends, …".
// The run gates self (`host`/`iid` == self) per the BT21 N7 `AnyLinked` convention.

static A3_HOST: CardDef = CardDef {
    effects: &[Effect::new(
        When::AnyLinkedOrUnsuspended,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let is_self = match ctx.event {
                    crate::LiveEvent::Linked { ref members } => members
                        .iter()
                        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone()),
                    crate::LiveEvent::Unsuspended { ref members } => members
                        .iter()
                        .any(|m| Some(m.iid.clone()) == ctx.self_iid.clone()),
                    _ => false,
                };
                if !is_self {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("T-A3H", &[Color::Green], 4, 4000)
};
static A3_LINK: CardDef = CardDef {
    number: "T-A3LINK",
    name: "T-A3LINK",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(0),
    link: Some(LinkReq {
        min_level: Some(4),
        traits: &[],
        name: None,
        cost: 0,
        name_exact: None,
        in_text: None,
    }),
    ..CardDef::EMPTY
};
// p0 Tamer: [Main] suspend then unsuspend iid 1 (a real suspended→unsuspended transition, so the
// single `Sim::unsuspend` emits `Event::Unsuspended`).
static A3_CYCLER: CardDef = CardDef {
    number: "T-A3CYC",
    name: "T-A3CYC",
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
                    crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    },
                    crate::OpData::Unsuspend {
                        iid: ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn a3_game() -> (Game, Registry) {
    let reg = Registry::new(vec![&A3_HOST, &A3_LINK, &A3_CYCLER, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-A3H"));
    g.players[0].battle.push(on_field(2, "T-A3CYC"));
    g.players[0].hand = vec!["T-A3LINK".into()];
    g.players[0].deck = vec!["T-FILL".into(); 6];
    (g, reg)
}

// The link half fires (via the `enqueue_any_linked_observers` sweep + `responds_to`); a later
// unsuspend the same turn is swallowed by the ONE OPT key. Revert the `responds_to` arm → 0 draws.
#[test]
fn a3_link_half_fires_and_shares_one_opt_key_with_unsuspend_half() {
    let (g, reg) = a3_game();
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[0].battle[0]
            .links
            .iter()
            .any(|card| card.number() == &"T-A3LINK".to_string()),
        "the link attached"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the gets-linked half fired (+1 draw)"
    );
    // Same turn: suspend→unsuspend must NOT re-fire the one box.
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].battle[0].suspended,
        "cycled back to unsuspended"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "[Once Per Turn] is ONE key across both halves — no second draw"
    );
}

// The unsuspend half fires on its own (via the `Event::Unsuspended` broadcast).
#[test]
fn a3_unsuspend_half_fires_alone() {
    let (g, reg) = a3_game();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].hand.len(),
        2,
        "the unsuspend half fired (+1 draw over the link card)"
    );
}

// ═══════════ A4: by-effect provenance + the two any-player combined Whens ═══════════

// BT25-028 Dianamon / BT25-077 Bacchusmon: "[All Turns] [Once Per Turn] When any Digimon are
// played or digivolve, …" — any player, both event kinds, one OPT key.
static A4_ANY: CardDef = CardDef {
    effects: &[Effect::new(
        When::AnyPlayedOrAnyDigivolved,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("T-A4ANY", &[Color::Purple], 6, 12000)
};
// BT25-058 Callismon: "[All Turns] [Once Per Turn] When effects play or digivolve any Digimon, …"
// — dispatch-gated to effect-driven halves only (no run-side gate: a normal play/digivolve must
// not even burn the OPT key). `once_per_turn: false` here so each qualifying event is countable.
static A4_FX: CardDef = CardDef {
    effects: &[Effect::new(
        When::DigimonPlayedOrDigivolvedByEffect,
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
    ..dgm("T-A4FX", &[Color::Black], 6, 12000)
};
// A rider probe: draws ONLY when the carried event says the play/digivolve was by-effect —
// the BT25-077 Bacchusmon rider shape reading the A4 `by_effect` event payload.
static A4_RIDER: CardDef = CardDef {
    effects: &[Effect::new(
        When::AnyPlayedOrAnyDigivolved,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let by_effect = match ctx.event {
                    crate::LiveEvent::CardsPlayed { .. } => {
                        ctx.event.effect_plays().next().is_some()
                    }
                    crate::LiveEvent::Digivolved { by_effect, .. } => by_effect,
                    _ => false,
                };
                if !by_effect {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("T-A4RIDE", &[Color::Black], 6, 12000)
};
static A4_UP: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    }],
    ..dgm("T-A4UP", &[Color::Red], 4, 5000)
};
// A Lv.5 over T-A4UP — the provenance-reset probe's NORMAL digivolve line.
static A4_UP2: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    ..dgm("T-A4UP2", &[Color::Red], 5, 7000)
};
// p0 Tamer: [Main] play the OPPONENT's trash card 0 for free (an effect play on the OTHER side).
static A4_OPP_PLAYER: CardDef = CardDef {
    number: "T-A4OPL",
    name: "T-A4OPL",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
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
                    crate::OpData::PlayCardFromZone {
                        player: ctx.controller ^ 1,
                        zone: Zone::Trash,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
// p0 Tamer: [Main] effect-digivolve iid 1 into the controller's hand card 0 for 0.
static A4_FX_DIGI: CardDef = CardDef {
    number: "T-A4FXD",
    name: "T-A4FXD",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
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
                    crate::OpData::EffectDigivolveFromHand {
                        target: ctx.game.test_reference(1),
                        hand_index: 0,
                        payment: Payment::Specified(0),
                        controller: 0,
                        requirements: RequirementMode::IGNORE_ALL,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn a4_registry() -> Registry {
    Registry::new(vec![
        &A4_ANY,
        &A4_FX,
        &A4_RIDER,
        &A4_UP,
        &A4_UP2,
        &A4_OPP_PLAYER,
        &A4_FX_DIGI,
        &FILL,
    ])
}

// The play half (any player: an OPPONENT-side effect play still fires the reactor) and the
// digivolve half share ONE OPT key. Revert the `responds_to(WhenPlayed)` arm → the play never
// fires; revert the `emit_digivolved` both-boards sweep → the digivolve never fires.
#[test]
fn a4_any_played_or_digivolved_fires_on_any_side_and_shares_one_opt_key() {
    // (a) an opponent-side EFFECT play fires the p0 reactor.
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-A4ANY"));
    g.players[0].battle.push(on_field(2, "T-A4OPL"));
    g.players[1].trash = vec!["T-FILL".into()];
    g.players[0].deck = vec!["T-FILL".into(); 6];
    let reg = a4_registry();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1].battle.len(),
        1,
        "the opponent's Digimon was played"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the play half fired for the OPPONENT's play (any player)"
    );

    // (b) fresh game: a normal play fires it, then a same-turn digivolve is swallowed (ONE key).
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-A4ANY"));
    g.players[0].battle.push(on_field(2, "T-FILL"));
    g.players[0].hand = vec!["T-FILL".into(), "T-A4UP".into()];
    g.players[0].deck = vec!["T-FILL".into(); 6];
    let reg = a4_registry();
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    let c = e.committed();
    // hand: 2 − 1 played + 1 reactor draw = 2.
    assert_eq!(c.players[0].hand.len(), 2, "the play half fired (+1 draw)");
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    // hand: 2 − 1 (digivolved) + 1 (§8-1-3 bonus draw) = 2 — NO reactor draw (OPT one key).
    assert_eq!(
        c.players[0].hand.len(),
        2,
        "[Once Per Turn] is ONE key across the play and digivolve halves"
    );
}

// The digivolve half alone: the PLAYER's own digivolve fires the reactor (by_effect is
// irrelevant for `AnyPlayedOrAnyDigivolved` — it hears every digivolve).
#[test]
fn a4_any_combined_fires_on_player_digivolve() {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-A4ANY"));
    g.players[0].battle.push(on_field(2, "T-FILL"));
    g.players[0].hand = vec!["T-A4UP".into()];
    g.players[0].deck = vec!["T-FILL".into(); 6];
    let reg = a4_registry();
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    // hand: 1 − 1 (digivolved) + 1 (§8-1-3 bonus) + 1 (reactor) = 2.
    assert_eq!(
        c.players[0].hand.len(),
        2,
        "the digivolve half fired (+1 draw)"
    );
}

// BT25-058: the by-effect combined box fires on an effect play AND an effect digivolve, and does
// NOT fire (nor burn anything) on a normal play / player digivolve. Revert the dispatch gating
// (`if by_effect`) in `emit_digivolved` or the `responds_to(WhenPlayedByEffect)` arm → fails.
#[test]
fn a4_by_effect_combined_fires_only_on_effect_play_and_effect_digivolve() {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-FILL")); // digivolve target
    g.players[0].battle.push(on_field(2, "T-A4FX")); // the by-effect reactor
    g.players[0].battle.push(on_field(3, "T-A4OPL")); // effect-play driver
    g.players[0].battle.push(on_field(4, "T-A4FXD")); // effect-digivolve driver
    g.players[0].hand = vec!["T-A4UP".into(), "T-FILL".into()];
    g.players[1].trash = vec!["T-FILL".into()];
    g.players[0].deck = vec!["T-FILL".into(); 8];
    let reg = a4_registry();
    let mut e = Engine::new(g, &reg);
    // (a) a NORMAL play must not fire it.
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 1 }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().players[0].hand.len(),
        1,
        "a normal play must NOT fire the by-effect box"
    );
    // (b) an EFFECT play (of the OPPONENT's Digimon, even) fires it.
    assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
    assert_eq!(
        e.committed().players[0].hand.len(),
        2,
        "the effect-play half fired (+1 draw)"
    );
    // (c) an EFFECT digivolve fires it (hand card 0 = T-A4UP onto iid 1).
    assert_eq!(e.act(Action::ActivateMain { iid: 4 }), StepResult::Idle);
    let c = e.committed();
    // hand: 2 − 1 (digivolved away) + 1 (§8-1-3 bonus) + 1 (reactor) = 3.
    assert_eq!(
        c.players[0].hand.len(),
        3,
        "the effect-digivolve half fired (+1 draw)"
    );
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.iid == 1 && i.stack_top().is_some_and(|t| t == "T-A4UP")),
        "the effect digivolve resolved"
    );
}

// A player digivolve must not fire the by-effect box (the digivolve-half dispatch gate).
#[test]
fn a4_by_effect_combined_silent_on_player_digivolve() {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-FILL"));
    g.players[0].battle.push(on_field(2, "T-A4FX"));
    g.players[0].hand = vec!["T-A4UP".into()];
    g.players[0].deck = vec!["T-FILL".into(); 6];
    let reg = a4_registry();
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }),
        StepResult::Idle
    );
    // hand: 1 − 1 + 1 (§8-1-3 bonus only) = 1 — NO reactor draw.
    assert_eq!(
        e.committed().players[0].hand.len(),
        1,
        "a player digivolve must NOT fire the by-effect box"
    );
}

// The BT25-077 rider shape: the SAME any-player box reads the event's `by_effect` payload —
// true on an effect play, false on a normal play. Revert the `Event::AnyPlayed.by_effect`
// threading → the effect play reads false and the draw disappears.
#[test]
fn a4_event_by_effect_payload_distinguishes_effect_plays() {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-A4RIDE"));
    g.players[0].battle.push(on_field(2, "T-A4OPL"));
    g.players[0].hand = vec!["T-FILL".into()];
    g.players[1].trash = vec!["T-FILL".into()];
    g.players[0].deck = vec!["T-FILL".into(); 6];
    let reg = a4_registry();
    let mut e = Engine::new(g, &reg);
    // A normal play: the rider sees by_effect == false → no draw.
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().players[0].hand.len(),
        0,
        "normal play: rider silent"
    );
    // An effect play: the rider sees by_effect == true → +1 draw.
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    assert_eq!(
        e.committed().players[0].hand.len(),
        1,
        "effect play: the rider read `by_effect: true` off the event"
    );
}

// The Instance provenance flags: `entered_by_effect` is set at the effect-play chokes only, and
// `digivolved_by_effect` tracks the CURRENT top's arrival (set by an effect digivolve, RE-SET to
// false by a later normal digivolve). Revert the flag writes → fails.
#[test]
fn a4_instance_provenance_flags() {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "T-FILL")); // effect-digivolve target
    g.players[0].battle.push(on_field(3, "T-A4OPL")); // effect-play driver (plays for OPPONENT)
    g.players[0].battle.push(on_field(4, "T-A4FXD")); // effect-digivolve driver
    g.players[0].hand = vec!["T-A4UP".into(), "T-FILL".into(), "T-A4UP2".into()];
    g.players[1].trash = vec!["T-FILL".into()];
    g.players[0].deck = vec!["T-FILL".into(); 8];
    let reg = a4_registry();
    let mut e = Engine::new(g, &reg);
    // (a) a normal play: entered_by_effect == false.
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 1 }),
        StepResult::Idle
    );
    let normal_played = e.committed().players[0]
        .battle
        .iter()
        .rfind(|i| i.stack() == vec!["T-FILL".to_string()])
        .expect("the played instance")
        .clone();
    assert!(
        !normal_played.entered_by_effect,
        "a normal play is not by-effect"
    );
    // (b) an effect play (for the opponent): entered_by_effect == true.
    assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
    let c = e.committed();
    let fx_played = c.players[1]
        .battle
        .first()
        .expect("the effect-played instance");
    assert!(
        fx_played.entered_by_effect,
        "an effect play sets entered_by_effect"
    );
    assert!(
        !fx_played.digivolved_by_effect,
        "a play never sets the digivolve flag"
    );
    // (c) an effect digivolve on iid 1: digivolved_by_effect == true.
    assert_eq!(e.act(Action::ActivateMain { iid: 4 }), StepResult::Idle);
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("the host");
    assert!(
        host.digivolved_by_effect,
        "an effect digivolve sets digivolved_by_effect"
    );
    // (d) a later NORMAL player digivolve on the SAME instance (T-A4UP → T-A4UP2) RE-SETS the
    // flag to false — the flag reflects the CURRENT top's provenance, not "ever effect-digivolved".
    let up2_idx = c.players[0]
        .hand
        .iter()
        .position(|h| h == "T-A4UP2")
        .expect("T-A4UP2 in hand");
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: up2_idx,
            target: 1,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .is_some_and(|i| !i.digivolved_by_effect),
        "a later player digivolve re-sets the provenance to false"
    );
}
