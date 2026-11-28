//! (BT10 "Xros Encounter") — Batch C engine-mechanism tests: M8 / M10 / M12 / M13. Each
//! builds throwaway `CardDef` statics and drives them through the public `Engine` surface (or the
//! shared `Sim` helpers / pure board reads). Mirrors `material_save_and_redirection_tests.rs`.
//!
//! M8  `When::OpponentCardAddedToHand` + `Event::CardAddedToHand.count` — an effect that grows the
//!     OPPONENT's hand fires the controller's opponent-side reactor, which reads the batch `count`.
//! M10 `When::PlacedUnderTamer` + `Event::PlacedUnderTamer` — a card placed under a Tamer fires the
//!     Tamer's own self-trigger; a colour filter in the `run` distinguishes purple vs non-purple.
//! M12 `TimedAura.attack_unsuspended_scope` — a sourceless aura grants +DP AND the attack-unsuspended
//!     permission to all controller Digimon, INCLUDING a later-entering one.
//! DP immunity restores effective DP while retaining the reduction until its expiration.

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

const fn tamer(number: &'static str, colors: &'static [Color]) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Tamer,
        colors,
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
    g.memory = 5;
    g.next_iid = 100;
    g
}

// ═══════════════════════════ M12: TimedAura attack-unsuspended payload ═══════════════════════════

// A `[Main]` that pushes a sourceless aura: +2000 DP AND the ＜attack unsuspended＞ permission to all
// of the controller's Digimon until end of opponent's next turn (BT10-016 Jesmon (X Antibody) shape).
static M12_GRANTER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::AddTimedAura {
                        suspended: None,
                        recipient: None,
                        controller: ctx.controller,
                        dp: 2000,
                        keyword: None,
                        requires_keyword: None,
                        attack_unsuspended_scope: Some(AttackUnsuspendedScope::Any),
                        restriction: None,
                        max_digivolution_cards: None,
                        min_level: None,
                        max_level: None,
                        required_trait: None,
                        effect: None,
                        side: AuraSide::Own,
                        duration: crate::DurationData::UntilEndOfOpponentsNextTurn,
                        immunity: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("M12G", &[Color::Red], 6, 11000)
};

static M12_TARGET: CardDef = dgm("M12T", &[Color::Red], 4, 4000);

#[test]
fn m12_aura_grants_dp_and_attack_unsuspended_to_later_entering() {
    let reg = Registry::new(vec![&M12_GRANTER, &M12_TARGET]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M12G"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    // Inject a later-entering Digimon and re-read (auras read the live board, Q1255).
    let mut g2 = e.committed().clone();
    g2.players[0].battle.push(on_field(9, "M12T"));
    // +2000 DP from the aura.
    assert_eq!(
        crate::effective_dp(&g2, &reg, 9),
        6000,
        "later-entering Digimon gets the aura's +2000 DP"
    );
    // AND the attack-unsuspended permission, surfaced as the same Modifier the per-instance buff is.
    assert!(
        crate::collect_modifiers(&g2, &reg, 9)
            .contains(&Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)),
        "later-entering Digimon gets the aura's attack-unsuspended permission"
    );
}

#[test]
fn m12_no_scope_grants_no_attack_unsuspended() {
    // A DP-only aura (scope None) must NOT surface the attack-unsuspended permission — the M13/M8
    // pre-existing auras (scope None) keep behaving exactly as before.
    static M12_DP_ONLY: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::AddTimedAura {
                            suspended: None,
                            recipient: None,
                            controller: ctx.controller,
                            dp: 1000,
                            keyword: None,
                            requires_keyword: None,
                            attack_unsuspended_scope: None,
                            restriction: None,
                            max_digivolution_cards: None,
                            min_level: None,
                            max_level: None,
                            required_trait: None,
                            effect: None,
                            side: AuraSide::Own,
                            duration: crate::DurationData::UntilEndOfYourNextTurn,
                            immunity: None,
                        },
                    ]))
                },
            },
        )],
        ..dgm("M12DO", &[Color::Red], 4, 4000)
    };
    let reg = Registry::new(vec![&M12_DP_ONLY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M12DO"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        crate::effective_dp(c, &reg, 1),
        5000,
        "DP-only aura still adds DP"
    );
    assert!(
        !crate::collect_modifiers(c, &reg, 1)
            .iter()
            .any(|m| matches!(m, Modifier::AttackUnsuspended(_))),
        "a scope-None aura grants no attack-unsuspended permission"
    );
}

// ═══════════════════════════ M13: DpReduction immunity RESTORE ═══════════════════════════

