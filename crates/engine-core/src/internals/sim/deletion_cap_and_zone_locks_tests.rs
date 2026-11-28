//! (BT9 "X Record") — engine-level mechanism tests for M1–M6 + M-PARTIAL. Each builds
//! throwaway `CardDef` statics with the new declarative fields / ops and drives them through the
//! public `Engine` surface (or the shared `Sim` / helpers directly where it tests a pure board
//! read). Mirrors `security_add_and_card_movement_tests.rs`.
//!
//! M1        `Modifier::DpDeletionCapBonus` provider + `common::dp_deletion_cap_bonus` helper.
//! M2        `Event::UnderPlaced` emitted from the trash/hand place-under ops.
//! M3        `RuleLock::NoEffectDigimonPlays` continuous both-players play-by-effect lock.
//! M4        `Game::no_effect_security_adds_for` + `Op::SetOpponentCantAddSecurityByEffect`.
//! M5        `Op::PlaceTopOfThisOnSecurityFacedown` (de-form to security, survive) prevent cost.
//! M6        `Op::ReturnDigivolutionCardsToDeckBottom` (multi under-card → deck bottom) + memory.
//! M7        `Action::ActivateHandMain` + `can_activate_hand_main` (a Digimon's `[Hand][Main]`).
//! M8        `Event::Digivolved.from_trash` + `digivolve_from_trash`'s `When::WouldDigivolve` poll.
//! M9        `Op::PlaceThisOptionUnderDigimon` (used-Option → under host) + `owned reveal routing
//!           { rest_to_trash }`.
//! M-PARTIAL `DigivolveReq.under_name` (source-stack-aware special digivolve line).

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

fn stack(iid: Iid, cards: &[&str], suspended: bool) -> Instance {
    Instance {
        iid,
        stack: cards
            .iter()
            .map(|c| StackCard::up((c.to_string()).into()))
            .collect(),
        links: Vec::new(),
        suspended,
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

// ═══════════════════════════ M1: DP-deletion-cap raise modifier ═══════════════════════════
//
// The provider is an INHERITED (digivolution) card carrying `[Your Turn]` `Persistent →
// Modifier::DpDeletionCapBonus { amount: 1000, scope: DpDeletionCapScope::YourEffects }` (Scope::This) — the real BT9-009/011 shape (a `[Your Turn]`
// inherited that widens the deletion cap of the Digimon it's buried under). A "delete ≤3000 DP"
// effect adds the scoped bonus to 3000, so with one buried provider live the cap is 4000
// (a 4000-DP opponent is in range); with two, 5000. Buried + `[Your Turn]` proves both the inherited
// (`ActiveAt::Inherited`) source path and the `TurnScope::YourTurn` gating (no widen on the
// opponent's turn). A "≤ this Digimon's own DP" effect must NOT widen (Q1800) — it reads live
// effective DP, never the bonus.

// The provider: an INHERITED card whose `[Your Turn]` persistent grants +1000 to its host's deletion
// cap (Scope::This → lands on the host instance it is buried under).
static M1_PROVIDER: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::DpDeletionCapBonus {
                amount: 1000,
                scope: DpDeletionCapScope::YourEffects,
            }]
        }),
    }],
    ..dgm("M1PROV", &[Color::Red], 3, 3000)
};

// A plain Lv.4 host the inherited provider rides UNDER (so the provider is a digivolution card, not a
// top card) — its own top carries no cap bonus, only the buried provider does.
static M1_HOST: CardDef = dgm("M1HOST", &[Color::Red], 4, 4000);

static M1_DELETE_PROMPT: PromptRef = PromptRef::new("d", "d", "d", "d");

// A `[Main]` that deletes 1 opponent Digimon with DP ≤ (3000 + cap bonus).
static M1_NUMERIC_DELETE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let cap = CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus());
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::opponent_digimon().max_dp(cap),
                        false,
                        &M1_DELETE_PROMPT,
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
    ..dgm("M1NUM", &[Color::Red], 4, 4000)
};

// A `[Main]` that deletes 1 opponent Digimon with DP ≤ THIS Digimon's effective DP (BT9-016 shape) —
// must NOT add the cap bonus (Q1800).
static M1_OWN_DP_DELETE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let me = ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0));
                let own_dp = ctx.dp(&me);
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::opponent_digimon().max_dp(own_dp),
                        false,
                        &M1_DELETE_PROMPT,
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
    // 3000-DP self → "≤ own DP" is ≤3000.
    ..dgm("M1OWN", &[Color::Red], 4, 3000)
};

static M1_TARGET_4000: CardDef = dgm("M1T4000", &[Color::Blue], 4, 4000);
static M1_TARGET_5000: CardDef = dgm("M1T5000", &[Color::Blue], 5, 5000);

