//! (BT12 "Across Time") — engine-mechanism tests: N1–N5 + E1–E3. Each builds throwaway
//! `CardDef` statics (or reuses a backfilled real card) and drives them through the public `Engine`
//! surface (or the shared `Sim` helpers / pure board reads). Mirrors `live_card_overrides_tests.rs`.
//!
//! N1  `CardDef::prints_save` (§4-23 "card with ＜Save＞ in its text") surfaced through the digivolve
//!     line gate, the DigiXros material slot, and the `Filter`/`CardFilter` targeting predicates.
//! N2  `When::SecurityChecked` + `Event::SecurityChecked` — an attacker self-trigger fired once per
//!     security check, after the [Security] effects and before the Security-Digimon battle.
//! N3  `[Trash][Your Turn]` reactor — a `ActiveAt::Trash` effect reacting to a board event, paying
//!     "return this trash card to the bottom of your deck".
//! N4  `BuffKind::TreatTamerAsDigimon` — a Tamer becomes an attackable/attacking/§17-deletable
//!     battle Digimon for the turn, routed through the one `is_field_digimon`/`effective_dp` reads.
//! N5  `Op::PlaceUnderAsDigivolution` extended to place an OPPONENT Digimon under an OPPONENT Tamer.
//! E1  `tamer_digivolve_discount` two-cost extension (suspend + place an under-Tamer card).
//! E2  `SpiritEvolution::name` — a name-keyed spirit-evolution onto a specifically-named Tamer.
//! E3  `RuleLock::OpponentOptionSecurity` — suppress the opponent's Option [Security] effects.

use crate::sim::Reader;
use crate::*;

// ───────────────────────────── shared test helpers ─────────────────────────────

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
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g
}

fn sec(card: &str) -> SecCard {
    SecCard {
        card: (card.to_string()).into(),
        faceup: false,
    }
}

// ════════════════════════════════════ N1 ════════════════════════════════════
// `prints_save` (§4-23) is a static printed-text fact, read identically from any zone.

// A Digimon that PRINTS ＜Save＞ (the §4-23-1/3 case).
static SAVE_PRINTER: CardDef = CardDef {
    number: "T-SAVE",
    name: "Savemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    prints_save: true,
    ..CardDef::EMPTY
};

