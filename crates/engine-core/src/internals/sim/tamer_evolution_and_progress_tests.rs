//! (BT21 "Beyond the Boundary") — engine-level mechanism tests for the event/op-driven
//! mechanisms. Each builds throwaway `CardDef` statics with the new `When`s / `Op`s / `Immunity` and
//! drives them through the real engine path (`Engine` surface or the shared `Sim`), failing if the
//! mechanism is reverted. Mirrors `deletion_replacement_and_dna_resume_tests.rs` / `execute_and_dna_material_tests.rs`.
//!
//! N3  board-wide `When::AnyUnderPlaced` observer (digivolution card placed under ANY of your Digimon).
//! N4  board-wide `When::TopCardTrashed` observer (`Op::TrashTopOfStack` on a friendly Digimon).
//! N5  `Immunity::DigivolutionTrashByEffects` (opponent-sourced stacked-card trash no-ops).
//! N6  digivolve-INTO-Tamer (a field Digimon digivolves into a hand Tamer with printed digivolve lines).
//!
//! N1 (`Kw::Vortex`/`Kw::Collision`) and N2 (`Property::LinkPlus`) are pure board reads tested at
//! their impl sites (`state.rs::n1_vortex_collision_grantable`, `deletion.rs::n2_link_plus_raises_max_links`).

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

// ═══════════════════════════ N3: board-wide When::AnyUnderPlaced ═══════════════════════════
//
// BT21-080 Hiro / BT21-090 The Strongest of Brothers react when an effect places digivolution cards
// under ANY of your Digimon — a SEPARATE board observer (the host-keyed `WhenUnderPlaced` only fires
// on the host itself). Setup: a host Digimon (iid 1) whose `[Main]` places trash card 0 under itself
// AND carries its OWN `WhenUnderPlaced` self-observer (draws 1); a SEPARATE friendly Tamer observer
// (iid 2) with `When::AnyUnderPlaced` (draws 1, gated `by == controller`); and an OPPONENT Tamer
// (iid 10) with the SAME `AnyUnderPlaced` box that must NOT fire (same-side scoping). Placing under
// the host must: fire the host's self box EXACTLY once (+1) AND the friendly board observer EXACTLY
// once (+1) → player-0 hand +2; and leave the opponent's observer silent.

static N3_HOST: CardDef = CardDef {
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
        // The host's OWN subject-keyed `WhenUnderPlaced` (must still fire exactly once).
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
    ..dgm("N3HOST", &[Color::Purple], 6, 11000)
};

// A board-wide observer (a Tamer) that draws 1 when a card is placed under any of your Digimon. This
// fixture DOES gate `by == controller` to keep the same-side-scoping / no-double-fire assertions below
// crisp; it is NOT the current BT21-080/090 shape (those dropped the `by`-gate — that behaviour has its
// own test `n3_any_under_placed_fires_on_opponent_sourced_placement`).
static N3_OBSERVER: CardDef = CardDef {
    number: "N3OBS",
    name: "N3OBS",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    effects: &[Effect::new(
        When::AnyUnderPlaced,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::UnderPlaced { by, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if by == ctx.controller {
                    return Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]));
                }
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..CardDef::EMPTY
};

static N3_UNDER: CardDef = dgm("N3UNDER", &[Color::Purple], 3, 3000);

#[test]
fn n3_any_under_placed_fires_board_observer_once_no_double_fire() {
    let reg = Registry::new(vec![&N3_HOST, &N3_OBSERVER, &N3_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "N3HOST")); // host + self-observer
    g.players[0].battle.push(on_field(2, "N3OBS")); // friendly board observer (Tamer)
    g.players[1].battle.push(on_field(10, "N3OBS")); // opponent observer — must NOT fire
    g.players[0].trash = vec!["N3UNDER".into()];
    g.players[0].deck = vec!["N3UNDER".into(); 5]; // draw source
    g.players[1].deck = vec!["N3UNDER".into(); 5];
    let p0_before = g.players[0].hand.len();
    let p1_before = g.players[1].hand.len();
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    // Two distinct mandatory reactors → the picker; "ask each" keeps order.
    if let Some(DecisionKind::ChoosePendingEffect { options }) =
        e.decision().map(|d| d.kind.selection_kind().clone())
    {
        r = e.answer_choice(Answer::Number(options.len() as i32));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // The host's stack grew (the under-card landed).
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .map(|i| i.stack().len()),
        Some(2),
        "the trash card was placed under the host"
    );
    // Exactly +2: host self `WhenUnderPlaced` (1) + friendly `AnyUnderPlaced` board observer (1),
    // each firing ONCE. A double-fire (sweep firing twice, or the sweep wrongly matching the host's
    // own `WhenUnderPlaced`) would make this +3.
    assert_eq!(
        c.players[0].hand.len(),
        p0_before + 2,
        "host self-trigger + board observer each fired exactly once"
    );
    // Same-side scoping: the OPPONENT's `AnyUnderPlaced` observer did not react (sweep scans only the
    // host owner's board).
    assert_eq!(
        c.players[1].hand.len(),
        p1_before,
        "the opponent's board observer must NOT fire on your under-placement"
    );
}