static M13_TARGET: CardDef = dgm("M13T", &[Color::Red], 4, 5000);

#[test]
fn m13_granting_dp_reduction_immunity_suppresses_existing_negative_buff() {
    let reg = Registry::new(vec![&M13_TARGET]);
    let mut g = main_game();
    let mut inst = on_field(1, "M13T");
    // An already-applied -3000 reduction (a one-shot value buff).
    inst.buffs.push(Buff::rule(
        BuffKind::Dp(-3000),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(inst);
    // Sanity: the reduction is live.
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        2000,
        "the -3000 buff is applied"
    );
    // Q1990: immunity restores effective DP without erasing the timed reduction.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::GrantImmunity {
            targets: vec![1],
            immunity: Immunity::DpReduction,
            duration: crate::DurationData::UntilNextTurn,
        },
        Some(crate::sim::EffectSource::effect(
            "M13T",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("grant immunity");
    drop(sim);
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        5000,
        "granting DpReduction immunity restored the reduced DP"
    );
    // The reduction remains available if immunity ends first.
    let inst = g.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert!(
        inst.buffs
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(d) if d < 0)),
        "the existing reduction keeps its duration"
    );
    assert!(
        inst.buffs
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::DpReduction))),
        "the DpReduction immunity buff is present"
    );
}

