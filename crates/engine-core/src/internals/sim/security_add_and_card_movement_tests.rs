//! (BT8) — engine-level mechanism tests for M2–M8. Each builds throwaway `CardDef` statics
//! with the new declarative fields / ops and drives them through the public `Engine` surface (or the
//! shared `Sim` / helpers directly where it tests a pure board read). Mirrors `deferred_leave_and_placement_tests.rs`.
//!
//! M2  `When::CardAddedToSecurity` (broadcast add trigger).
//! M3  `RuleLock::IgnoreDigivolveRequirements` (symmetric; gates ignore-reqs digivolves only).
//! M4  `RuleLock::OpponentUseOption` (one-sided; ＜Delay＞ ActivateMain exempt).
//! M5  turn-flag "opponent can't play Digimon by effects this turn".
//! M6  `DecisionKind::ChooseDigimonSumCapped` play-cost axis + Tamer pool.
//! M7  the owned reveal batch plays MULTIPLE (rest → trash).
//! M8  `Op::ReturnTrashToDeck { bottom }` + `Op::ReturnDigivolutionCardToHand { to_deck_bottom }`.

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

fn stack(iid: Iid, cards: &[&str]) -> Instance {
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
    g.memory = 5;
    g.next_iid = 100;
    g
}

static LBL: PromptRef = PromptRef::new("t", "t", "t", "t");

/// Drive the engine to `Idle`, declining any incidental engine decision (block / mode 0 / empty
/// pick) — for tests whose handover raises incidental prompts.
fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
    while r == StepResult::AwaitDecision {
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
            Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(false)),
            Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    r
}

// ════════════════════════════ M2: When::CardAddedToSecurity ════════════════════════════
//
// A reactor that DRAWS 1 when a card is added to ITS controller's security stack (broadcast,
// scoped via the event's `player`). An Option whose `[Main]` does ＜Recovery 1＞ (top of deck →
// security) must fire it once. (Draw is the canary; the deck has spare cards.)

static M2_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::CardAddedToSecurity,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // "your security": only react to a card added to the controller's own stack.
                let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("M2REACT", &[Color::Black], 4, 4000)
};

// A green Option whose `[Main]` runs ＜Recovery 1＞ (top of deck → security top).
static M2_RECOVERY_OPT: CardDef = CardDef {
    number: "M2RECOPT",
    name: "M2RECOPT",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(1),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::ToSecurityFromDeck {
                    player: ctx.controller,
                    n: 1,
                },
            ]))
        },
    })],
    ..CardDef::EMPTY
};

#[test]
fn m2_recovery_fires_card_added_to_security() {
    let reg = Registry::new(vec![&M2_REACTOR, &M2_RECOVERY_OPT]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M2REACT"));
    g.players[0].hand = vec!["M2RECOPT".into()];
    g.players[0].deck = vec!["M2REACT".into(); 4]; // ＜Recovery＞ source + the reactor draw
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        1,
        "＜Recovery 1＞ added a card"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the M2 reactor drew 1 (deck 4 → 1 to security + 1 drawn = 2 consumed)"
    );
    assert_eq!(c.players[0].deck.len(), 2);
}

#[test]
fn m2_no_fire_when_nothing_added() {
    // An empty deck adds nothing → no CardAddedToSecurity → no draw.
    let reg = Registry::new(vec![&M2_REACTOR, &M2_RECOVERY_OPT]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M2REACT"));
    g.players[0].hand = vec!["M2RECOPT".into()];
    g.players[0].deck = Vec::new(); // ＜Recovery＞ finds nothing
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(c.players[0].security.len(), 0, "nothing to recover");
    assert_eq!(c.players[0].hand.len(), 0, "no add → no reactor draw");
}

// ════════════════════════════ M3: RuleLock::IgnoreDigivolveRequirements ════════════════════════════
//
// BT8-059 Kokuwamon: "[All Turns] Players can't ignore digivolution requirements." Symmetric.
// (a) an `Op::EffectDigivolveFromHand` (ignore-reqs) is BLOCKED while the lock is live.
// (b) DNA digivolve and a cost-WAIVER (＜Blast Digivolve＞) STILL work (the Q1739/Q1740 boundary).

// The lock carrier (a vanilla Digimon top with the rule).
static M3_LOCK: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::IgnoreDigivolveRequirements,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..dgm("M3LOCK", &[Color::Black], 3, 3000)
};