fn m1_reg() -> Registry {
    Registry::new(vec![
        &M1_PROVIDER,
        &M1_HOST,
        &M1_NUMERIC_DELETE,
        &M1_OWN_DP_DELETE,
        &M1_TARGET_4000,
        &M1_TARGET_5000,
    ])
}

// The provider buried as a digivolution card under a host (so it is an `ActiveAt::Inherited` source).
fn buried_provider(iid: Iid) -> Instance {
    stack(iid, &["M1PROV", "M1HOST"], false)
}

#[test]
fn m1_provider_widens_numeric_delete_cap() {
    // With the BURIED [Your Turn] inherited provider live on p0's turn, "delete ≤3000" becomes
    // "delete ≤4000" → the 4000-DP opponent is hit (proves the inherited+TurnScope path).
    let reg = m1_reg();
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M1NUM"));
    g.players[0].battle.push(buried_provider(2)); // provider buried under a host, p0's own turn → live
    g.players[1].battle.push(on_field(10, "M1T4000"));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(
                    options.contains(&10),
                    "the 4000 opponent is in range with the provider"
                );
                e.answer_choice(Answer::Iids(vec![10]))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the 4000 opponent was deleted"
    );
}

#[test]
fn m1_buried_provider_gated_by_your_turn() {
    // The buried inherited provider is `[Your Turn]`: the host (iid 2) carries the
    // `DpDeletionCapBonus` modifier on p0's turn (g.turn == 0) but NOT on the opponent's turn
    // (g.turn == 1). A pure board read proves the `ActiveAt::Inherited` + `TurnScope::YourTurn`
    // gating without the `ActivateMain` turn-player confound.
    let reg = m1_reg();
    let mut g = main_game();
    g.players[0].battle.push(buried_provider(2)); // M1PROV buried under M1HOST
    // p0's turn: the [Your Turn] inherited provider contributes the cap bonus to its host.
    g.turn = 0;
    assert!(
        crate::collect_modifiers(&g, &reg, 2).contains(&Modifier::DpDeletionCapBonus {
            amount: 1000,
            scope: DpDeletionCapScope::YourEffects
        }),
        "the buried [Your Turn] inherited provider widens the cap on its controller's turn"
    );
    // Opponent's turn: the [Your Turn] scope is closed, so no cap bonus.
    g.turn = 1;
    assert!(
        !crate::collect_modifiers(&g, &reg, 2).contains(&Modifier::DpDeletionCapBonus {
            amount: 1000,
            scope: DpDeletionCapScope::YourEffects
        }),
        "no cap bonus on the opponent's turn (TurnScope::YourTurn gated)"
    );
}

#[test]
fn m1_without_provider_4000_out_of_range() {
    // No provider → cap stays 3000 → the 4000-DP opponent is NOT a legal target → no-op (no prompt).
    let reg = m1_reg();
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M1NUM"));
    g.players[1].battle.push(on_field(10, "M1T4000"));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(
                    !options.contains(&10),
                    "without the provider the 4000 is out of range"
                );
                e.answer_choice(Answer::Iids(vec![]))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 10),
        "the 4000 opponent survives"
    );
}

#[test]
fn m1_two_providers_stack_to_5000() {
    // Two providers → cap 5000 → a 5000-DP opponent is in range (Q1801 stacking).
    let reg = m1_reg();
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M1NUM"));
    g.players[0].battle.push(buried_provider(2));
    g.players[0].battle.push(buried_provider(3));
    g.players[1].battle.push(on_field(10, "M1T5000"));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(options.contains(&10), "two providers → 5000 cap → in range");
                e.answer_choice(Answer::Iids(vec![10]))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the 5000 opponent was deleted"
    );
}

#[test]
fn m1_own_dp_threshold_not_widened() {
    // Q1800: a "≤ this Digimon's DP" delete (3000-DP self) is NOT widened by the provider — the
    // 4000-DP opponent stays out of range even with the provider live.
    let reg = m1_reg();
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M1OWN")); // 3000-DP self
    g.players[0].battle.push(buried_provider(2)); // provider live, but must not widen this
    g.players[1].battle.push(on_field(10, "M1T4000"));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(
                    !options.contains(&10),
                    "the 4000 opponent is NOT widened into range"
                );
                e.answer_choice(Answer::Iids(vec![]))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 10),
        "the 4000 opponent survives"
    );
}