// A Digimon that only REFERENCES "has ＜Save＞ in its text" but does not print the icon (§4-23-2):
// `prints_save: false`.
static NON_PRINTER: CardDef = CardDef {
    number: "T-NOSAVE",
    name: "Nosavemon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

// A Lv.3 whose ONLY digivolve line is "from a Lv.2 with ＜Save＞ in its text" — it can ONLY be
// digivolved from a `prints_save` source.
static SAVE_DIGIVOLVER: CardDef = CardDef {
    number: "T-SAVEDIG",
    name: "Savedigmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 1,
        prints_save: true,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};

#[test]
fn n1_prints_save_helper_reads_card_def() {
    assert!(crate::card_def::prints_save(&SAVE_PRINTER));
    assert!(!crate::card_def::prints_save(&NON_PRINTER));
}

#[test]
fn n1_digivolve_line_requires_save_text_source() {
    let line = &SAVE_DIGIVOLVER.digivolve[0];
    // A ＜Save＞-printing Lv.2 source satisfies the line; a non-printing one does NOT.
    assert!(crate::sim::digivolve_line_ok(
        line,
        &crate::LiveCard::loose(&SAVE_PRINTER)
    ));
    assert!(!crate::sim::digivolve_line_ok(
        line,
        &crate::LiveCard::loose(&NON_PRINTER)
    ));
}

#[test]
fn n1_xros_material_slot_requires_save_text() {
    let slot = XrosMaterialSpec {
        prints_save: true,
        ..XrosMaterialSpec::EMPTY
    };
    assert!(slot.matches(&LiveCard::loose(&SAVE_PRINTER)));
    assert!(!slot.matches(&LiveCard::loose(&NON_PRINTER)));
    // A slot WITHOUT the constraint matches both (default `false`).
    let any = XrosMaterialSpec {
        ..XrosMaterialSpec::EMPTY
    };
    assert!(
        any.matches(&LiveCard::loose(&SAVE_PRINTER)) && any.matches(&LiveCard::loose(&NON_PRINTER))
    );
}

#[test]
fn n1_filter_and_cardfilter_save_predicate() {
    let reg = Registry::new(vec![&SAVE_PRINTER, &NON_PRINTER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-SAVE"]));
    g.players[0].battle.push(on_field(2, &["T-NOSAVE"]));
    // "your Digimon with ＜Save＞ in its text" matches only the printer.
    let f = crate::FilterData::your_digimon()
        .in_text(const { &TextRef::test_family(TextFamily::Save) });
    assert_eq!(f.legal(&g, &reg, 0), vec![1]);
    // The zone-card `CardFilter` reads the same fact.
    let cf = CardFilter::any().in_text(const { &TextRef::test_family(TextFamily::Save) });
    assert!(cf.matches(Some(LiveCard::loose(&SAVE_PRINTER))));
    assert!(!cf.matches(Some(LiveCard::loose(&NON_PRINTER))));
}

#[test]
fn n1_backfilled_real_cards_print_save() {
    // The 17 backfilled BT10/BT11 ＜Save＞ printers carry the §4-23 fact; ＜Material Save＞ cards don't.
    let reg = crate::card_registry();
    for c in [
        "BT10-008", "BT10-049", "BT10-077", "BT11-015", "BT11-031", "BT11-077", "BT11-081",
    ] {
        assert!(
            reg.get(c).is_some_and(crate::card_def::prints_save),
            "{c} should print ＜Save＞"
        );
    }
    // ＜Material Save＞ cards (§4-23-4 — different icon) must NOT be flagged.
    for c in ["BT10-009", "BT10-111", "BT11-009", "BT11-019"] {
        assert!(
            reg.get(c).is_some_and(|d| !crate::card_def::prints_save(d)),
            "{c} prints ＜Material Save＞, not ＜Save＞"
        );
    }
}

// ════════════════════════════════════ N2 ════════════════════════════════════
// `When::SecurityChecked` fires the checker's own self-trigger once per security check.

// An attacker whose INHERITED box is "[Your Turn] when this Digimon checks an opponent's security,
// gain 2 memory" — the BT12-088 shape (minus the DP threshold, which is the card file's concern).
static N2_ATTACKER: CardDef = CardDef {
    number: "T-N2ATK",
    name: "Checkmon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    effects: &[Effect::new(
        When::SecurityChecked,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                // Self-scoped: the event is keyed to the attacker, so it only reaches the checker.
                let crate::LiveEvent::SecurityChecked { ref attacker, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                assert!(
                    ctx.self_iid.clone() == Some(attacker.clone()),
                    "self-trigger on the checker"
                );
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

// A plain Option in security (no [Security] effect) — just gets checked + trashed.
static N2_SEC_OPT: CardDef = CardDef {
    number: "T-N2SEC",
    name: "Secopt",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

#[test]
fn n2_security_check_fires_checker_self_trigger_once() {
    let reg = Registry::new(vec![&N2_ATTACKER, &N2_SEC_OPT]);
    let mut g = main_game();
    g.memory = 0;
    // Attacker on player 0's side; player 1 has 2 security cards (so the check could process two
    // were ＜Security A. +1＞ present — here count is 1, one card checked).
    g.players[0].battle.push(on_field(1, &["T-N2ATK"]));
    g.players[1].security = vec![sec("T-N2SEC"), sec("T-N2SEC")];
    let mut e = Engine::new(g, &reg);
    // Direct attack on the player → §13 security check.
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    // The self-trigger fired exactly once (gain 2 memory). The attack gives the attacker's
    // controller (player 0) the gain — `memory` is from player 0's perspective at game start.
    assert_eq!(
        c.memory, 2,
        "SecurityChecked self-trigger gained 2 memory once"
    );
}

// An attacker that PRINTS ＜Security Attack +1＞ (so a single attack checks 2 security cards) AND
// carries the same SecurityChecked self-trigger — proves the event is emitted ONCE per check
// invocation, not once per checked card.
static N2_SA_ATTACKER: CardDef = CardDef {
    number: "T-N2SA",
    name: "SecAtkmon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    properties: &[Property::SecurityAttack(1)], // §16-4: checks 1 + 1 = 2 cards
    effects: &[Effect::new(
        When::SecurityChecked,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::SecurityChecked { ref attacker, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                assert!(
                    ctx.self_iid.clone() == Some(attacker.clone()),
                    "self-trigger on the checker"
                );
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
fn n2_security_check_fires_once_under_security_attack_plus_one() {
    // ＜Security A. +1＞ → the attack checks 2 security cards, but `Event::SecurityChecked` is emitted
    // ONCE per check invocation (security.rs §13), so the self-trigger fires EXACTLY once: +2 memory,
    // not +4. Two security cards present so both checks actually process (not security-exhaustion).
    let reg = Registry::new(vec![&N2_SA_ATTACKER, &N2_SEC_OPT]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0].battle.push(on_field(1, &["T-N2SA"]));
    g.players[1].security = vec![sec("T-N2SEC"), sec("T-N2SEC")];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    // Both security cards were checked (security emptied) — confirms the count was 2.
    assert!(
        c.players[1].security.is_empty(),
        "both security cards checked (＜Sec A. +1＞)"
    );
    // The self-trigger STILL fired exactly once despite 2 cards checked: +2, not +4.
    assert_eq!(
        c.memory, 2,
        "SecurityChecked self-trigger fired ONCE per check invocation even with ＜Sec A. +1＞"
    );
}

// ════════════════════════════════════ N3 ════════════════════════════════════
// `[Trash][Your Turn]` reactor — a `ActiveAt::Trash` effect reacts to a board event while in trash.

// A trash-zone reactor: "[Trash][Your Turn] when one of your Digimon digivolves, by returning this
// card to the bottom of your deck, gain 1 memory." (BT12-110 shape, minus the named-target gate.)
static N3_REACTOR: CardDef = CardDef {
    number: "T-N3RX",
    name: "Clustermon",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Trash,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // [Your Turn].
                if ctx.game.turn() != ctx.controller {
                    return Ok(crate::OutcomeData::Nothing);
                }
                // "one of YOUR Digimon digivolves" — the digivolving instance is controller-owned.
                let crate::LiveEvent::Digivolved { ref iid, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let owned = ctx.game.battle(ctx.controller).any(|i| i.iid() == *iid);
                if !owned {
                    return Ok(crate::OutcomeData::Nothing);
                }
                // Confirm THIS copy is still in the controller's trash (Q2246 — it acts from the trash).
                let Some(idx) = ctx
                    .game
                    .trash(ctx.controller)
                    .iter()
                    .position(|c| c == "T-N3RX")
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // Cost: return this trash card to the bottom of the deck; benefit: gain 1 memory.
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                        order: PlacementOrder::Choose,
                        selections: vec![(ctx.controller, vec![idx])],
                        bottom: true,
                    }),
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A Lv.3 → Lv.4 digivolve pair to drive a `Digivolved` event.
static N3_LV3: CardDef = CardDef {
    number: "T-N3L3",
    name: "Threemon",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static N3_LV4: CardDef = CardDef {
    number: "T-N3L4",
    name: "Fourmon",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};

#[test]
fn n3_trash_reactor_fires_on_board_event_and_returns_self() {
    let reg = Registry::new(vec![&N3_REACTOR, &N3_LV3, &N3_LV4]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, &["T-N3L3"]));
    g.players[0].hand = vec!["T-N3L4".into()];
    g.players[0].deck = vec!["T-N3L3".into(); 3]; // §8-1-3 digivolve draw source
    g.players[0].trash = vec!["T-N3RX".into()]; // the [Trash] reactor sits in the trash
    let mut e = Engine::new(g, &reg);
    // Digivolve T-N3L3 → T-N3L4 (cost 0) — fires the `WhenYouDigivolve` broadcast.
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    // The trash reactor fired: it returned itself to the deck bottom and gained 1 memory.
    assert!(
        !c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"T-N3RX".to_string()),
        "the [Trash] reactor returned itself out of the trash"
    );
    assert_eq!(
        c.players[0].deck.first().map(|card| card.as_str()),
        Some("T-N3RX"),
        "returned to the BOTTOM of the deck (index 0)"
    );
}

#[test]
fn n3_trash_reactor_silent_on_opponent_turn() {
    // A trash reactor gated `[Your Turn]` must NOT fire when the OPPONENT digivolves.
    let reg = Registry::new(vec![&N3_REACTOR, &N3_LV3, &N3_LV4]);
    let mut g = main_game();
    g.turn = 1; // player 1's turn
    g.players[1].battle.push(on_field(1, &["T-N3L3"]));
    g.players[1].hand = vec!["T-N3L4".into()];
    g.players[1].deck = vec!["T-N3L3".into(); 3];
    g.players[0].trash = vec!["T-N3RX".into()]; // player 0's [Trash] reactor — it's NOT their turn
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 1,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"T-N3RX".to_string()),
        "[Your Turn]-gated trash reactor stays put on the opponent's turn"
    );
}

// ════════════════════════════════════ N4 ════════════════════════════════════
// `BuffKind::TreatTamerAsDigimon` — a Tamer becomes an attackable/attacking/§17-deletable Digimon.

// A Tamer (no printed DP) — the N4 subject.
static N4_TAMER: CardDef = CardDef {
    number: "T-N4TAM",
    name: "Marcus",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

// A plain opponent Digimon (the attacker / the buffed Tamer's battle partner).
static N4_DGM: CardDef = CardDef {
    number: "T-N4DGM",
    name: "Bigdgm",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    ..CardDef::EMPTY
};

// Applies `TreatTamerAsDigimon { dp: 3000 }` to the controller's Tamer for the turn (the Marcus op).
fn treat_tamer(ctx: &Ctx) -> RunResult {
    let Some(t) = {
        ctx.game.battle(ctx.controller).find(|i| {
            ctx.game
                .live_top(ctx.registry.raw(), &i.iid())
                .is_some_and(|d| d.is_tamer())
        })
    }
    .map(|i| i.iid()) else {
        return Ok(crate::OutcomeData::Nothing);
    };
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::TreatTamerAsDigimon {
            iid: t,
            dp: 3000,
            duration: crate::DurationData::ThisTurn,
        },
    ]))
}

static N4_MARCUS: CardDef = CardDef {
    number: "T-N4SRC",
    name: "MarcusSrc",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| treat_tamer(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn n4_treated_tamer_is_field_digimon_with_dp_and_can_be_attacked() {
    let reg = Registry::new(vec![&N4_TAMER, &N4_DGM, &N4_MARCUS]);
    let mut g = main_game();
    // Player 0: the Tamer + the Marcus Option source. Player 1: an opponent Digimon to attack with.
    g.players[0].battle.push(on_field(1, &["T-N4TAM"]));
    g.players[0].battle.push(on_field(2, &["T-N4SRC"]));
    let mut e = Engine::new(g, &reg);
    // Run the source → the Tamer becomes a 3000-DP Digimon for the turn.
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    // The Tamer now reads as a field Digimon with 3000 effective DP.
    assert_eq!(
        crate::effective_dp(c, &reg, 1),
        3000,
        "treated Tamer has the granted DP"
    );
    // It is targetable as "an opponent's Digimon" from player 1's perspective.
    let targets = crate::FilterData::opponent_digimon().legal(c, &reg, 1);
    assert!(
        targets.contains(&1),
        "the treated Tamer is an attackable Digimon target"
    );
    // It can't digivolve (the Restriction::Digivolve rider).
    let mods = crate::collect_modifiers(c, &reg, 1);
    assert!(
        mods.contains(&Modifier::Restrict(Restriction::Digivolve)),
        "treated Tamer can't digivolve"
    );
}

#[test]
fn n4_treated_tamer_deleted_when_dp_drops_to_zero() {
    // Q2230: a treated Tamer whose DP is reduced to 0 is deleted at the §17-1-3-1 rule check.
    let reg = Registry::new(vec![&N4_TAMER, &N4_DGM, &N4_MARCUS]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-N4TAM"]));
    g.players[0].battle.push(on_field(2, &["T-N4SRC"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    // Now apply a -3000 DP to the Tamer (an effect reduction) → effective DP 0 → §17 deletion.
    let mut g2 = e.committed().clone();
    g2.players[0].battle[0].buffs.push(Buff::rule(
        BuffKind::Dp(-3000),
        crate::DurationData::ThisTurn,
    ));
    let mut e2 = Engine::new(g2, &reg);
    // Drive a rule check via a no-op main activation on the source (settle runs §17).
    e2.act(Action::ActivateMain { iid: 2 });
    let c = e2.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "the treated Tamer at 0 DP was deleted by the §17-1-3-1 rule check"
    );
}

// An op-driven source that applies `Op::TreatTamerAsDigimon { iid: 1, .. }` to a FIXED iid (driven
// directly here, so the op handler's `is_tamer` gate is exercised whether iid 1 is a Tamer or not).
fn treat_iid_1(_ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::TreatTamerAsDigimon {
            iid: _ctx.game.test_reference(1),
            dp: 4000,
            duration: crate::DurationData::ThisTurn,
        },
    ]))
}
static N4_OP_SRC: CardDef = CardDef {
    number: "T-N4OP",
    name: "OpSrc",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| treat_iid_1(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn n4_op_treats_tamer_through_engine_and_gates_non_tamer() {
    // Drive `Op::TreatTamerAsDigimon` through the engine (not a synthetic buff push). A Tamer target
    // gains the marker (field Digimon with the dp + Restriction::Digivolve); a NON-Tamer target is a
    // no-op (the op handler's `is_tamer` gate).
    let reg = Registry::new(vec![&N4_TAMER, &N4_DGM, &N4_OP_SRC]);

    // (a) iid 1 is a TAMER → the op grants the marker.
    {
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-N4TAM"])); // the Tamer target
        g.players[0].battle.push(on_field(2, &["T-N4OP"])); // the op source
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        // Reads as a field Digimon with the granted base DP.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000,
            "op granted the treated-Tamer base DP"
        );
        assert!(
            crate::FilterData::opponent_digimon()
                .legal(c, &reg, 1)
                .contains(&1),
            "the treated Tamer reads as a field Digimon target"
        );
        // The Restriction::Digivolve rider was applied alongside.
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Digivolve)),
            "op applied the can't-digivolve rider"
        );
    }

    // (b) iid 1 is a DIGIMON (not a Tamer) → the op is a no-op (the `is_tamer` gate).
    {
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-N4DGM"])); // a real Digimon, NOT a Tamer
        g.players[0].battle.push(on_field(2, &["T-N4OP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            !mods
                .iter()
                .any(|m| matches!(m, Modifier::TreatedAsDigimon(_))),
            "applying TreatTamerAsDigimon to a non-Tamer is a no-op (no marker)"
        );
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Digivolve)),
            "no can't-digivolve rider on a non-Tamer no-op"
        );
        // The printed DP is untouched (no spurious base-DP override leaked).
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "the Digimon's printed DP is unchanged by the no-op op"
        );
    }
}

// ════════════════════════════════════ N5 ════════════════════════════════════
// `Op::PlaceUnderAsDigivolution` places an OPPONENT Digimon under an OPPONENT Tamer (at the bottom).

// The placing controller's source: a [Main] that places opponent Digimon iid 10 under opponent
// Tamer iid 11 (BT12-083 shape, minus the dynamic max-level / pick — driven directly here).
fn place_opp_under_opp_tamer(_ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::PlaceUnderAsDigivolution {
            source: _ctx.game.test_reference(10),
            host: _ctx.game.test_reference(11),
        },
    ]))
}