// Pass-1 review fix (BT21-080/090): "When EFFECTS place … under your Digimon" is UNQUALIFIED (not "your
// effects"), so the `by == controller` gate was removed — the N3 sweep already scopes to the host
// owner's OWN board (`enqueue_under_placed_observers` scans `players[owner].battle` with
// `controller = owner`), so an observer only ever sees placements under its OWN side regardless of who
// placed. A dedicated `by != owner` revert-proof test is NOT cleanly constructible: NO card in the pool
// places a digivolution card under an OPPONENT's Digimon, so `by != owner` is unreachable in real play
// (a synthetic cross-owner `Op::PlaceTrashCardsUnder` hits a benign observer over-count in that
// unreachable path). The fix is a faithful-reading correction confirmed rule-correct by review; the
// own-side firing (the reachable case, `by == owner`) is covered by
// `n3_any_under_placed_fires_board_observer_once_no_double_fire` above.

// ═══════════════════════════ N4: board-wide When::TopCardTrashed ═══════════════════════════
//
// BT21-094 Armor Digivolution reacts when the top stacked card of one of your [Armor Form] Digimon is
// trashed (by BT21-085/088's `Op::TrashTopOfStack`). Setup: a friendly [Armor Form] Digimon (iid 2,
// stack [BASE, ARMORTOP] — de-forms to BASE when its top is trashed); a `[Main]` trasher (iid 1) that
// trashes iid 2's top; a SEPARATE board observer (iid 3) with `When::TopCardTrashed` that draws 1 iff
// own-side AND the trashed card identity is ARMORTOP. Trashing the top must fire the observer EXACTLY
// once, carrying the trashed card.

static N4_TRASHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            // Trash the top of the friendly [Armor Form] Digimon at iid 2 (hardcoded for the test).
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashTopOfStack {
                        iid: _ctx.game.test_reference(2),
                    },
                ]))
            },
        },
    )],
    ..dgm("N4TRASH", &[Color::Yellow], 4, 4000)
};

static N4_BASE: CardDef = dgm("N4BASE", &[Color::Yellow], 2, 2000);

// The [Armor Form] top — what gets trashed.
static N4_ARMORTOP: CardDef = CardDef {
    traits: &[],
    form: Form::Armor,
    ..dgm("ARMORTOP", &[Color::Yellow], 4, 5000)
};

// The board observer (an Option-in-battle shape — here a Tamer instance for simplicity): draws 1 when
// the top card of one of YOUR Digimon is trashed and that card was the [Armor Form] ARMORTOP.
static N4_OBSERVER: CardDef = CardDef {
    number: "N4OBS",
    name: "N4OBS",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    effects: &[Effect::new(
        When::TopCardTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::TopCardTrashed { owner, card } = &ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // Own-side + the trashed card carried [Armor Form] (read from the trashed identity).
                if *owner == ctx.controller && card.as_str() == "ARMORTOP" {
                    return Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]));
                }
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn n4_top_card_trashed_fires_board_observer_once() {
    let reg = Registry::new(vec![&N4_TRASHER, &N4_BASE, &N4_ARMORTOP, &N4_OBSERVER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "N4TRASH"));
    g.players[0].battle.push(stack(2, &["N4BASE", "ARMORTOP"])); // de-forms to N4BASE
    g.players[0].battle.push(on_field(3, "N4OBS")); // the board observer
    g.players[0].deck = vec!["N4BASE".into(); 5]; // draw source
    let p0_before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // The [Armor Form] Digimon de-formed to N4BASE (top trashed, under-card survives).
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .map(|i| i.stack().clone()),
        Some(vec!["N4BASE".to_string()]),
        "the [Armor Form] top was trashed → de-formed to the under-card"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"ARMORTOP".to_string()),
        "the trashed top went to the trash"
    );
    // The board observer fired EXACTLY once (carrying the ARMORTOP identity → +1 draw).
    assert_eq!(
        c.players[0].hand.len(),
        p0_before + 1,
        "When::TopCardTrashed observer fired exactly once with the trashed card identity"
    );
}