// ═══════════════════════════ M2: Event::UnderPlaced from trash place ═══════════════════════════
//
// An Alphamon-style host carries a `[Your Turn]` `When::WhenUnderPlaced` observer that DRAWS 1 when
// an effect places a digivolution card under IT (host == self, by == controller). A `[Main]` that
// places a card from the trash under the host (`Op::PlaceTrashCardsUnder`) must fire the observer
// (before the M2 emit it would NOT — the trash/hand placers emitted no `UnderPlaced`).

static M2_HOST: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::UnderPlaced { ref host, by, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // "when an effect places a card under THIS Digimon by YOUR effect".
                if Some(host) == ctx.self_iid.as_ref() && by == ctx.controller {
                    return Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]));
                }
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..dgm("M2HOST", &[Color::Black], 6, 11000)
};

// A `[Main]` (printed on the host's own top) that places trash card 0 under the host (self).
static M2_PLACER: CardDef = CardDef {
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: ctx.controller,
                            host: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        ),
        // also the observer (same card top = the host)
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::UnderPlaced { ref host, by, .. } = ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if Some(host) == ctx.self_iid.as_ref() && by == ctx.controller {
                        return Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]));
                    }
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        ),
    ],
    ..dgm("M2PLACER", &[Color::Black], 6, 11000)
};

static M2_UNDER: CardDef = dgm("M2UNDER", &[Color::Black], 3, 3000);

#[test]
fn m2_trash_place_under_fires_observer() {
    // Placing a card from the trash under the host fires its WhenUnderPlaced observer → draws 1.
    let _ = &M2_HOST; // (kept for documentation; the placer carries the observer here)
    let reg = Registry::new(vec![&M2_PLACER, &M2_UNDER, &M2_HOST]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M2PLACER"));
    g.players[0].trash = vec!["M2UNDER".into()];
    g.players[0].deck = vec!["M2UNDER".into(); 3]; // observer's draw source
    let before_hand = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // The card left the trash (placed under the host) AND the observer drew 1.
    assert!(
        c.players[0].trash.is_empty(),
        "the trash card was placed under the host"
    );
    assert_eq!(
        c.players[0].hand.len(),
        before_hand + 1,
        "the WhenUnderPlaced observer fired and drew 1"
    );
    // The host's stack grew to 2 (top + the placed under-card).
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .map(|i| i.stack().len()),
        Some(2)
    );
}

// ═══════════════════════════ M3: continuous both-players play-by-effect lock ═══════════════════════════
//
// Pillomon declares an `[All Turns]` `RuleEffect → RuleLock::NoEffectDigimonPlays` (the symmetric
// both-players rule lock). While it is an active battle-area TOP card an effect-driven Digimon play is
// blocked for BOTH players; remove it → unblocked. (Reuses the M5-BT8 effect-play choke, now fed by
// the single `rule_lock_active` scan; we test the choke via a `[Main]` that plays a Digimon from the
// trash for free.)

static M3_PILLOMON: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::NoEffectDigimonPlays,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..dgm("M3PILLO", &[Color::Yellow], 3, 3000)
};

static M3_EFFECT_PLAYER: CardDef = CardDef {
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
                        player: ctx.controller,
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
    ..dgm("M3PLAYER", &[Color::Red], 4, 4000)
};

static M3_DGM: CardDef = dgm("M3DGM", &[Color::Red], 3, 3000);

#[test]
fn m3_pillomon_blocks_effect_plays_for_both_players() {
    let reg = Registry::new(vec![&M3_PILLOMON, &M3_EFFECT_PLAYER, &M3_DGM]);
    let mut g = main_game();
    // p0 (turn player) has the effect-player + a trash Digimon; p1 (opponent) carries Pillomon.
    g.players[0].battle.push(on_field(1, "M3PLAYER"));
    g.players[0].trash = vec!["M3DGM".into()];
    g.players[1].battle.push(on_field(20, "M3PILLO")); // lock carried by the OPPONENT
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].trash,
        vec!["M3DGM".to_string()],
        "the effect play is blocked for p0 while ANY Pillomon is in play"
    );
    assert_eq!(c.players[0].battle.len(), 1, "no new Digimon entered");
}

#[test]
fn m3_without_pillomon_effect_play_works() {
    let reg = Registry::new(vec![&M3_PILLOMON, &M3_EFFECT_PLAYER, &M3_DGM]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M3PLAYER"));
    g.players[0].trash = vec!["M3DGM".into()];
    // no Pillomon anywhere.
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].trash.is_empty(), "the Digimon left the trash");
    assert_eq!(c.players[0].battle.len(), 2, "the Digimon entered play");
}

// ═══════════════════════════ M4: cant-add-security-by-effect lock ═══════════════════════════
//
// With `no_effect_security_adds_for = Some(p)`, an EFFECT-driven ＜Recovery＞ (ToSecurityFromDeck)
// run by p is a no-op (the surrounding effect still runs — it also draws), but a §13-driven add
// (source == None) still works, and the locked player's handover clears the flag.