#[test]
fn m13_dp_reduction_immunity_keeps_positive_buffs() {
    // The RESTORE drops only NEGATIVE Dp buffs — a positive +2000 (BT10-068 grants both) survives.
    let reg = Registry::new(vec![&M13_TARGET]);
    let mut g = main_game();
    let mut inst = on_field(1, "M13T");
    inst.buffs.push(Buff::rule(
        BuffKind::Dp(2000),
        crate::DurationData::ThisTurn,
    ));
    inst.buffs.push(Buff::rule(
        BuffKind::Dp(-1000),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(inst);
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::GrantImmunity {
            targets: vec![1],
            immunity: Immunity::DpReduction,
            duration: crate::DurationData::UntilNextTurn,
        },
        Some(crate::sim::EffectSource::effect(
            "M13T",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("grant immunity");
    drop(sim);
    // 5000 base + 2000 positive (the -1000 is suppressed).
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        7000,
        "the positive buff survives; only the negative is suppressed"
    );
}

// ═══════════════════════════ M10: placed-under-a-Tamer self trigger ═══════════════════════════

static M10_DRAW_PROMPT: PromptRef = PromptRef::new("d", "d", "d", "d");

// A Tamer whose own reactor draws 1 when a PURPLE card is placed under it (BT10-093 Yuu Amano shape).
static M10_TAMER: CardDef = CardDef {
    effects: &[Effect::new(
        When::PlacedUnderTamer,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = &M10_DRAW_PROMPT;
                let crate::LiveEvent::PlacedUnderTamer { cards, .. } = &ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // Colour filter: only a PURPLE placed card opens the draw. §4-7-9/10: a face-down
                // placement carries no id, so there is no colour to read and the box stays silent.
                let is_purple = cards.iter().any(|c| {
                    ctx.registry
                        .raw()
                        .get(c)
                        .is_some_and(|d| d.colors.contains(&Color::Purple))
                });
                if !is_purple {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..tamer("M10TAM", &[Color::Purple])
};

static M10_PURPLE: CardDef = dgm("M10PUR", &[Color::Purple], 3, 3000);
static M10_RED: CardDef = dgm("M10RED", &[Color::Red], 3, 3000);

// A `[Main]` that places its chosen-shape card under the Tamer at iid 1 — for the test it places a
// FIXED card id under the Tamer (no pick) to keep the harness simple.
fn m10_drive_place(card_under: &'static CardDef) -> Game {
    let reg = Registry::new(vec![&M10_TAMER, &M10_PURPLE, &M10_RED]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M10TAM"));
    g.players[0].trash = vec![card_under.number.into()];
    g.players[0].deck = vec!["M10PUR".into(); 3]; // draw source
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::PlaceTrashCardUnderTamer {
            player: 0,
            trash_index: 0,
            tamer: 1,
        },
        Some(crate::sim::EffectSource::effect(
            "placer",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("place under tamer");
    sim.settle().expect("settle pending reactors");
    drop(sim);
    g
}

#[test]
fn m10_purple_card_placed_under_tamer_fires_reactor() {
    let g = m10_drive_place(&M10_PURPLE);
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "a PURPLE card placed under the Tamer fired the draw-1 reactor"
    );
}

#[test]
fn m10_non_purple_card_does_not_fire_reactor() {
    let g = m10_drive_place(&M10_RED);
    assert_eq!(
        g.players[0].hand.len(),
        0,
        "a non-purple card placed under the Tamer did NOT fire the reactor"
    );
}

/// Round 3 / §4-7-9/10: "a face-down card under another is treated as having no card
/// information (can't be referenced), but the owner may view it." So a FACE-DOWN placement fires
/// the M10 trigger (the placement itself is public, §4-4-2) but carries no id — a reactor asking
/// "was a PURPLE card placed" has nothing to reference and does not fire, even for the Tamer's own
/// controller. Viewing is not referencing.
///
/// This is the one behaviour round 3 changed rather than merely sealed: the event used to
/// hand the stored card's printed id to the reactor, so a face-down purple card drew a card.
///
#[test]
fn m10_facedown_placement_has_no_card_information_to_filter_on() {
    let reg = Registry::new(vec![&M10_TAMER, &M10_PURPLE, &M10_RED]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M10TAM"));
    // The deck top is the PURPLE card: face up it would fire the reactor, face down it cannot be
    // referenced. Two more behind it so the reactor's draw would have a source if it did fire.
    g.players[0].deck = vec!["M10PUR".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::PlaceUnderTamerFacedownFromDeckTop { tamer: 1 },
        Some(crate::sim::EffectSource::effect(
            "placer",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("place face down under tamer");
    sim.settle().expect("settle pending reactors");
    drop(sim);
    assert_eq!(
        g.players[0].battle[0].stored_facedown(),
        vec!["M10PUR".to_string()],
        "the purple card really is the one stored face down"
    );
    assert_eq!(
        g.players[0].hand.len(),
        0,
        "§4-7-9/10: the stored card has no card information, so \"a purple card was placed\" \
         cannot be answered and the reactor stays silent"
    );
}

// ═══════════════════════════ M8: opponent-scoped, count-carrying CardAddedToHand ═══════════════════════════

// A p0 Digimon whose reactor reads the opponent-hand-add COUNT and stores it via a draw of that many
// (so the test can read the count back off the hand size).
static M8_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::OpponentCardAddedToHand,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::CardAddedToHand { count, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // Mirror BT10-077: act "that many" times — here, draw `count` to surface it.
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: count as u8,
                }]))
            },
        },
    )],
    ..dgm("M8RC", &[Color::Red], 4, 4000)
};

#[test]
fn m8_opponent_hand_add_fires_controller_reactor_with_count() {
    // Drive through `Sim` directly (no turn-handover machinery): an EFFECT grows p1's hand by 2
    // (`source.is_some()`), which must fire p0's opponent-side reactor with count 2.
    let reg = Registry::new(vec![&M8_REACTOR]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M8RC")); // the reactor sits on p0's field
    g.players[0].deck = vec!["M8RC".into(); 5]; // p0's draw source (the reactor draws `count`)
    g.players[1].deck = vec!["X".into(); 5]; // p1's draw source (the effect draws 2)
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // An effect adds 2 cards to p1's hand → fires `CardAddedToHand{player:1, count:2}`.
    sim.apply_op(
        crate::OpData::Draw { player: 1, n: 2 },
        Some(crate::sim::EffectSource::effect(
            "effect",
            crate::sim::BoxIdx::Effect(0),
        )),
        1,
        0,
    )
    .expect("effect draw for p1");
    sim.settle().expect("settle pending reactors");
    drop(sim);
    assert_eq!(
        g.players[1].hand.len(),
        2,
        "the effect drew 2 into p1's hand"
    );
    assert_eq!(
        g.players[0].hand.len(),
        2,
        "p0's opponent-side reactor read count 2 and drew 2"
    );
}

#[test]
fn m8_own_hand_add_does_not_fire_opponent_reactor() {
    // A reactor on the SAME side as the hand-add must NOT fire (it declares OpponentCardAddedToHand).
    let reg = Registry::new(vec![&M8_REACTOR]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M8RC")); // reactor on p0
    g.players[0].deck = vec!["X".into(); 5];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // An effect grows p0's OWN hand by 2 → fires `CardAddedToHand{player:0}`; the reactor declares
    // `OpponentCardAddedToHand`, so it must NOT fire (only the original 2 cards land).
    sim.apply_op(
        crate::OpData::Draw { player: 0, n: 2 },
        Some(crate::sim::EffectSource::effect(
            "effect",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("effect draw for p0");
    sim.settle().expect("settle pending reactors");
    drop(sim);
    assert_eq!(
        g.players[0].hand.len(),
        2,
        "only the effect's own draw of 2; the opponent-side reactor did not fire on an own-hand add"
    );
}