static N5_SRC: CardDef = CardDef {
    number: "T-N5SRC",
    name: "Arrestersrc",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| place_opp_under_opp_tamer(ctx),
        },
    )],
    ..CardDef::EMPTY
};

static N5_OPP_DGM: CardDef = CardDef {
    number: "T-N5DGM",
    name: "Lowdgm",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static N5_OPP_UNDER: CardDef = CardDef {
    number: "T-N5UND",
    name: "Underdgm",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    dp: CardNumber::new(2000),
    ..CardDef::EMPTY
};
static N5_OPP_TAMER: CardDef = CardDef {
    number: "T-N5TAM",
    name: "Opptamer",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

#[test]
fn n5_places_opponent_digimon_under_opponent_tamer_at_bottom() {
    let reg = Registry::new(vec![&N5_SRC, &N5_OPP_DGM, &N5_OPP_UNDER, &N5_OPP_TAMER]);
    let mut g = main_game();
    // Player 0 (the controller) has the placing source.
    g.players[0].battle.push(on_field(1, &["T-N5SRC"]));
    // Player 1 (the opponent) has BOTH the source Digimon (with an under-card) AND the host Tamer.
    g.players[1]
        .battle
        .push(on_field(10, &["T-N5UND", "T-N5DGM"])); // top = T-N5DGM, under = T-N5UND
    g.players[1].battle.push(on_field(11, &["T-N5TAM"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // The placed Digimon (iid 10) LEFT the battle area (Q4995).
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the placed opponent Digimon left the battle area"
    );
    // Its own under-card was trashed (Q4995).
    assert!(
        c.players[1]
            .trash
            .iter()
            .any(|card| card.number() == &"T-N5UND".to_string()),
        "the placed Digimon's under-cards were trashed"
    );
    // The opponent Tamer (iid 11) now has the placed Digimon's TOP at the bottom of its under stack.
    let tamer = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
    assert_eq!(
        tamer.stack_bottom().map(String::as_str),
        Some("T-N5DGM"),
        "placed at the BOTTOM (index 0) of the under-Tamer stack"
    );
    assert_eq!(
        tamer.stack_top().map(String::as_str),
        Some("T-N5TAM"),
        "the Tamer top is unchanged"
    );
}

// ════════════════════════════════════ E1 ════════════════════════════════════
// `tamer_digivolve_discount_place_under` — suspend + place-under-card two-cost ＜Save＞ reducer.

static E1_GATE: PromptRef = PromptRef::new("gate", "gate", "gate", "gate");
static E1_PICK: PromptRef = PromptRef::new("pick", "pick", "pick", "pick");

// A Tamer that reduces digivolving into a ＜Save＞-text card by 1 via the two-cost helper.
static E1_TAMER: CardDef = CardDef {
    number: "T-E1TAM",
    name: "Taiki",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effects: &[Effect::staged(
        When::WouldDigivolve,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::If {
                condition: |ctx, _| {
                    crate::cards::common::tamer_digivolve_placement_available(ctx, |card| {
                        crate::cards::common::save_digimon(
                            &card,
                            &TextRef::test_family(TextFamily::Save),
                        )
                    })
                },
                then: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(&E1_GATE),
                    payment: CostPlan::InOrder(IndependentCosts::new(
                        CostStep::suspend_self(),
                        CostStep::material(
                            crate::cards::common::tamer_digivolve_placement_payment(&E1_PICK),
                        ),
                    )),
                    benefit: &EffectStage::Replace(|_, _| {
                        crate::ReplaceData::ReduceDigivolveCost(1)
                    }),
                }),
            },
        },
    )],
    ..CardDef::EMPTY
};

// A Lv.3 source and a Lv.4 ＜Save＞-printing hand target (cost 3 → reduced to 2).
static E1_SRC: CardDef = CardDef {
    number: "T-E1SRC",
    name: "Srcmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static E1_SAVE_TGT: CardDef = CardDef {
    number: "T-E1TGT",
    name: "Savetgt",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    prints_save: true,
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};
// A filler card to sit under the Tamer (the place-under cost source).
static E1_UNDER: CardDef = CardDef {
    number: "T-E1UND",
    name: "Underfill",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    dp: CardNumber::new(2000),
    ..CardDef::EMPTY
};

#[test]
fn e1_save_reducer_suspends_tamer_and_places_under_card() {
    let reg = Registry::new(vec![&E1_TAMER, &E1_SRC, &E1_SAVE_TGT, &E1_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-E1SRC"])); // the digivolving source
    g.players[0]
        .battle
        .push(on_field(5, &["T-E1UND", "T-E1TAM"])); // Tamer with 1 under-card
    g.players[0].hand = vec!["T-E1TGT".into()];
    g.players[0].deck = vec!["T-E1SRC".into(); 3]; // §8-1-3 draw source
    let mut e = Engine::new(g, &reg);
    // Digivolve T-E1SRC → T-E1TGT (printed cost 3). The reducer offers the two-cost discount.
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }),
        StepResult::AwaitDecision
    );
    let mut step = StepResult::AwaitDecision;
    for _ in 0..8 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let answer =
            crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind);
        step = e.answer_choice(answer);
    }
    assert_eq!(step, StepResult::Idle);
    let c = e.committed();
    // Cost 3 − 1 = 2 paid.
    assert_eq!(c.memory, 10 - 2, "the ＜Save＞ discount cut 3 − 1 = 2");
    // The Tamer was suspended (cost-op 1).
    assert!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .is_some_and(|i| i.suspended),
        "the Tamer was suspended"
    );
    // The under-Tamer card moved to the digivolving Digimon's bottom (cost-op 2).
    let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        host.stack_bottom().map(String::as_str),
        Some("T-E1UND"),
        "the under-Tamer card became the bottom digivolution card of the digivolved Digimon"
    );
    // The Tamer no longer has the under-card.
    let tamer = c.players[0].battle.iter().find(|i| i.iid == 5).unwrap();
    assert_eq!(tamer.stack().as_slice(), &["T-E1TAM".to_string()]);
}