static M4_RECOVERY_AND_DRAW: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // ＜Recovery 1＞ (add to security) THEN draw 1 (the canary the effect ran).
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    },
                    crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("M4REC", &[Color::Yellow], 4, 4000)
};

#[test]
fn m4_effect_security_add_suppressed_but_effect_runs() {
    let reg = Registry::new(vec![&M4_RECOVERY_AND_DRAW, &M3_DGM]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M4REC"));
    g.players[0].deck = vec!["M3DGM".into(); 4];
    g.no_effect_security_adds_for = Some(0); // p0 locked
    let before_sec = g.players[0].security.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        before_sec,
        "the security add was suppressed (Q1908)"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the surrounding effect still ran (drew 1)"
    );
}

#[test]
fn m4_unlocked_effect_security_add_works() {
    let reg = Registry::new(vec![&M4_RECOVERY_AND_DRAW, &M3_DGM]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M4REC"));
    g.players[0].deck = vec!["M3DGM".into(); 4];
    // not locked.
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        1,
        "unlocked → the card entered security"
    );
    assert_eq!(c.players[0].hand.len(), 1, "and the effect drew 1");
}

#[test]
fn m4_section13_add_never_locked() {
    // A rule-driven add (`source == None`, what a §13 ＜Recovery＞-on-check / shuffle reseed uses) is
    // never blocked — apply the op directly with `source = None` while the flag is set.
    let reg = Registry::new(vec![&M3_DGM]);
    let mut g = main_game();
    g.players[0].deck = vec!["M3DGM".into(); 2];
    g.no_effect_security_adds_for = Some(0);
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::ToSecurityFromDeck { player: 0, n: 1 },
            None,
            0,
            0,
        )
        .expect("rule add never pauses");
    }
    assert_eq!(
        g.players[0].security.len(),
        1,
        "a §13 (source==None) add is never locked"
    );
}

#[test]
fn m4_lock_clears_at_locked_players_turn_end() {
    // Lock p0 on p0's own turn; Pass to the genuine handover (t == p0, the locked player) → clears.
    let reg = Registry::new(vec![&M3_DGM]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M3DGM"));
    g.no_effect_security_adds_for = Some(0);
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Pass);
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        r = e.answer_choice(Answer::Iids(vec![]));
    }
    assert_eq!(
        e.committed().no_effect_security_adds_for,
        None,
        "the lock cleared at the locked player's turn handover"
    );
}

// ═══════════════════════════ M5: place top on security face down (prevent deletion) ═══════════════════════════
//
// BT9-044 Magnamon X: `[All Turns] When this would be deleted, you may place the top card of this
// Digimon on top of your security stack face down to prevent that deletion.` Q1840: only payable with
// ≥2 cards in the stack. The Digimon survives as the card beneath; security grows by 1 (face-down).

static M5_PREVENT_GATE: PromptRef = PromptRef::new("g", "g", "g", "g");

static M5_MAGNAMON: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldBeDeleted { ref iid, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if *iid != me {
                    return Ok(crate::OutcomeData::Nothing);
                }
                // Q1840: unpayable with < 2 cards — offer nothing (the deletion proceeds).
                let len = ctx.game.instance(&me).map(|i| i.stack_len()).unwrap_or(0);
                if len < 2 || !ctx.pick_yesno_prompt(&M5_PREVENT_GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::PlaceTopOfThisOnSecurityFacedown {
                        iid: me,
                    }],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..dgm("M5MAG", &[Color::Yellow], 6, 11000)
};

static M5_UNDER: CardDef = dgm("M5UNDER", &[Color::Yellow], 5, 9000);
static M5_BIG: CardDef = dgm("M5BIG", &[Color::Red], 7, 15000);

#[test]
fn m5_prevent_deletion_de_forms_to_security() {
    // p1 attacks p0's Magnamon (2-card stack); the prevent peels the top to security face-down and
    // Magnamon survives as the card beneath.
    let reg = Registry::new(vec![&M5_MAGNAMON, &M5_UNDER, &M5_BIG]);
    let mut g = main_game();
    g.turn = 1; // p1's turn — p1 attacks p0's suspended Magnamon
    g.turn_count = 2;
    g.memory = -3;
    g.next_iid = 50;
    g.players[0]
        .battle
        .push(stack(1, &["M5UNDER", "M5MAG"], true)); // suspended → attackable
    g.players[1].battle.push(on_field(10, "M5BIG")); // 15000 attacker
    let before_sec = g.players[0].security.len();
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 10,
        target: crate::AttackTargetData::Digimon(1),
    });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    let inst = c.players[0].battle.iter().find(|i| i.iid == 1);
    assert!(inst.is_some(), "Magnamon survived the deletion (prevented)");
    assert_eq!(
        inst.map(|i| i.stack_top().map(String::as_str)),
        Some(Some("M5UNDER")),
        "Magnamon de-formed to the card beneath (the top was shed)"
    );
    assert_eq!(
        c.players[0].security.len(),
        before_sec + 1,
        "the shed top card entered security face down (count +1)"
    );
}

