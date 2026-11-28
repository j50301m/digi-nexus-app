//! (AD1) — engine-mechanism tests. Each drives the REAL engine path and FAILS if the
//! mechanism is reverted (no fixture masks the logic):
//!   NEW-1 `When::AnyCardPlayedOrAnyDigivolved` (AD1-001/010): the triple union Digimon-played ∪
//!         Tamer-played ∪ any-digivolved — a Tamer play, a Digimon play AND a digivolve each fire
//!         the same box, and the `run` reads the subject `iid` off the carried event.
//!   NEW-2 `When::WhenTamerPlayedOrSuspended` (AD1-016): the Tamer-played / suspended dual-event
//!         box — both halves fire the same effect, ONE §15-14-1 OPT key across both.
//!   NEW-3 `CardDef::dna_card_reqs` (AD1-025 Omnimon): per-side "w/[X] in name" DNA source
//!         requirements, index-aligned with `dna`, swapping with the §8-2-2 either-order trial.
//!   NEW-4 granted ＜Partition＞ visibility (AD1-011): `partition_reaction` folds printed icons ∪
//!         `Modifier::Keyword(Property::Partition)` grants and polls EACH spec-set independently.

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
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].deck = vec!["S7FILL".into(); 6];
    g
}

static FILL: CardDef = dgm("S7FILL", &[Color::Red], 2, 1000);
static BASE: CardDef = dgm("S7BASE", &[Color::Red], 3, 3000);
static UP: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("S7UP", &[Color::Red], 4, 4000)
};
static TAMER: CardDef = CardDef {
    number: "S7TAMER",
    name: "Testtamer",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

// ═══════════ NEW-1 — `When::AnyCardPlayedOrAnyDigivolved` (AD1-001/010 triple union) ═══════════

// The AD1-001 shape: [All Turns] a board box reacting to Digimon plays, TAMER plays AND
// digivolves. The draw is the trigger canary; the `run` must be able to read WHICH instance was
// played/digivolved off the carried event (the BT25-077 discipline).
static TRIPLE: CardDef = CardDef {
    effects: &[Effect::new(
        When::AnyCardPlayedOrAnyDigivolved,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if ctx.event.plays().is_empty()
                    && !matches!(ctx.event, crate::LiveEvent::Digivolved { .. })
                {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S7TRIPLE", &[Color::Red], 5, 7000)
};

fn new1_reg() -> Registry {
    Registry::new(vec![&FILL, &BASE, &UP, &TAMER, &TRIPLE])
}

// The NEW bit vs `AnyPlayedOrAnyDigivolved`: a TAMER play fires the box (`Event::TamerPlayed`
// never reaches the Digimon-gated `Event::AnyPlayed` family). Revert the `responds_to`
// `WhenTamerPlayed` arm → no draw.
#[test]
fn new1_tamer_play_fires_the_triple_box() {
    let reg = new1_reg();
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["S7TRIPLE"], false));
    g.players[0].hand = vec!["S7TAMER".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(c.players[0].battle.len(), 2, "the Tamer was played");
    assert_eq!(c.players[0].hand.len(), 1, "the Tamer play drew 1");
    assert_eq!(c.players[0].deck.len(), 5);
}

// The Digimon-play half rides the `Event::AnyPlayed` broadcast. Revert the `responds_to`
// `WhenPlayed` arm → no draw.
#[test]
fn new1_digimon_play_fires_the_triple_box() {
    let reg = new1_reg();
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["S7TRIPLE"], false));
    g.players[0].hand = vec!["S7BASE".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(c.players[0].hand.len(), 1, "the Digimon play drew 1");
    assert_eq!(c.players[0].deck.len(), 5);
}

// The digivolve half rides the `emit_digivolved` both-boards sweep (the box sits on a BYSTANDER,
// not the digivolving instance). Revert the sweep's exact-`When` scan → only the §8-1-3 bonus draw.
#[test]
fn new1_digivolve_fires_the_triple_box() {
    let reg = new1_reg();
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["S7TRIPLE"], false));
    g.players[0].battle.push(stack(2, &["S7BASE"], false));
    g.players[0].hand = vec!["S7UP".into()];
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
    // hand: 1 − 1 (S7UP used) + 1 (§8-1-3 bonus) + 1 (the triple-box draw) = 2.
    assert_eq!(
        c.players[0].hand.len(),
        2,
        "bonus draw + the triple-box digivolve-half draw"
    );
    assert_eq!(c.players[0].deck.len(), 4);
}

// ═══════════ NEW-2 — `When::WhenTamerPlayedOrSuspended` (AD1-016 dual union) ═══════════