#[test]
fn e1_save_reducer_fail_closed_without_under_tamer_card() {
    // §15-7-2: no placeable under-Tamer card ⇒ the whole discount is NOT offered (no gate).
    let reg = Registry::new(vec![&E1_TAMER, &E1_SRC, &E1_SAVE_TGT, &E1_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-E1SRC"]));
    g.players[0].battle.push(on_field(5, &["T-E1TAM"])); // Tamer with NO under-card
    g.players[0].hand = vec!["T-E1TGT".into()];
    g.players[0].deck = vec!["T-E1SRC".into(); 3];
    let mut e = Engine::new(g, &reg);
    // The digivolve resolves with NO discount decision (full cost 3 paid).
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(c.memory, 10 - 3, "no discount: full cost 3 paid");
}

// ════════════════════════════════════ E2 ════════════════════════════════════
// `SpiritEvolution::name` — a NAME-keyed spirit-evolution onto a specifically-named Tamer.

// A Hybrid that spirit-evolves ONLY onto a Tamer named [Takuya Kanbara] (not any red Tamer).
static E2_HYBRID: CardDef = CardDef {
    number: "T-E2HYB",
    name: "アグニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        names: &["神原拓也"],
        ..SpiritEvolution::EMPTY
    }],
    ..CardDef::EMPTY
};
static E2_TAKUYA: CardDef = CardDef {
    number: "T-E2TAK",
    name: "神原拓也",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
// A DIFFERENT red Tamer — the name gate must EXCLUDE it (the colour form would wrongly accept it).
static E2_OTHER_RED: CardDef = CardDef {
    number: "T-E2OTH",
    name: "大門大",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

#[test]
fn e2_name_keyed_spirit_evolves_only_onto_named_tamer() {
    let reg = Registry::new(vec![&E2_HYBRID, &E2_TAKUYA, &E2_OTHER_RED]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, &["T-E2TAK"])); // the named Tamer (legal target)
    g.players[0].hand = vec!["T-E2HYB".into()];
    g.players[0].deck = vec!["T-E2TAK".into(); 2];
    let r = Reader::new(&g, &reg);
    assert!(
        r.can_digivolve(0, 0, 1),
        "spirit-evolves onto the named [Takuya Kanbara] Tamer"
    );
}

#[test]
fn e2_name_keyed_spirit_rejects_other_same_color_tamer() {
    let reg = Registry::new(vec![&E2_HYBRID, &E2_TAKUYA, &E2_OTHER_RED]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, &["T-E2OTH"])); // a DIFFERENT red Tamer
    g.players[0].hand = vec!["T-E2HYB".into()];
    let r = Reader::new(&g, &reg);
    assert!(
        !r.can_digivolve(0, 0, 1),
        "the name gate excludes a different red Tamer (the colour form would wrongly accept it)"
    );
}