#[test]
fn m5_one_card_stack_offers_nothing() {
    // A 1-card Magnamon stack: the prevent is unpayable (Q1840) → no offer → the deletion proceeds.
    let reg = Registry::new(vec![&M5_MAGNAMON, &M5_UNDER, &M5_BIG]);
    let mut g = main_game();
    g.turn = 1;
    g.turn_count = 2;
    g.memory = -3;
    g.next_iid = 50;
    g.players[0].battle.push(stack(1, &["M5MAG"], true)); // 1-card stack
    g.players[1].battle.push(on_field(10, "M5BIG"));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 10,
        target: crate::AttackTargetData::Digimon(1),
    });
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        r = e.answer_choice(Answer::Bool(true)); // even if asked, answer yes — it must not be offered
    }
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "a 1-card Magnamon can't pay the cost → it is deleted (Q1840)"
    );
    assert_eq!(c.players[0].security.len(), 0, "nothing entered security");
}

// ═══════════════════════════ M6: multi under-card return to deck bottom ═══════════════════════════
//
// BT9-111 Alphamon: Ouryuken `[End of Your Turn][OPT]` return ≤7 eligible under-cards to the deck
// bottom, gain 1 memory each. A `[Main]` test card returns 2 of 3 eligible under-cards and gains 2.

static M6_RETURN_PROMPT: PromptRef = PromptRef::new("r", "r", "r", "r");

static M6_ALPHAMON: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let me = ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0));
                let Some(_inst) = ctx.game.instance(&me) else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let selected =
                    ctx.choose_under_cards_where_prompt(&me, |_| true, 0, 2, &M6_RETURN_PROMPT)?;
                if selected.is_empty() {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let n = selected.len() as i32;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                        order: PlacementOrder::Choose,
                        host: me,
                        cards: crate::UnderCardSetData::Chosen(selected),
                    },
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: n,
                    },
                ]))
            },
        },
    )],
    ..dgm("M6ALPHA", &[Color::Black], 7, 13000)
};

static M6_U0: CardDef = dgm("M6U0", &[Color::Black], 3, 3000);
static M6_U1: CardDef = dgm("M6U1", &[Color::Black], 4, 5000);
static M6_U2: CardDef = dgm("M6U2", &[Color::Black], 5, 7000);