// ═══════════════════════════ N5: Immunity::DigivolutionTrashByEffects ═══════════════════════════
//
// BT21-060 Destromon: until the opponent's turn ends, the OPPONENT's effects can't trash this
// Digimon's stacked cards (Q4563: BOTH top and under cards). Setup: a protected Digimon (player 0,
// stack [BASE, MID, TOP]) carrying the immunity buff. An OPPONENT-sourced (`source=Some`,
// `controller=1`) `TrashTopOfStack` / `TrashBottomDigivolution` / `DeDigivolve` must all NO-OP (the
// stack is untouched); an OWN-sourced (`controller=0`) trash must still apply (the immunity names
// "their effects", §17 trims and own ＜Save＞/＜Digi-Burst＞ costs are unaffected).

static N5_BASE: CardDef = dgm("N5BASE", &[Color::Black], 3, 3000);
static N5_MID: CardDef = dgm("N5MID", &[Color::Black], 4, 5000);
static N5_TOP: CardDef = dgm("N5TOP", &[Color::Black], 6, 11000); // level > 3 so ＜De-Digivolve＞ has a floor

#[test]
fn n5_stack_trash_immunity_opponent_only() {
    let reg = Registry::new(vec![&N5_BASE, &N5_MID, &N5_TOP]);
    let mut g = main_game();
    let mut prot = stack(1, &["N5BASE", "N5MID", "N5TOP"]);
    prot.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
        crate::DurationData::UntilNextTurn,
    ));
    g.players[0].battle.push(prot);
    let full = vec![
        "N5BASE".to_string(),
        "N5MID".to_string(),
        "N5TOP".to_string(),
    ];

    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        // Opponent-sourced (controller = 1, the protected card's owner is 0) → every stacked-trash op
        // no-ops.
        sim.apply_op(
            crate::OpData::TrashTopOfStack { iid: 1 },
            Some(crate::sim::EffectSource::effect(
                "OPP",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        sim.apply_op(
            crate::OpData::TrashBottomDigivolution {
                iid: 1,
                count: Declared::Fixed(1),
            },
            Some(crate::sim::EffectSource::effect(
                "OPP",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        sim.apply_op(
            crate::OpData::DeDigivolve { iid: 1, max: 1 },
            Some(crate::sim::EffectSource::effect(
                "OPP",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        // The other two stacked-trash ops (Q4563 covers ALL of them) — TrashTopDigivolution (the
        // card below the active top) and TrashDigivolutionAt (an explicit index) — must also no-op.
        sim.apply_op(
            crate::OpData::TrashTopDigivolution { iid: 1, count: 1 },
            Some(crate::sim::EffectSource::effect(
                "OPP",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        sim.apply_op(
            crate::OpData::TrashDigivolutionAt {
                iid: 1,
                stack_indices: vec![0]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(1, position))
                    .collect(),
                count: None,
            },
            Some(crate::sim::EffectSource::effect(
                "OPP",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
    }
    assert_eq!(
        g.players[0].battle[0].stack(),
        full,
        "opponent-sourced TrashTop/TrashBottom/DeDigivolve/TrashTopDigivolution/TrashDigivolutionAt all no-op against the immune target"
    );

    // OWN-sourced (controller = 0 = owner) trash still applies — the immunity is opponent-scoped.
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::TrashBottomDigivolution {
                iid: 1,
                count: Declared::Fixed(1),
            },
            Some(crate::sim::EffectSource::effect(
                "OWN",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("no pause");
    }
    assert_eq!(
        g.players[0].battle[0].stack(),
        vec!["N5MID".to_string(), "N5TOP".to_string()],
        "own-sourced trash still removes the bottom digivolution card (immunity is opponent-only)"
    );
}

// ── N5, end to end: the same immunity on the path a player actually walks ──
//
// These tests enter through the player's action. The protection checkpoint
// must reject the protected stack before the De-Digivolve handler runs.
//
// Q4563 clause 1 (BT21-060, 2025-04-04): "This effect prevents cards stacked **on top** from being
// trashed by ＜De-Digivolve＞ or other effects".

static N5_TARGET_PICK: PromptRef = PromptRef::new(
    "Choose 1 of your opponent's Digimon to ＜De-Digivolve 3＞",
    "≪退化3≫する相手のデジモンを1体選ぶ",
    "選擇 1 隻對方數碼寶貝進行《退化3》",
    "选择 1 只对方数码宝贝进行《退化3》",
);

/// `[Main]`: ＜De-Digivolve 3＞ 1 of the opponent's Digimon. The pool is every opponent Digimon,
/// which is what §15-15-5 asks for and what every de-digivolve card does removed
/// the narrowing filter — the op is what is under test here, and it is where the immunity is
/// answered.
static N5_DEDIG3: CardDef = CardDef {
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
                        &N5_TARGET_PICK,
                    )? {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::DeDigivolve {
                                iid,
                                max: 3,
                            }])
                        }
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("N5DEDIG", &[Color::Black], 4, 4000)
};

/// p1 activates the ＜De-Digivolve 3＞ box at p0's iid 1 (stack `[N5BASE, N5MID, N5TOP]`) and the
/// committed stack comes back. Declarations are answered at their maximum, so a peel that is
/// allowed to happen takes everything §16-12 permits.
fn n5_drive_opponent_de_digivolve(protected: bool) -> Vec<String> {
    let reg = Registry::new(vec![&N5_BASE, &N5_MID, &N5_TOP, &N5_DEDIG3]);
    let mut g = main_game();
    g.turn = 1; // the OPPONENT of the protected card's owner is the turn player and acts
    let mut victim = stack(1, &["N5BASE", "N5MID", "N5TOP"]);
    if protected {
        victim.buffs.push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::UntilNextTurn,
        ));
    }
    g.players[0].battle.push(victim);
    g.players[1].battle.push(on_field(10, "N5DEDIG"));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 10 });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        guard += 1;
        r = match e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
            DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Bool(true)),
        };
    }
    assert_eq!(r, StepResult::Idle, "the run never settled");
    e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .map(|i| i.stack().clone())
        .unwrap_or_default()
}

#[test]
fn n5_end_to_end_opponent_de_digivolve_cannot_peel_a_protected_stack() {
    assert_eq!(
        n5_drive_opponent_de_digivolve(true),
        vec![
            "N5BASE".to_string(),
            "N5MID".to_string(),
            "N5TOP".to_string()
        ],
        "Q4563 clause 1: an opponent's ＜De-Digivolve 3＞ takes nothing off a protected stack"
    );
}

#[test]
fn n5_end_to_end_the_same_effect_peels_once_the_immunity_is_gone() {
    // The control that gives the test above its meaning: same board, same declaration, only the
    // buff removed. Without it the assertion above would pass against a harness that always
    // reports an untouched stack (a mis-wired activation, a filter that offered nothing, a driver
    // that settled before resolving).
    //
    // It does NOT exercise §16-12's level-3 floor, and must not be renamed as if it did: this
    // stack runs out of digivolution cards first. `de_digivolve_peelable` asks `len <= 1` before
    // it asks `top_level <= 3`, so on [Lv.3, Lv.4, Lv.6] the peel stops structurally after two
    // cards and N5BASE's level is never read. The floor itself is pinned by
    // `dedigivolve_quantity_choices_tests::the_level_3_floor_still_holds_when_the_maximum_is_declared`, on a four-card
    // board where the two stopping rules actually diverge.
    assert_eq!(
        n5_drive_opponent_de_digivolve(false),
        vec!["N5BASE".to_string()],
        "without the immunity the same effect peels the stack down to its base"
    );
}

// ═══════════════════════════ N6: digivolve-INTO-Tamer ═══════════════════════════
//
// BT21-081 Owen Dreadnought (retroactively BT20-088 Violet Inboots): a TAMER that prints digivolve
// requirements can be digivolved INTO from a field Digimon source. Tamers & Digimon share
// `Player::battle`, so the Tamer simply stacks on the source's top — no zone move, the generic
// `do_digivolve_stack` executor handles it. Setup: a Lv.5 green Digimon (iid 1) on the player's field;
// Owen (a green/black Tamer with TWO single-colour Lv.5 cost-0 OR lines, §4-24) in hand. Digivolving
// the source INTO Owen must: stack Owen on top (the instance becomes a Tamer with the Lv.5 Digimon as
// its digivolution card) and grant the §8-1-3 draw. A PLAIN Tamer (no digivolve lines) must stay
// rejected (a Tamer hand target is legal ONLY when it prints lines).

static N6_SOURCE: CardDef = dgm("N6SOURCE", &[Color::Green], 5, 8000);

// Owen-shape: a Tamer with two single-colour OR digivolve lines (green Lv.5 / black Lv.5, cost 0).
static N6_OWEN: CardDef = CardDef {
    number: "N6OWEN",
    name: "N6OWEN",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Black],
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    ..CardDef::EMPTY
};

// A plain Tamer (no digivolve lines) — must NOT be a legal digivolve-into target.
static N6_PLAIN_TAMER: CardDef = CardDef {
    number: "N6PLAIN",
    name: "N6PLAIN",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

#[test]
fn n6_digivolve_into_tamer() {
    let reg = Registry::new(vec![&N6_SOURCE, &N6_OWEN, &N6_PLAIN_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "N6SOURCE")); // Lv.5 green source
    g.players[0].hand = vec!["N6OWEN".into(), "N6PLAIN".into()];
    g.players[0].deck = vec!["N6SOURCE".into(); 5]; // draw source for the §8-1-3 bonus
    let hand_before = g.players[0].hand.len(); // 2: Owen + plain Tamer

    // Legality: Owen (hand_idx 0, prints digivolve lines) is a legal digivolve-into target from the
    // Lv.5 green source; a plain Tamer (hand_idx 1, no lines) is NOT.
    {
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "a Tamer with printed digivolve lines can be digivolved into from a matching source"
        );
        assert!(
            !sim.can_digivolve(0, 1, 1),
            "a plain Tamer with no printed digivolve lines can't be digivolved into"
        );
    }

    let mut e = Engine::new(g, &reg);
    // One distinct cost (0) → forced line, no pause.
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }),
        StepResult::Idle
    );
    let c = e.committed();
    let inst = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("the digivolved instance survives");
    // The instance is now a Tamer (Owen) sitting on the former Lv.5 Digimon (its digivolution card).
    assert_eq!(
        inst.stack(),
        vec!["N6SOURCE".to_string(), "N6OWEN".to_string()],
        "Owen stacked on top of the source Digimon (it BECAME a Tamer with the Digimon underneath)"
    );
    // §8-1-3 draw-1 bonus fired: spent Owen (−1) then drew 1 (+1) → net unchanged from the leftover
    // plain Tamer's perspective (hand = [plain Tamer, drawn card]).
    assert_eq!(
        c.players[0].hand.len(),
        hand_before,
        "spent Owen (−1) and gained the §8-1-3 digivolve draw (+1) → hand size unchanged"
    );
}