// A `[Main]` that does an ignore-reqs DigivolveFromHand of the hand card at idx 0 onto iid 1.
static M3_IGNORE_REQS: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // Source = the acting instance (the M3_IGNORE_REQS top, iid = ctx.self_iid.clone()).
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EffectDigivolveFromHand {
                        target: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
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
    ..dgm("M3IGN", &[Color::Red], 4, 4000)
};

// A high-level Digimon to digivolve INTO via the ignore-reqs path (its printed reqs would NOT
// accept a Lv.4 source, proving the path bypasses them when unlocked).
static M3_TARGET: CardDef = dgm("M3TGT", &[Color::Red], 6, 11000);

#[test]
fn m3_ignore_reqs_digivolve_blocked_by_lock() {
    let reg = Registry::new(vec![&M3_LOCK, &M3_IGNORE_REQS, &M3_TARGET]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M3IGN")); // the actor (acquires the new top)
    g.players[0].hand = vec!["M3TGT".into()];
    g.players[0].deck = vec!["M3IGN".into(); 2];
    // Opponent carries the lock (symmetric — binds p0's ignore-reqs digivolve too).
    g.players[1].battle.push(on_field(2, "M3LOCK"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // Blocked: the hand card stayed, iid 1 still has its single-card stack.
    assert_eq!(
        c.players[0].hand,
        vec!["M3TGT".to_string()],
        "not digivolved"
    );
    assert_eq!(
        c.players[0].battle[0].stack(),
        vec!["M3IGN".to_string()],
        "no card stacked"
    );
}

#[test]
fn m3_ignore_reqs_digivolve_works_without_lock() {
    // Same setup but NO lock on the board → the ignore-reqs digivolve goes through.
    let reg = Registry::new(vec![&M3_LOCK, &M3_IGNORE_REQS, &M3_TARGET]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M3IGN"));
    g.players[0].hand = vec!["M3TGT".into()];
    g.players[0].deck = vec!["FILLER".into(); 2]; // a distinct §8-1-3 draw card (not M3TGT)
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // The ignore-reqs digivolve stacked M3TGT (and drew 1 from the deck per §8-1-3).
    assert!(
        !c.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"M3TGT".to_string()),
        "the M3TGT hand card was used"
    );
    assert_eq!(
        c.players[0].battle[0].stack(),
        vec!["M3IGN".to_string(), "M3TGT".to_string()],
        "the ignore-reqs digivolve stacked the target"
    );
}

// (c) M3 boundary (BT8-110 Armor Texture! / BT7-051): a `EffectDigivolveFromHand` whose source ACTUALLY
// MEETS the hand card's printed line is "requirements NOT ignored" → the lock does NOT block it.
static M3_ENFORCE_TGT: CardDef = CardDef {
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
    ..dgm("M3ENF", &[Color::Red], 5, 6000)
};

#[test]
fn m3_enforce_reqs_digivolve_allowed_under_lock() {
    // The actor (M3IGN, a Red Lv.4) digivolves into M3ENF, whose printed line accepts a Red Lv.4,
    // via the same `Op::EffectDigivolveFromHand` path. Even with the lock LIVE the source MEETS the line —
    // no requirement is ignored — so the digivolve goes through (the BT8-110 / BT7-051 use). Revert
    // the smart gate (back to the unconditional `return Ok(())`) and this fails.
    let reg = Registry::new(vec![&M3_LOCK, &M3_IGNORE_REQS, &M3_ENFORCE_TGT]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M3IGN"));
    g.players[0].hand = vec!["M3ENF".into()];
    g.players[0].deck = vec!["FILLER".into(); 2];
    g.players[1].battle.push(on_field(2, "M3LOCK")); // lock LIVE (symmetric)
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].battle[0].stack(),
        vec!["M3IGN".to_string(), "M3ENF".to_string()],
        "source meets the line → not 'ignoring requirements' → digivolve allowed despite the lock"
    );
}

// ── M3 boundary: DNA digivolve (Q1739) and a cost-waiver ＜Blast Digivolve＞ (Q1740) STILL work ──

static M3_DNA_A: CardDef = dgm("M3DNAA", &[Color::Red], 4, 4000);
static M3_DNA_B: CardDef = dgm("M3DNAB", &[Color::Blue], 4, 4000);
static M3_DNA_RESULT: CardDef = CardDef {
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        cost: 0,
    }],
    ..dgm("M3DNAR", &[Color::Red], 5, 6000)
};