#[test]
fn m6_returns_two_under_cards_and_gains_memory() {
    let reg = Registry::new(vec![&M6_ALPHAMON, &M6_U0, &M6_U1, &M6_U2]);
    let mut g = main_game();
    g.memory = 0; // start at neutral to read the +2 cleanly (p0 side is positive)
    // 3 under-cards (idx 0,1,2) + top at idx 3.
    g.players[0]
        .battle
        .push(stack(1, &["M6U0", "M6U1", "M6U2", "M6ALPHA"], false));
    let before_deck = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    while r == StepResult::AwaitDecision {
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            // return under-cards at positions 0 and 1.
            DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    let c = e.committed();
    let inst = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("host survives");
    // 2 returned → host keeps top + 1 remaining under-card = 2 cards.
    assert_eq!(
        inst.stack().len(),
        2,
        "host kept the top + the 1 unreturned under-card"
    );
    assert_eq!(
        inst.stack_top().map(String::as_str),
        Some("M6ALPHA"),
        "the top is unchanged"
    );
    assert_eq!(
        c.players[0].deck.len(),
        before_deck + 2,
        "2 under-cards landed on the deck bottom"
    );
    // +2 memory (p0 side = positive in the p0-signed marker).
    assert_eq!(c.memory, 2, "gained 1 memory per returned card (+2)");
}

// ═══════════════════════════ M-PARTIAL: stack-aware special digivolve line ═══════════════════════════
//
// BT9-111: `[Digivolve] 3 from [Alphamon] w/ [Ouryumon] digivolution card` — a `DigivolveReq` with
// `name_exact: Some("アルファモン"), under_name: Some("オウリュウモン")`. The cost-3 line is available ONLY when
// the source Alphamon has an Ouryumon digivolution card; otherwise it's not.

static MP_OURYUMON: CardDef = CardDef {
    name: "オウリュウモン",
    ..dgm("MP-OURY", &[Color::Black], 6, 12000)
};
static MP_ALPHAMON: CardDef = CardDef {
    name: "アルファモン",
    ..dgm("MP-ALPHA", &[Color::Black], 6, 13000)
};

// The Lv.7 with the stack-aware special line (plus a costly printed line so digivolve isn't impossible
// without the under-card, letting us assert the *cheaper* line's availability).
static MP_OURYUKEN: CardDef = CardDef {
    name: "アルファモン：王竜剣",
    digivolve: &[
        // printed black Lv.6 line: cost 5 (the always-available baseline).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // special line: cost 3, from [Alphamon] w/ [Ouryumon] under-card.
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("アルファモン"),
            under_name: Some("オウリュウモン"),
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    ..dgm("MP-OURYUKEN", &[Color::Black], 7, 15000)
};

fn mp_reg() -> Registry {
    Registry::new(vec![&MP_OURYUMON, &MP_ALPHAMON, &MP_OURYUKEN])
}

#[test]
fn mpartial_cost3_line_available_with_ouryumon_under() {
    // Source Alphamon WITH an Ouryumon under-card → the cost-3 special line is available.
    let reg = mp_reg();
    let mut g = main_game();
    g.memory = 10;
    // Alphamon on top of Ouryumon (Ouryumon is a digivolution card under Alphamon).
    g.players[0]
        .battle
        .push(stack(1, &["MP-OURY", "MP-ALPHA"], false));
    g.players[0].hand = vec!["MP-OURYUKEN".into()];
    let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let costs = super::digivolve::line_costs(&sim.reader().digivolve_costs(
        0,
        0,
        1,
        super::LineQuery::PLAIN,
    ));
    assert!(
        costs.contains(&3),
        "the cost-3 special line is available with Ouryumon underneath: {costs:?}"
    );
}

#[test]
fn mpartial_cost3_line_unavailable_without_ouryumon_under() {
    // Source Alphamon WITHOUT an Ouryumon under-card → the cost-3 line is NOT offered (only the
    // printed cost-5 line, if its colour/level match).
    let mut g = main_game();
    g.memory = 10;
    // Alphamon on a non-Ouryumon Lv.5 base.
    static MP_BASE: CardDef = dgm("MP-BASE", &[Color::Black], 5, 9000);
    let reg = Registry::new(vec![&MP_OURYUMON, &MP_ALPHAMON, &MP_OURYUKEN, &MP_BASE]);
    g.players[0]
        .battle
        .push(stack(1, &["MP-BASE", "MP-ALPHA"], false));
    g.players[0].hand = vec!["MP-OURYUKEN".into()];
    let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let costs = super::digivolve::line_costs(&sim.reader().digivolve_costs(
        0,
        0,
        1,
        super::LineQuery::PLAIN,
    ));
    assert!(
        !costs.contains(&3),
        "the cost-3 special line is NOT available without Ouryumon: {costs:?}"
    );
    assert!(
        costs.contains(&5),
        "the printed cost-5 black Lv.6 line is still available: {costs:?}"
    );
}

// ═══════════════════════════ M7: `[Hand][Main]` activation ═══════════════════════════
//
// A Digimon card declares a `When::Main` + `ActiveAt::Hand` effect that places ITSELF (the activating
// hand card, by `ctx.activating_hand_idx()`) under a host (a "your Digimon"), paying 1 memory.
// `Action::ActivateHandMain` is legal only with a host in play; activating it buries the card and
// drops memory by 1. The host-by-name gate is a card concern; here ANY of your Digimon is a host.

static M7_HOST: CardDef = dgm("M7HOST", &[Color::Blue], 6, 12000);

// `condition` gate: the §15-8-4 "an activation whose requirement can't be met can't be declared" —
// so the box is offered only with a host in play (mirrors `can_activate_main`'s `main_condition_ok`).
fn m7_has_host(ctx: &Ctx) -> bool {
    !ctx.all_digimons(crate::FilterData::your_digimon())
        .is_empty()
}

static M7_HAND_MAIN: CardDef = CardDef {
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: Some(EffectCondition::AtActivation(m7_has_host)),
        run: |ctx| {
            let hosts = ctx.all_digimons(crate::FilterData::your_digimon());
            let Some(host) = hosts.first().cloned() else {
                return Ok(crate::OutcomeData::Nothing);
            };
            // "this card" = the activating hand card (engine-threaded index).
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::GainMemory {
                    player: ctx.controller,
                    delta: -1,
                },
                crate::OpData::PlaceHandCardUnderAsDigivolution {
                    host,
                    hand_index,
                    bottom: true,
                },
            ]))
        },
    })],
    ..dgm("M7HM", &[Color::Blue], 6, 11000)
};