// ════════════════════════════════════ E3 ════════════════════════════════════
// `RuleLock::OpponentOptionSecurity` — suppress the opponent's Option [Security] effects.

// The aura carrier (BT12-112 shape): "[Your Turn] all of your opponent's Option [Security] effects
// don't activate."
static E3_AURA: CardDef = CardDef {
    number: "T-E3AURA",
    name: "シャウトモンX7",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        lock: RuleLock::OpponentOptionSecurity,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};

// An Option security card whose [Security] effect would gain the DEFENDER 3 memory — the canary.
static E3_SEC_OPT: CardDef = CardDef {
    number: "T-E3SEC",
    name: "Secguard",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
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

#[test]
fn e3_aura_suppresses_opponent_option_security() {
    let reg = Registry::new(vec![&E3_AURA, &E3_SEC_OPT]);
    let mut g = main_game();
    g.memory = 0;
    // Player 0 (the aura holder, on its turn) attacks player 1, checking player 1's Option security.
    g.players[0].battle.push(on_field(1, &["T-E3AURA"]));
    g.players[1].security = vec![sec("T-E3SEC")];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    // The opponent's Option [Security] (gain 3 memory) was SUPPRESSED — memory unchanged by it; the
    // Option was still trashed.
    assert_eq!(
        c.memory, 0,
        "the opponent's Option [Security] effect did not activate"
    );
    assert!(
        c.players[1]
            .trash
            .iter()
            .any(|card| card.number() == &"T-E3SEC".to_string()),
        "the checked Option is still trashed normally (§13-1-8-4)"
    );
}

#[test]
fn e3_no_aura_lets_option_security_fire() {
    // Without the aura, the same Option [Security] fires (the canary proves the aura is load-bearing).
    let reg = Registry::new(vec![&E3_SEC_OPT, &N4_DGM]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0].battle.push(on_field(1, &["T-N4DGM"])); // a vanilla attacker — no aura
    g.players[1].security = vec![sec("T-E3SEC")];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    // The Option [Security] fired: the DEFENDER (player 1) gained 3 → memory swings to player 1's side.
    assert_eq!(
        c.memory, -3,
        "without the aura the opponent's Option [Security] activates"
    );
}