// The AD1-016 shape: [All Turns][Once Per Turn] a board box reacting to the controller's Tamer
// plays AND suspends. The draw is the canary; the run scopes "your" via the carried event.
static MARC: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenTamerPlayedOrSuspended,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let fire = match ctx.event {
                    crate::LiveEvent::CardsPlayed { .. } => ctx
                        .event
                        .tamer_plays()
                        .any(|play| play.player == ctx.controller),
                    crate::LiveEvent::Suspended { ref members } => {
                        members.iter().any(|m| m.owner == ctx.controller)
                    }
                    _ => false,
                };
                if !fire {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S7MARC", &[Color::Red], 4, 5000)
};
// [Main]: suspend every OWN battle instance (Digimon + Tamers).
static SUSOWN: CardDef = CardDef {
    number: "S7SUSOWN",
    name: "Suspendertamer",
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
                let ops = ctx
                    .game
                    .battle(ctx.controller)
                    .map(|i| crate::OpData::Suspend { iid: i.iid() })
                    .collect();
                Ok(crate::OutcomeData::Sequence(ops))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn new2_reg() -> Registry {
    Registry::new(vec![&FILL, &TAMER, &MARC, &SUSOWN])
}

// The Tamer-play half rides the `Event::TamerPlayed` broadcast. Revert the `responds_to`
// `WhenTamerPlayed` arm → no draw.
#[test]
fn new2_tamer_play_fires_the_dual_box() {
    let reg = new2_reg();
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["S7MARC"], false));
    g.players[0].hand = vec!["S7TAMER".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(c.players[0].hand.len(), 1, "the Tamer-play half drew 1");
    assert_eq!(c.players[0].deck.len(), 5);
}

// The suspend half rides the `Event::Suspended` broadcast (`Sim::suspend` emits it for every
// battle-area instance incl. Tamers). Revert the `responds_to` `WhenSuspended` arm → no draw.
#[test]
fn new2_suspend_fires_the_dual_box() {
    let reg = new2_reg();
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["S7MARC"], false));
    g.players[0].battle.push(stack(2, &["S7SUSOWN"], false));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].battle[0].suspended, "the board suspended");
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the suspend half fired exactly once ([Once Per Turn] collapses the batch)"
    );
    assert_eq!(c.players[0].deck.len(), 5);
}

// §15-14-1: ONE box = ONE OPT key across BOTH halves — a Tamer play burning the key means the
// same-turn suspend must not fire it again. Splitting it into two effects would draw 2.
#[test]
fn new2_opt_spans_both_halves() {
    let reg = new2_reg();
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["S7MARC"], false));
    g.players[0].battle.push(stack(2, &["S7SUSOWN"], false));
    g.players[0].hand = vec!["S7TAMER".into()];
    let mut e = Engine::new(g, &reg);
    // Play the Tamer → the play half fires (draw 1, OPT burned).
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].hand.len(), 1);
    // Suspend the board the same turn → the suspend half matches but the OPT key is spent.
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    assert!(c.players[0].battle[0].suspended, "the board suspended");
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "one §15-14-1 key across both halves — no second draw"
    );
    assert_eq!(c.players[0].deck.len(), 5);
}

// ═══════════ NEW-3 — `CardDef::dna_card_reqs` (AD1-025 name-keyed DNA sources) ═══════════

// The AD1-025 Omnimon shape: "[DNA Digivolve] Lv.6 w/[Greymon] in name + Lv.6 w/[Garurumon] in
// name: Cost 0" — a plain Lv6+Lv6 `DnaReq` line plus the index-aligned name pair.
static DNA_OMNI: CardDef = CardDef {
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        cost: 0,
    }],
    dna_card_reqs: &[[
        Some(DnaCardReq::Contains("グレイモン")),
        Some(DnaCardReq::Contains("ガルルモン")),
    ]],
    ..dgm("S7OMNI", &[Color::Red, Color::Blue], 7, 15000)
};
static SRC_GREY: CardDef = CardDef {
    name: "TestWarグレイモン",
    ..dgm("S7GREY", &[Color::Red], 6, 11000)
};
static SRC_GARU: CardDef = CardDef {
    name: "TestMetalガルルモン",
    ..dgm("S7GARU", &[Color::Blue], 6, 11000)
};
// A Lv6 whose name matches NEITHER side — the colour/level line alone must not admit it.
static SRC_WRONG: CardDef = CardDef {
    name: "Testクワガーモン",
    ..dgm("S7WRONG", &[Color::Green], 6, 11000)
};

#[test]
fn new3_dna_card_reqs_gate_and_swap_with_the_order_trial() {
    let reg = Registry::new(vec![&DNA_OMNI, &SRC_GREY, &SRC_GARU, &SRC_WRONG]);
    let mut game = main_game();
    game.players[0].hand = vec!["S7OMNI".into()];
    for (iid, card) in [(1, "S7GREY"), (2, "S7GARU"), (3, "S7WRONG"), (4, "S7GREY")] {
        game.players[0].battle.push(stack(iid, &[card], false));
    }
    let sim = crate::sim::Sim::new(&mut game, &reg, &[]);
    let reader = sim.reader();
    assert_eq!(reader.dna_cost_core(0, 0, [1, 2]), Some(0));
    assert_eq!(reader.dna_cost_core(0, 0, [2, 1]), Some(0));
    assert_eq!(reader.dna_cost_core(0, 0, [1, 3]), None);
    assert_eq!(reader.dna_cost_core(0, 0, [1, 4]), None);
    assert!(
        reader
            .mixed_dna_requirement(
                0,
                &DNA_OMNI,
                [
                    crate::DnaSourceData::Field(1),
                    crate::DnaSourceData::Field(2)
                ],
                super::DnaMethod::Ordinary,
                Some(1)
            )
            .is_none(),
        "out-of-range requirement indices fail closed"
    );
}