#[test]
fn m7_hand_main_only_legal_with_host_and_places_self() {
    let reg = Registry::new(vec![&M7_HOST, &M7_HAND_MAIN]);
    // No host on the field → not legal.
    let mut g0 = main_game();
    g0.players[0].hand = vec!["M7HM".into()];
    assert!(
        !crate::legal_actions(&g0, &reg)
            .expect("board query settles")
            .contains(&Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
        "no host → [Hand][Main] not offered"
    );
    // With a host → legal, and activating it buries the card + pays 1 memory.
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M7HOST"));
    g.players[0].hand = vec!["M7HM".into()];
    assert!(
        crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
        "host present → [Hand][Main] offered"
    );
    let start = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0
        }),
        StepResult::Idle
    );
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("host");
    assert_eq!(
        host.stack_bottom().map(String::as_str),
        Some("M7HM"),
        "the activating card is the host's bottom dv card"
    );
    assert_eq!(
        host.stack_top().map(String::as_str),
        Some("M7HOST"),
        "host top unchanged"
    );
    assert!(
        !c.players[0].hand.iter().any(|x| x == "M7HM"),
        "left the hand"
    );
    assert_eq!(start - crate::memory_from(c, 0), 1, "paid 1 memory");
}

#[test]
fn m7_hand_main_not_offered_for_option_card() {
    // The hand-Main surface is for DIGIMON/Tamer cards; an Option's `[Hand][Main]` is reached via
    // `UseOption`, never `ActivateHandMain` (so a used-Option place-self stays the M9 path).
    static M7_OPTION: CardDef = CardDef {
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..dgm("M7OPT", &[Color::White], 0, 0)
    };
    let reg = Registry::new(vec![&M7_OPTION, &M7_HOST]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M7HOST"));
    g.players[0].hand = vec!["M7OPT".into()];
    assert!(
        !crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
        "an Option card is not offered ActivateHandMain"
    );
}

// ═══════════════════════════ M8: from-trash digivolve flag + cost poll ═══════════════════════════
//
// (1) A `[When Digivolving]` box that gates on "from the trash" (`Event::Digivolved.from_trash`)
// fires for a from-trash digivolve but NOT a hand digivolve. (2) A subject-keyed `When::WouldDigivolve`
// reducer on the digivolving instance (Matadormon-shape) reduces the from-trash digivolve's cost.

// The digivolving card pulled from the trash (the `into`): a `[When Digivolving]` that gains 1
// memory ONLY when `from_trash` reads true. (It becomes the new top AFTER the digivolve.)
static M8_INTO: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if matches!(
                    ctx.event,
                    crate::LiveEvent::Digivolved {
                        from_trash: true,
                        ..
                    }
                ) {
                    return Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]));
                }
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("M8INTO", &[Color::Purple], 5, 7000)
};

// The from-trash digivolve SOURCE (Matadormon-shape): its OWN top carries the subject-keyed
// `WouldDigivolve` reducer "when THIS would digivolve into a card FROM THE TRASH, reduce by 1". At
// poll time the source's top is THIS card (the `into` is still in the trash), so pool-1 finds it.
static M8_SOURCE: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !matches!(
                    ctx.event,
                    crate::LiveEvent::WouldDigivolve {
                        origin: DigivolveOrigin::Trash,
                        ..
                    }
                ) {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReduceDigivolveCost(1),
                }))
            },
        },
    )],
    ..dgm("M8SRC", &[Color::Purple], 4, 5000)
};

// A `[Main]` (on a separate card's top) that digivolves the SOURCE iid 1 into trash card 0 for cost 3.
static M8_DRIVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EffectDigivolveFromTrash {
                        target: ctx.game.test_reference(1),
                        trash_index: 0,
                        payment: Payment::Specified(3),
                        controller: 0,
                        requirements: RequirementMode::IGNORE_ALL,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("M8DRV", &[Color::Purple], 4, 5000)
};

static M8_BASE: CardDef = dgm("M8BASE", &[Color::Purple], 4, 5000);