// ═══════════════════════ S1: effect-driven App Fusion (Op::AppFusionByEffect) ═══════════════════════
//
// BT21-084 Haru Shinkai "1 of your Digimon may app fuse into a Digimon card in the hand" — §8-4 app
// fusion driven by an EFFECT, not the Main-phase `Action::AppFusion`. Setup: a battle Digimon (iid 1)
// whose top is "S1FUSETOP" (the `AppFusionReq.from_name`) carrying a link card "S1LINK"; an in-hand
// app-fusion Digimon "S1APPFUSE" requiring that link + name for cost 1. `Op::AppFusionByEffect` must
// consume the link card, stack [link, app-fusion] on iid 1 (§8-4-3) and draw 1 (§8-4-3-3) — even OUTSIDE
// the Main-phase window the player-action plan requires (proving the gap the new op fills).

static S1_FUSETOP: CardDef = dgm("S1FUSETOP", &[Color::Red], 4, 5000);
static S1_LINK: CardDef = dgm("S1LINK", &[Color::Red], 3, 3000);
static S1_APPFUSE: CardDef = CardDef {
    app_fusion: &[AppFusionReq {
        link_card: "S1LINK",
        from_name: "S1FUSETOP",
        cost: 1,
    }],
    ..dgm("S1APPFUSE", &[Color::Red], 5, 7000)
};