#[test]
fn m3_dna_digivolve_still_works_under_lock() {
    let reg = Registry::new(vec![&M3_LOCK, &M3_DNA_A, &M3_DNA_B, &M3_DNA_RESULT]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M3DNAA"));
    g.players[0].battle.push(on_field(2, "M3DNAB"));
    g.players[0].hand = vec!["M3DNAR".into()];
    g.players[0].deck = vec!["FILLER".into(); 2]; // §8-2-3 draw card (distinct from M3DNAR)
    // Lock live on the opponent (symmetric) — must NOT block a DNA digivolution (Q1739).
    g.players[1].battle.push(on_field(3, "M3LOCK"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        !c.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"M3DNAR".to_string()),
        "the DNA card was consumed"
    );
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top() == Some(&"M3DNAR".to_string())),
        "DNA digivolution completed despite the ignore-reqs lock (Q1739)"
    );
}

// A ＜Blast Digivolve＞ result: digivolvable from a Lv.4 red source (a real printed requirement —
// the waiver only frees the COST, not the requirements, so the line IS validated).
static M3_BLAST_RESULT: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 7,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    ..dgm("M3BLR", &[Color::Red], 5, 6000)
};
// A Digimon whose `[Main]` ＜Blast Digivolve＞s iid 1 into the M3_BLAST_RESULT hand card for FREE.
static M3_BLASTER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::BlastDigivolve {
                        target: _ctx.game.test_reference(1),
                        hand_index: 0,
                        payment: Payment::WithoutPaying, // §16-26 cost waiver
                    },
                ]))
            },
        },
    )],
    ..dgm("M3BLASTER", &[Color::Red], 4, 4000)
};

#[test]
fn m3_cost_waiver_blast_digivolve_still_works_under_lock() {
    let reg = Registry::new(vec![&M3_LOCK, &M3_BLASTER, &M3_BLAST_RESULT]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M3BLASTER")); // iid 1 = the Lv.4 red source
    g.players[0].hand = vec!["M3BLR".into()];
    g.players[0].deck = vec!["FILLER".into(); 2]; // §8-1-3 draw card (distinct from M3BLR)
    // Lock live on the opponent — must NOT block a "without paying the cost" digivolve (Q1740).
    g.players[1].battle.push(on_field(2, "M3LOCK"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"M3BLR".to_string()),
        "the Blast card was consumed"
    );
    assert_eq!(
        c.players[0].battle[0].stack_top(),
        Some(&"M3BLR".to_string()),
        "the cost-waiver ＜Blast Digivolve＞ completed despite the ignore-reqs lock (Q1740)"
    );
}

// ════════════════════════════ M4: RuleLock::OpponentUseOption ════════════════════════════
//
// BT8-057 Shivamon: "your opponent can't use Option cards." One-sided.
// (a) `Action::UseOption` is illegal (not in legal_actions) AND the handler no-ops while locked.
// (b) a ＜Delay＞ `ActivateMain` on a placed Option STILL works (Q1737 — not "using an Option").

// A simple Option whose `[Main]` gains 2 memory (the canary).
static M4_OPT: CardDef = CardDef {
    number: "M4OPT",
    name: "M4OPT",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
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
    })],
    ..CardDef::EMPTY
};

// A red Digimon to satisfy the §4-22 colour requirement of M4_OPT (so use is otherwise legal).
static M4_RED: CardDef = dgm("M4RED", &[Color::Red], 3, 3000);

// The lock carrier (opponent side): "your opponent can't use Option cards".
static M4_LOCK: CardDef = CardDef {
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentUseOption,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..dgm("M4LOCK", &[Color::Green], 5, 12000)
};