#[test]
fn m8_from_trash_digivolve_sets_flag_and_reduces_cost() {
    // Source iid 1 (M8BASE) is digivolved from the trash into M8INTO by iid 2's `[Main]`.
    // The from-trash flag → the `[When Digivolving]` memory gain fires; the `WouldDigivolve` reducer
    // cuts the cost 3 → 2. Net memory: −2 (paid) +1 (gain) on p0's side.
    let reg = Registry::new(vec![&M8_INTO, &M8_SOURCE, &M8_DRIVER, &M8_BASE]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, "M8SRC")); // the digivolve SOURCE (carries the reducer)
    g.players[0].battle.push(on_field(2, "M8DRV")); // activates the from-trash digivolve
    g.players[0].trash = vec!["M8INTO".into()];
    g.players[0].deck = vec!["M8BASE".into(); 3]; // §8-1-3 draw source
    let start = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 2 });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        guard += 1;
        r = e.answer_choice(Answer::Bool(true));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    let src = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("source on field");
    assert_eq!(
        src.stack_top().map(String::as_str),
        Some("M8INTO"),
        "digivolved from the trash"
    );
    // Cost 3 reduced by 1 (the from-trash WouldDigivolve reducer) = 2 paid; +1 from the from-trash
    // `[When Digivolving]` memory gain → net −1 on p0's side.
    assert_eq!(
        start - crate::memory_from(c, 0),
        1,
        "paid (3-1) and gained 1 = net -1"
    );
}

#[test]
fn m8_hand_digivolve_does_not_set_from_trash() {
    // The SAME `[When Digivolving]` box does NOT fire its from-trash branch for a normal hand
    // digivolve (the memory gain is absent), and the from-trash reducer doesn't apply.
    let reg = Registry::new(vec![&M8_INTO, &M8_BASE]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, "M8BASE")); // a purple Lv.4 source
    g.players[0].hand = vec!["M8INTO".into()];
    g.players[0].deck = vec!["M8BASE".into(); 3];
    let start = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        guard += 1;
        r = e.answer_choice(Answer::Bool(true));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // Hand digivolve: from_trash=false → no memory gain, no reduction. Full cost 3 paid.
    assert_eq!(
        start - crate::memory_from(c, 0),
        3,
        "hand digivolve pays full cost, no from-trash gain"
    );
}

// ═══════════════════════════ M9: used-Option place-under + reveal-rest-to-trash ═══════════════════════════
//
// (1) An Option whose `[Main]` emits `Op::PlaceThisOptionUnderDigimon { host }` is buried under the
// host (not §9-1-5-trashed), firing `Event::UnderPlaced`. (2) `Op::owned reveal routing {
// rest_to_trash: true }` routes the unchosen revealed cards to the trash.

static M9_OPTION_PLACER: CardDef = CardDef {
    card_type: CardType::Option,
    play_cost: CardNumber::new(0),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            let hosts = ctx.all_digimons(crate::FilterData::your_digimon());
            match hosts.first() {
                Some(host) => Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisOptionUnderDigimon { host: host.clone() },
                ])),
                None => Ok(crate::OutcomeData::Nothing),
            }
        },
    })],
    ..dgm("M9OPT", &[Color::White], 0, 0)
};

static M9_HOST: CardDef = dgm("M9HOST", &[Color::White], 6, 12000);

#[test]
fn m9_used_option_placed_under_host_not_trashed() {
    let reg = Registry::new(vec![&M9_OPTION_PLACER, &M9_HOST]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M9HOST"));
    g.players[0].hand = vec!["M9OPT".into()];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        let kind = e.decision().expect("d").kind.selection_kind().clone();
        r = match kind {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].trash.iter().any(|x| x == "M9OPT"),
        "not §9-1-5-trashed"
    );
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("host");
    assert_eq!(
        host.stack_bottom().map(String::as_str),
        Some("M9OPT"),
        "buried as the bottom dv card"
    );
}

#[test]
fn m9_reveal_rest_to_trash_routes_to_trash() {
    // the owned reveal batch reveals 3 and —
    // with no digivolve — sends ALL 3 to the trash (not the deck bottom).
    static M9_TARGET: CardDef = dgm("M9TGT", &[Color::Black], 5, 9000);
    static M9_FILL: CardDef = dgm("M9FILL", &[Color::Black], 3, 3000);
    static M9_DRIVER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::reveal(
                        ctx.controller,
                        3,
                        RevealRemainder::Trash,
                        |_, batch| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::TrashRevealed { batch },
                            ]))
                        },
                    ))
                },
            },
        )],
        ..dgm("M9DRV", &[Color::Black], 6, 11000)
    };
    let reg = Registry::new(vec![&M9_DRIVER, &M9_TARGET, &M9_FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M9DRV"));
    g.players[0].deck = vec!["M9FILL".into(), "M9FILL".into(), "M9FILL".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].trash.iter().filter(|x| *x == "M9FILL").count(),
        3,
        "all 3 revealed (no digivolve) went to the trash"
    );
    assert!(
        c.players[0].deck.is_empty(),
        "nothing routed to the deck bottom"
    );
}