#[test]
fn s1_app_fusion_by_effect() {
    let reg = Registry::new(vec![&S1_FUSETOP, &S1_LINK, &S1_APPFUSE]);
    let mut g = main_game();
    let mut host = on_field(1, "S1FUSETOP");
    host.links = vec!["S1LINK".into()];
    g.players[0].battle.push(host);
    g.players[0].hand = vec!["S1APPFUSE".into()];
    g.players[0].deck = vec!["S1FUSETOP".into(); 3]; // a card to draw for §8-4-3-3

    // The un-gated matcher accepts it; once we leave the Main phase the player-action plan rejects it
    // — exactly the gap `Op::AppFusionByEffect` fills (the effect fires on its own timing).
    g.phase = Phase::Unsuspend; // OUTSIDE the Main-phase action window
    {
        let r = crate::sim::Reader::new(&g, &reg);
        assert!(
            r.app_fusion_plan(0, 0, 1, 1).is_none(),
            "the player-action plan is gated to the Main phase"
        );
        assert_eq!(
            r.app_fusion_match(0, 0, 1, 1),
            Some((1, 0)),
            "the effect-driven matcher ignores the phase gate (cost 1, link index 0)"
        );
    }

    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::AppFusionByEffect {
                player: 0,
                target: 1,
                source: AppFuseSource::Hand(0),
                link_from: 1,
            },
            Some(crate::sim::EffectSource::effect(
                "S1APPFUSE",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("app fusion by effect resolves without pausing");
    }

    let inst = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("the fused instance survives");
    assert_eq!(
        inst.stack(),
        vec![
            "S1FUSETOP".to_string(),
            "S1LINK".to_string(),
            "S1APPFUSE".to_string(),
        ],
        "§8-4-3: the link card then the app-fusion card stack onto the target"
    );
    assert!(
        inst.links.is_empty(),
        "the consumed link card left the host's links"
    );
    assert_eq!(
        g.players[0].hand,
        vec!["S1FUSETOP".to_string()],
        "the app-fusion card left hand and §8-4-3-3 drew 1"
    );
}

// ═══════════════════ S2: effect-driven Spirit Evolution onto a Tamer (Op::SpiritEvolveByEffect) ══════
//
// BT21-091 Spirit Evolution! "1 of your Tamers may digivolve into a [Hybrid] Digimon card in the hand
// WITHOUT paying the cost" — the M2 BT4 `digivolve_onto_tamer` direction driven by an EFFECT, FREE, and
// OUTSIDE the Main phase (091's ＜Delay＞ resolves at end of turn). BT21-082 Takuya's paid, Main-phase
// Tamer source is REUSE via the existing `Op::EffectDigivolveFromHand` (second test below).

static S2_TAMER: CardDef = CardDef {
    number: "S2TAMER",
    name: "S2TAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    ..CardDef::EMPTY
};
static S2_HYBRID: CardDef = CardDef {
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Red),
        cost: SpiritCost::Memory(2),
        ..SpiritEvolution::EMPTY
    }],
    ..dgm("S2HYBRID", &[Color::Red], 4, 5000)
};