#[test]
fn m4_use_option_blocked_by_lock() {
    let reg = Registry::new(vec![&M4_OPT, &M4_RED, &M4_LOCK]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M4RED")); // §4-22 red source
    g.players[0].hand = vec!["M4OPT".into()];
    g.players[1].battle.push(on_field(2, "M4LOCK")); // opponent locks p0
    // legal_actions must NOT list the UseOption action.
    let legal = crate::legal_actions(&g, &reg).expect("board query settles");
    assert!(
        !legal.iter().any(|a| matches!(a, Action::UseOption { .. })),
        "a locked player's UseOption is not offered: {legal:?}"
    );
    // And a directly-submitted UseOption is a no-op (defense-in-depth).
    let before = g.memory;
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(c.memory, before, "the locked use gained no memory");
    assert_eq!(
        c.players[0].hand,
        vec!["M4OPT".to_string()],
        "Option stayed"
    );
}

#[test]
fn m4_use_option_allowed_without_lock() {
    let reg = Registry::new(vec![&M4_OPT, &M4_RED, &M4_LOCK]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M4RED"));
    g.players[0].hand = vec!["M4OPT".into()];
    // no lock on the board.
    let legal = crate::legal_actions(&g, &reg).expect("board query settles");
    assert!(
        legal.iter().any(|a| matches!(a, Action::UseOption { .. })),
        "without the lock the UseOption is offered"
    );
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 5 - 1 + 2, "paid 1, gained 2");
}

// A ＜Delay＞-style Option ALREADY in the battle area whose `[Main]` gains 2 memory — `ActivateMain`
// on it is NOT "using an Option" (Q1737), so the lock must NOT block it.
static M4_DELAY: CardDef = CardDef {
    number: "M4DELAY",
    name: "M4DELAY",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    effects: &[Effect::new(
        When::Main,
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
fn m4_delay_activate_main_exempt_from_lock() {
    let reg = Registry::new(vec![&M4_DELAY, &M4_LOCK]);
    let mut g = main_game();
    // The placed Delay Option (entered last turn so the §16-17 same-turn lock is clear).
    let mut delay = on_field(1, "M4DELAY");
    delay.entered_turn = 0; // != turn_count (1) → activatable
    g.players[0].battle.push(delay);
    g.players[1].battle.push(on_field(2, "M4LOCK")); // opponent locks p0's Option USE
    let mut e = Engine::new(g, &reg);
    // ActivateMain on the placed Option works (Q1737: not "using an Option card").
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        e.committed().memory,
        5 + 2,
        "the ＜Delay＞ ActivateMain gained memory despite the use lock (Q1737)"
    );
}

// ════════════════════════════ M5: opponent can't play Digimon by effects ════════════════════════════
//
// BT8-097 Crimson Blaze: "Your opponent can't play Digimon by effects until the end of their turn."
// (a) the lock flag blocks an effect-driven Digimon play (play_card_from_zone), card stays in zone.
// (b) a Tamer effect-play is UNAFFECTED.
// (c) the flag clears at the locked player's turn handover.

// A `[Main]` that plays a Digimon from the controller's TRASH for free (effect-driven play).
static M5_PLAY_FROM_TRASH: CardDef = CardDef {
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
    ..dgm("M5PLAYER", &[Color::Red], 4, 4000)
};

static M5_DGM: CardDef = dgm("M5DGM", &[Color::Red], 3, 3000);
static M5_TMR: CardDef = tamer("M5TMR", &[Color::Red]);

#[test]
fn m5_effect_digimon_play_blocked_while_locked() {
    let reg = Registry::new(vec![&M5_PLAY_FROM_TRASH, &M5_DGM, &M5_TMR]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M5PLAYER"));
    g.players[0].trash = vec!["M5DGM".into()];
    g.cant_play_digimon_by_effect = Some(0); // p0 is locked
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].trash,
        vec!["M5DGM".to_string()],
        "the blocked Digimon stays in the trash"
    );
    assert_eq!(c.players[0].battle.len(), 1, "no new Digimon entered");
}

#[test]
fn m5_effect_digimon_play_works_when_unlocked() {
    let reg = Registry::new(vec![&M5_PLAY_FROM_TRASH, &M5_DGM, &M5_TMR]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M5PLAYER"));
    g.players[0].trash = vec!["M5DGM".into()];
    // not locked.
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].trash.is_empty(), "the Digimon left the trash");
    assert_eq!(c.players[0].battle.len(), 2, "the Digimon entered play");
}

#[test]
fn m5_tamer_effect_play_unaffected_by_lock() {
    // The lock is "can't play DIGIMON by effects" — a Tamer play still works.
    static M5_PLAY_TAMER: CardDef = CardDef {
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
        ..dgm("M5TPLAYER", &[Color::Red], 4, 4000)
    };
    let reg = Registry::new(vec![&M5_PLAY_TAMER, &M5_TMR]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M5TPLAYER"));
    g.players[0].trash = vec!["M5TMR".into()];
    g.cant_play_digimon_by_effect = Some(0); // p0 locked — but a Tamer is not a Digimon
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].trash.is_empty(), "the Tamer left the trash");
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["M5TMR".to_string()]),
        "the Tamer entered despite the Digimon-play lock"
    );
}