// The real player-facing path (`Sim::dna_cost` → `dna_cost_core`) sees the name gate too.
#[test]
fn new3_dna_cost_respects_dna_card_reqs() {
    let reg = Registry::new(vec![&DNA_OMNI, &SRC_GREY, &SRC_GARU, &SRC_WRONG]);
    let mut g = main_game();
    g.players[0].hand = vec!["S7OMNI".into()];
    g.players[0].battle.push(stack(1, &["S7GREY"], false));
    g.players[0].battle.push(stack(2, &["S7GARU"], false));
    g.players[0].battle.push(stack(3, &["S7WRONG"], false));
    let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    assert_eq!(
        sim.reader().dna_cost(0, 0, [1, 2]),
        Some(0),
        "a [Greymon]+[Garurumon] pair fills the named Lv6+Lv6 line"
    );
    assert_eq!(
        sim.reader().dna_cost(0, 0, [2, 1]),
        Some(0),
        "the swapped source order is accepted (§8-2-2 either-side, names swap with it)"
    );
    assert_eq!(
        sim.reader().dna_cost(0, 0, [1, 3]),
        None,
        "a wrong-named Lv6 does not satisfy the [Garurumon] name side"
    );
}

// ═══════════ NEW-4 — granted ＜Partition＞ visibility (AD1-011) ═══════════

static P_BLU4: CardDef = dgm("S7PBLU4", &[Color::Blue], 4, 4000);
static P_GRN4: CardDef = dgm("S7PGRN4", &[Color::Green], 4, 4000);
static PART_SPECS: [PartitionSpec; 2] = [
    PartitionSpec {
        colors: &[Color::Blue],
        level: Some(4),
        name: None,
    },
    PartitionSpec {
        colors: &[Color::Green],
        level: Some(4),
        name: None,
    },
];
// The AD1-011 shape: an UNDER-card whose inherited persistent grants its HOST
// ＜Partition (blue Lv.4 & green Lv.4)＞ — the host prints NO Partition icon of its own.
static P_GRANTER: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Keyword(Property::Partition {
                specs: &PART_SPECS,
            })]
        }),
    }],
    ..dgm("S7PGRANT", &[Color::Blue, Color::Green], 5, 8000)
};
static P_HOST: CardDef = dgm("S7PHOST", &[Color::Blue], 6, 11000);
// TWO printed ＜Partition＞ icons (the ＜Decode＞ multi-icon convention) — each spec-set is one icon.
static P_TWO_ICONS: CardDef = CardDef {
    properties: &[
        Property::Partition {
            specs: &[PartitionSpec {
                colors: &[Color::Blue],
                level: Some(4),
                name: None,
            }],
        },
        Property::Partition {
            specs: &[PartitionSpec {
                colors: &[Color::Green],
                level: Some(4),
                name: None,
            }],
        },
    ],
    ..dgm("S7PTWO", &[Color::Blue, Color::Green], 6, 11000)
};

// A ＜Partition＞ that exists ONLY as an inherited grant still offers the §16-29 play on a
// non-battle, non-own-effect leave. Revert the `collect_modifiers` fold → nothing is played.
#[test]
fn new4_inherited_granted_partition_offers_the_play() {
    let reg = Registry::new(vec![&P_BLU4, &P_GRN4, &P_GRANTER, &P_HOST]);
    let mut g = main_game();
    g.players[0].battle.push(stack(
        1,
        &["S7PBLU4", "S7PGRN4", "S7PGRANT", "S7PHOST"],
        false,
    ));
    let answers = [Answer::Indices(vec![0, 1])]; // accept the all-or-nothing ＜Partition＞ play
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "the host still leaves (§16-29 is non-preventing)"
    );
    let names: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert_eq!(
        g.players[0].battle.len(),
        2,
        "both specified under-cards were played for free, got {names:?}"
    );
    assert!(names.contains(&"S7PBLU4") && names.contains(&"S7PGRN4"));
}

// A card carrying TWO ＜Partition＞ icons polls EACH spec-set independently (its own yes/no).
// Revert to the old first-icon `find_map` read → only the blue set is offered.
#[test]
fn new4_two_partition_icons_are_both_polled() {
    let reg = Registry::new(vec![&P_BLU4, &P_GRN4, &P_TWO_ICONS]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["S7PBLU4", "S7PGRN4", "S7PTWO"], false));
    let answers = [
        Answer::Number(0),
        Answer::Indices(vec![0]),
        Answer::Indices(vec![0]),
    ]; // One concrete selection per icon.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    let names: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert_eq!(
        g.players[0].battle.len(),
        2,
        "each icon's spec-set was polled and played, got {names:?}"
    );
    assert!(names.contains(&"S7PBLU4") && names.contains(&"S7PGRN4"));
}