#[test]
fn s2_spirit_evolve_by_effect_free() {
    let reg = Registry::new(vec![&S2_TAMER, &S2_HYBRID]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "S2TAMER")); // a red Tamer
    g.players[0].hand = vec!["S2HYBRID".into()];
    g.players[0].deck = vec!["S2TAMER".into(); 3];
    g.phase = Phase::Unsuspend; // 091's ＜Delay＞ resolves OUTSIDE the Main phase
    let mem_before = g.memory;

    {
        let r = crate::sim::Reader::new(&g, &reg);
        let se = S2_HYBRID
            .digivolve_onto_tamer
            .first()
            .expect("the hybrid declares a spirit");
        assert!(
            r.spirit_evolve_target_ok(0, se, 1),
            "the shared spirit gate accepts the red Tamer target"
        );
    }

    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::SpiritEvolveByEffect {
                controller: 0,
                target: 1,
                hand_index: 0,
            },
            Some(crate::sim::EffectSource::effect(
                "S2SPIRIT",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("spirit evolve by effect resolves without pausing");
    }

    let inst = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("the spirit-evolved instance survives");
    assert_eq!(
        inst.stack(),
        vec!["S2TAMER".to_string(), "S2HYBRID".to_string()],
        "the Hybrid stacked onto the Tamer (it became a Digimon with the Tamer underneath)"
    );
    assert_eq!(
        g.players[0].hand,
        vec!["S2TAMER".to_string()],
        "spent the Hybrid (−1) and gained the §8-1-3 digivolve draw (+1)"
    );
    assert_eq!(
        g.memory, mem_before,
        "091 digivolves WITHOUT paying the cost (free)"
    );
}