#[test]
fn m5_lock_clears_at_locked_players_turn_end() {
    // Lock p0 on p0's own turn; Pass takes the turn to the genuine handover (`t == p0`, the locked
    // player) → the flag clears. Mirrors the `no_battle_deletion_this_turn` reset model.
    let reg = Registry::new(vec![&M5_DGM]);
    let mut g = main_game();
    g.cant_play_digimon_by_effect = Some(0); // locked on p0's own turn
    g.memory = 5; // deep on p0's side so Pass flips the turn immediately
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    assert_eq!(drive(&mut e, r), StepResult::Idle);
    // After the genuine handover the ending turn was p0 (the locked one) → flag cleared.
    assert_eq!(
        e.committed().cant_play_digimon_by_effect,
        None,
        "the lock cleared at the locked player's turn handover"
    );
}

// ════════════════════════════ M6: ChooseDigimonSumCapped play-cost axis + Tamer pool ════════════════════════════
//
// BT8-105/070 shape: pick any number of the opponent's Digimon (and BT8-070 Tamers) whose PRINTED
// play costs add up to N or less. Q1785: ALWAYS the printed play cost, ignoring reductions.

// A `[Main]` that picks an explicit Digimon∪Tamer pool capped on play cost = 6, then deletes them.
static M6_PICKER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let opp = 1 - ctx.controller;
                // Build the pool: the opponent's battle instances (Digimon ∪ Tamers).
                let pool: Vec<crate::InstanceRef> = ctx.game.battle(opp).map(|i| i.iid()).collect();
                let chosen = ctx.pick_from_iids_sum_capped_play_cost_prompt(pool, 6, &LBL)?;
                Ok(crate::OutcomeData::Sequence(
                    chosen
                        .into_iter()
                        .map(|iid| crate::OpData::Delete { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..dgm("M6PICK", &[Color::Black], 6, 11000)
};

// Opponent cards: a Lv.3 Digimon (play cost 3), a Lv.4 Digimon (cost 4), and a Tamer (cost ~0 →
// give it a real play cost so the cap math is meaningful).
static M6_DGM3: CardDef = dgm("M6D3", &[Color::Red], 3, 3000); // play_cost 3
static M6_DGM4: CardDef = dgm("M6D4", &[Color::Red], 4, 4000); // play_cost 4
static M6_TAMER: CardDef = CardDef {
    play_cost: CardNumber::new(2),
    ..tamer("M6T", &[Color::Red])
};

#[test]
fn m6_play_cost_capped_pick_over_digimon_and_tamer() {
    let reg = Registry::new(vec![&M6_PICKER, &M6_DGM3, &M6_DGM4, &M6_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M6PICK"));
    g.players[1].battle.push(on_field(10, "M6D3")); // cost 3
    g.players[1].battle.push(on_field(11, "M6D4")); // cost 4
    g.players[1].battle.push(on_field(12, "M6T")); // Tamer, cost 2
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    // The decision must be a play-cost-axis sum cap over the 3 opponent cards.
    let d = e.decision().expect("paused");
    match d.kind.selection_kind() {
        DecisionKind::ChooseDigimonSumCapped {
            options,
            dp_cap,
            axis,
            ..
        } => {
            assert_eq!(*axis, SumAxis::PrintedPlayCost, "M6: the play-cost axis");
            assert_eq!(*dp_cap, 6);
            assert_eq!(options.len(), 3, "Digimon ∪ Tamer pool");
        }
        o => panic!("expected ChooseDigimonSumCapped: {o:?}"),
    }
    // Choose the Lv.4 Digimon (cost 4) + the Tamer (cost 2) = 6 ≤ 6 (a Digimon AND a Tamer).
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![11, 12])),
        StepResult::Idle
    );
    let c = e.committed();
    let alive: Vec<crate::Iid> = c.players[1].battle.iter().map(|i| i.iid).collect();
    assert_eq!(alive, vec![10], "only the cost-3 Digimon survives");
}

#[test]
fn m6_play_cost_sum_over_cap_is_rejected() {
    // The engine re-validates the printed-cost sum on the PlayCost axis: 3 + 4 + 2 = 9 > 6 ⇒ the
    // over-cap subset is rejected and the decision re-raises (the replay model keeps the bad answer
    // at the cursor, so the pause persists — proving the cap is enforced, Q1785).
    let reg = Registry::new(vec![&M6_PICKER, &M6_DGM3, &M6_DGM4, &M6_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M6PICK"));
    g.players[1].battle.push(on_field(10, "M6D3"));
    g.players[1].battle.push(on_field(11, "M6D4"));
    g.players[1].battle.push(on_field(12, "M6T"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    // An over-cap answer (all three, sum 9 > 6) is rejected → still awaiting the decision, and
    // nothing was deleted (the run never reached the `Op::Delete`s).
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10, 11, 12])),
        StepResult::AwaitDecision,
        "an over-cap subset is rejected"
    );
    assert_eq!(
        e.committed().players[1].battle.len(),
        3,
        "no deletion while the over-cap pick is pending"
    );
}

// ════════════════════════════ M7: Op::owned reveal routing plays MULTIPLE ════════════════════════════
//
// BT8-068/106 shape: reveal N, play SOME (here 2) of the matching Digimon for free, trash the rest.

// A `[Main]` that reveals 3, plays offsets [0,2] free, and trashes the remaining cards.
static M7_MULTI: CardDef = CardDef {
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
                    RevealRemainder::DeckBottom,
                    move |_ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Simultaneous(
                                crate::SimultaneousData::PlayWithoutPaying {
                                    sources: vec![DeckOffset(0), DeckOffset(2)]
                                        .into_iter()
                                        .map(|offset| crate::PlaySourceData::Revealed {
                                            batch: batch.clone(),
                                            offset,
                                        })
                                        .collect(),
                                    trigger_on_play: true,
                                    enters_suspended: false,
                                    then_grant: None,
                                },
                            ),
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![],
                                rest: RevealRemainder::Trash,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..dgm("M7MULTI", &[Color::Black], 6, 11000)
};

static M7_PLAYABLE: CardDef = dgm("M7P", &[Color::Black], 3, 3000);

#[test]
fn m7_reveal_play_two_rest_trashed() {
    let reg = Registry::new(vec![&M7_MULTI, &M7_PLAYABLE]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M7MULTI"));
    // Deck top (tail) first: reveal order offset0 = the last element.
    // Build deck so the top 3 revealed are [P(0), P(1), P(2)] plus the §8-1-3 path needs no extra.
    g.players[0].deck = vec!["M7P".into(), "M7P".into(), "M7P".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // offsets 0 and 2 were played (2 new battle instances besides the actor); offset 1 → trash.
    assert_eq!(
        c.players[0].battle.len(),
        3,
        "the actor + 2 played Digimon (offsets 0 and 2)"
    );
    assert_eq!(
        c.players[0].trash,
        vec!["M7P".to_string()],
        "the 1 unplayed revealed card (offset 1) was trashed"
    );
    assert!(c.players[0].deck.is_empty(), "all 3 revealed left the deck");
}

#[test]
fn m7_single_owned_play_keeps_rest_hand_route() {
    // SERDE-COMPAT: a pre-M7 op carrying only `play_offset` (the legacy single field) folds into
    // `play_offsets` at the handler — plays exactly that one, rest to hand (the ST13 behaviour).
    let reg = Registry::new(vec![&M7_PLAYABLE]);
    let mut g = main_game();
    g.players[0].deck = vec!["M7P".into(), "M7P".into()];
    let answers: Vec<Answer> = Vec::new();
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_sequence(
        vec![
            crate::OpData::BeginReveal { player: 0, n: 2 },
            crate::OpData::Simultaneous(crate::SimultaneousData::PlayWithoutPaying {
                sources: vec![DeckOffset(0)]
                    .into_iter()
                    .map(|offset| crate::PlaySourceData::Revealed {
                        batch: RevealBatch::new(0),
                        offset,
                    })
                    .collect(),
                trigger_on_play: true,
                enters_suspended: false,
                then_grant: None,
            }),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::Hand,
            },
        ],
        Some(crate::sim::EffectSource::effect(
            "X",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("apply");
    assert_eq!(
        g.players[0].battle.len(),
        1,
        "the legacy single offset played one"
    );
    assert_eq!(
        g.players[0].hand,
        vec!["M7P".to_string()],
        "the rest went to hand (rest_to_hand)"
    );
}

// ════════════════════════════ M8: → deck BOTTOM flag extensions ════════════════════════════
//
// BT8-112 shape: (a) a trash card returns to the deck BOTTOM as a cost; (b) an under-card returns
// to the deck BOTTOM (not hand).

#[test]
fn m8a_return_trash_to_deck_bottom() {
    let reg = Registry::new(vec![&M8_RET]);
    let mut g = main_game();
    g.players[0].trash = vec!["A".into(), "B".into()];
    g.players[0].deck = vec!["TOP".into()]; // tail = current deck top
    let answers: Vec<Answer> = Vec::new();
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_op(
        crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
            order: PlacementOrder::Choose,
            selections: vec![(0, vec![0])],
            bottom: true,
        }),
        Some(crate::sim::EffectSource::effect(
            "X",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("apply");
    // "A" went to the deck BOTTOM = index 0; the original "TOP" stays at the tail.
    assert_eq!(
        g.players[0].deck,
        vec!["A".to_string(), "TOP".to_string()],
        "the trash card landed at the deck bottom (index 0)"
    );
    assert_eq!(g.players[0].trash, vec!["B".to_string()]);
}

#[test]
fn m8a_return_trash_to_deck_top_default() {
    // bottom:false keeps the original deck-TOP behaviour (BT4-074 regression).
    let reg = Registry::new(vec![&M8_RET]);
    let mut g = main_game();
    g.players[0].trash = vec!["A".into()];
    g.players[0].deck = vec!["TOP".into()];
    let answers: Vec<Answer> = Vec::new();
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_op(
        crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
            order: PlacementOrder::Choose,
            selections: vec![(0, vec![0])],
            bottom: false,
        }),
        Some(crate::sim::EffectSource::effect(
            "X",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("apply");
    // "A" went to the deck TOP = the tail (drawn next).
    assert_eq!(g.players[0].deck, vec!["TOP".to_string(), "A".to_string()]);
}

#[test]
fn m8b_return_under_card_to_deck_bottom() {
    let reg = Registry::new(vec![&M8_RET, &M8_UNDER]);
    let mut g = main_game();
    // A 2-card stack: under = "M8UND" (index 0), top = "M8RET" (index 1).
    g.players[0].battle.push(stack(1, &["M8UND", "M8RET"]));
    g.players[0].deck = vec!["TOP".into()];
    let answers: Vec<Answer> = Vec::new();
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_op(
        crate::OpData::ReturnDigivolutionCardToHand {
            card: crate::SelectedUnderCardData::test_selected(1, 0), // the under-card
            to_deck_bottom: true,
        },
        Some(crate::sim::EffectSource::effect(
            "X",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("apply");
    // The under-card went to the deck BOTTOM (index 0), NOT the hand; the top stays.
    assert_eq!(
        g.players[0].deck,
        vec!["M8UND".to_string(), "TOP".to_string()],
        "the under-card landed at the deck bottom"
    );
    assert!(g.players[0].hand.is_empty(), "NOT a hand return");
    assert_eq!(
        g.players[0].battle[0].stack(),
        vec!["M8RET".to_string()],
        "the top remains on the field"
    );
}

#[test]
fn m8b_return_under_card_to_hand_default() {
    // to_deck_bottom:false keeps the D hand return (BT1-084 regression).
    let reg = Registry::new(vec![&M8_RET, &M8_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M8UND", "M8RET"]));
    let answers: Vec<Answer> = Vec::new();
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_op(
        crate::OpData::ReturnDigivolutionCardToHand {
            card: crate::SelectedUnderCardData::test_selected(1, 0),
            to_deck_bottom: false,
        },
        Some(crate::sim::EffectSource::effect(
            "X",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("apply");
    assert_eq!(
        g.players[0].hand,
        vec!["M8UND".to_string()],
        "the under-card returned to the hand"
    );
}

static M8_RET: CardDef = dgm("M8RET", &[Color::Blue], 7, 16000);
static M8_UNDER: CardDef = dgm("M8UND", &[Color::Green], 6, 11000);