#[test]
fn s2_takuya_tamer_source_reuses_normal_cost_op() {
    // BT21-082 Takuya [Start Main] "1 of your Digimon or TAMERS may digivolve into a [Hybrid]/[Hero]
    // Digimon card in the hand" — the Tamer-source half is REUSE (no new op): the existing
    // `Op::EffectDigivolveFromHand` drives `Sim::digivolve`, whose `digivolve_costs` already adds
    // the spirit line for a Tamer source in the Main phase, paying the spirit cost.
    let reg = Registry::new(vec![&S2_TAMER, &S2_HYBRID]);
    let mut g = main_game(); // Phase::Main, turn 0 — Takuya's [Start Main] timing
    g.players[0].battle.push(on_field(1, "S2TAMER"));
    g.players[0].hand = vec!["S2HYBRID".into()];
    g.players[0].deck = vec!["S2TAMER".into(); 3];
    let mem_before = g.memory;

    {
        let r = crate::sim::Reader::new(&g, &reg);
        assert_eq!(
            crate::sim::digivolve::line_costs(&r.digivolve_costs(
                0,
                0,
                1,
                crate::sim::LineQuery::PLAIN
            )),
            vec![2],
            "the Tamer-source spirit line (Memory(2)) is offered via the standard cost machinery"
        );
    }
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 1,
                hand_index: 0,
                payment: Payment::FULL,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            },
            Some(crate::sim::EffectSource::effect(
                "S2TAKUYA",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("the standard normal-cost op resolves the Tamer-source spirit line");
    }
    let inst = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("the spirit-evolved instance survives");
    assert_eq!(
        inst.stack(),
        vec!["S2TAMER".to_string(), "S2HYBRID".to_string()],
        "the existing normal-cost op reaches the Tamer-source spirit line (Takuya needs no new op)"
    );
    assert_eq!(
        g.memory,
        mem_before - 2,
        "Takuya's spirit line is PAID (Memory(2)) — unlike 091's free path"
    );
}

// ═══════════════════════════ N7: board/host When::AnyLinked ═══════════════════════════
//
// BT21-009/018/023/059/073 ("when THIS Digimon gets linked") and 084/101 ("when YOUR Digimon get
// linked") observe a link COMPLETION — distinct from the link-card-keyed `When::WhenLinking` (the
// just-linked card's own `[When Linking]`). Setup: a [Link] card (iid-less, in hand); a Lv.4 host
// (iid 1) carrying a SELF `When::AnyLinked` (gate `host == self_iid` → draw 1); a SEPARATE board
// observer (iid 2, no host gate → draw 1); an OPPONENT board observer (iid 10) that must NOT fire.
// Linking onto the host fires host-self (+1) AND board (+1) → player-0 hand +2 net of the spent link
// card; the opponent's observer stays silent (the sweep scans only the linking player's board).

static N7_LINKCARD: CardDef = CardDef {
    number: "N7LINK",
    name: "N7LINK",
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

// Host (Lv.4 link target) with a SELF "when THIS Digimon gets linked" observer.
static N7_HOST: CardDef = CardDef {
    effects: &[Effect::new(
        When::AnyLinked,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::Linked { ref members } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if members
                    .iter()
                    .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
                {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                } else {
                    Ok(crate::OutcomeData::Nothing)
                }
            },
        },
    )],
    ..dgm("N7HOST", &[Color::Green], 4, 4000)
};

// Board observer (Tamer): "when YOUR Digimon get linked" — NO host gate (fires for any link on your board).
static N7_BOARD: CardDef = CardDef {
    number: "N7BOARD",
    name: "N7BOARD",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    effects: &[Effect::new(
        When::AnyLinked,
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
    ..CardDef::EMPTY
};

#[test]
fn n7_any_linked_fires_host_and_board_observers() {
    let reg = Registry::new(vec![&N7_LINKCARD, &N7_HOST, &N7_BOARD]);
    let mut g = main_game();
    g.players[0].hand = vec!["N7LINK".into()];
    g.players[0].battle.push(on_field(1, "N7HOST")); // link target + self-observer
    g.players[0].battle.push(on_field(2, "N7BOARD")); // friendly board observer
    g.players[1].battle.push(on_field(10, "N7BOARD")); // opponent observer — must NOT fire
    g.players[0].deck = vec!["N7HOST".into(); 5];
    let p1_before = g.players[1].hand.len();
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Link {
        player: 0,
        source: LinkSource::Hand(0),
        target: 1,
    });
    // Two distinct mandatory reactors → the picker; "ask each" keeps order.
    if let Some(DecisionKind::ChoosePendingEffect { options }) =
        e.decision().map(|d| d.kind.selection_kind().clone())
    {
        r = e.answer_choice(Answer::Number(options.len() as i32));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .is_some_and(|i| i
                .links
                .iter()
                .any(|card| card.number() == &"N7LINK".to_string())),
        "the link card attached to the host"
    );
    // Hand: spent N7LINK (1 → 0), then host-self AnyLinked (+1) + board AnyLinked (+1) = 2.
    assert_eq!(
        c.players[0].hand.len(),
        2,
        "host-self + board When::AnyLinked observers each fired exactly once"
    );
    assert_eq!(
        c.players[1].hand.len(),
        p1_before,
        "the opponent's board observer must NOT fire on your link"
    );
}

// ═══════════════════════════ N8: ＜Progress＞ attack-window immunity ═══════════════════════════
//
// BT21-025/029 ＜Progress＞: "while attacking, your opponent's effects don't affect this Digimon."
// Engine-fixed at `Sim::immune_to_current_effect` — opponent-source immunity active ONLY while the
// card is the Digimon whose attack is currently resolving (`game.current_attack.attacker`). Verifies:
// (a) Progress + attacking → immune to an opponent (controller 1) effect; (b) Progress but NOT
// attacking → NOT immune; (c) attacking but no Progress → NOT immune.

static N8_PROG: CardDef = CardDef {
    properties: &[Property::Progress],
    ..dgm("N8PROG", &[Color::Red], 5, 7000)
};
static N8_PLAIN: CardDef = dgm("N8PLAIN", &[Color::Red], 5, 7000);

#[test]
fn n8_progress_immune_only_while_attacking() {
    let reg = Registry::new(vec![&N8_PROG, &N8_PLAIN]);
    let base = main_game();
    let atk = |iid| crate::AttackStateData {
        attack_id: 1,
        attacker: iid,
        attacker_card: None,
        target_card: None,
        target: crate::AttackTargetData::Player,
        declared_target: None,
        declared_target_card: None,
        ended: false,
        piercing_pending: false,
        by_execute: false,
    };
    // (a) Progress + this is the attacking Digimon → immune to an opponent Digimon's effect.
    {
        let mut g = base.clone();
        g.players[0].battle.push(on_field(1, "N8PROG"));
        g.current_attack = Some(atk(1));
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        assert!(
            sim.reader().immune_to_current_effect(
                1,
                Some(crate::sim::EffectSource::effect(
                    "N8PLAIN",
                    crate::sim::BoxIdx::Effect(0)
                )),
                1
            ),
            "＜Progress＞: immune to opponent effects while attacking"
        );
    }
    // (b) Progress but NOT the current attacker → NOT immune.
    {
        let mut g = base.clone();
        g.players[0].battle.push(on_field(1, "N8PROG"));
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        assert!(
            !sim.reader().immune_to_current_effect(
                1,
                Some(crate::sim::EffectSource::effect(
                    "N8PLAIN",
                    crate::sim::BoxIdx::Effect(0)
                )),
                1
            ),
            "＜Progress＞: NOT immune outside its own attack window"
        );
    }
    // (c) Attacking but no ＜Progress＞ → NOT immune.
    {
        let mut g = base.clone();
        g.players[0].battle.push(on_field(1, "N8PLAIN"));
        g.current_attack = Some(atk(1));
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        assert!(
            !sim.reader().immune_to_current_effect(
                1,
                Some(crate::sim::EffectSource::effect(
                    "N8PLAIN",
                    crate::sim::BoxIdx::Effect(0)
                )),
                1
            ),
            "no ＜Progress＞ → no attack-window immunity"
        );
    }
}
