//! (BT24) — engine-mechanism tests (M2–M17). Each drives the REAL engine path and FAILS
//! if the mechanism is reverted (no fixture masks the logic):
//!   M2  `Event::HandTrashedByEffect { cards }`: the hand→trash choke threads the just-trashed
//!       batch identity, so a "play 1 of THEM" reactor (BT24-007) sees exactly this batch.
//!   M5  `When::WhenPlayedOrAttacking`: ONE `[On Play][When Attacking][Once Per Turn]` box —
//!       both halves fire it under a SINGLE §15-14-1 key (play then attack in one turn = one
//!       activation), and a digivolve does NOT fire it (BT24-013/026).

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
    g
}

// ═══════════════════ M2 — Event::HandTrashedByEffect { cards } payload ═══════════════════

// A BT24-007-shaped reactor: fires on "your effects trash cards in your hand" and draws 1 per
// [M2FODDER] IN THE EVENT'S BATCH (never scanning the whole trash — an older resident copy must
// not count). Revert-proof: stop threading `cards` at the emit choke (serde default = empty) and
// the draw count drops to 0.
static M2_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::HandTrashedByEffect,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::HandTrashedByEffect { player, cards } = &ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if *player != ctx.controller {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let n = cards.iter().filter(|c| *c == "M2FODDER").count();
                if n == 0 {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: n as u8,
                }]))
            },
        },
    )],
    ..dgm("M2REACT", &[Color::Purple], 4, 4000)
};
static M2_FODDER: CardDef = dgm("M2FODDER", &[Color::Purple], 4, 3000);
static M2_OTHER: CardDef = dgm("M2OTHER", &[Color::Purple], 3, 2000);

#[test]
fn m2_hand_trash_event_carries_the_just_trashed_batch() {
    let reg = Registry::new(vec![&M2_REACTOR, &M2_FODDER, &M2_OTHER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M2REACT"], false));
    g.players[0].hand = vec!["M2FODDER".into(), "M2OTHER".into(), "M2FODDER".into()];
    // An OLDER trash resident with the same id — the reactor must count the BATCH, not the trash.
    g.players[0].trash = vec!["M2FODDER".into()];
    g.players[0].deck = vec!["M2OTHER".into(); 5];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // One effect-driven batch trash of hand[0] + hand[2] (both M2FODDER) — fires the event ONCE
    // (§15-5-2) with cards = the two trashed ids.
    sim.apply_op(
        crate::OpData::TrashFromHand {
            player: 0,
            indices: vec![0, 2],
        },
        Some(crate::sim::EffectSource::effect(
            "M2REACT",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("trash from hand");
    sim.settle().expect("settle the pending reactor");
    assert_eq!(
        g.players[0].hand.len(),
        1 + 2,
        "the reactor drew exactly 2 (one per batch M2FODDER, ignoring the older trash copy)"
    );
    assert_eq!(g.players[0].trash.len(), 3, "both cards reached the trash");
}

#[test]
fn m2_batch_without_matching_cards_is_not_counted() {
    // The same reactor; the trashed batch has NO M2FODDER → the event's cards carry only
    // M2OTHER → no draw (even though an M2FODDER sits in the trash from before).
    let reg = Registry::new(vec![&M2_REACTOR, &M2_FODDER, &M2_OTHER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M2REACT"], false));
    g.players[0].hand = vec!["M2OTHER".into()];
    g.players[0].trash = vec!["M2FODDER".into()];
    g.players[0].deck = vec!["M2OTHER".into(); 5];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::TrashFromHand {
            player: 0,
            indices: vec![0],
        },
        Some(crate::sim::EffectSource::effect(
            "M2REACT",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("trash from hand");
    sim.settle().expect("settle");
    assert_eq!(
        g.players[0].hand.len(),
        0,
        "no draw: the BATCH had no matching card (the old trash resident is not the batch)"
    );
}

// ══════════════════════ M5 — When::WhenPlayedOrAttacking (single OPT key) ══════════════════════

// A BT24-013-shaped box: `[On Play][When Attacking][Once Per Turn]` draw 1. One printed effect,
// one §15-14-1 key across both halves. Revert-proof: split it into two effects (two keys) and the
// play→attack drive below draws TWICE; drop the `responds_to` arm and it never draws at all.
static M5_DUAL: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenPlayedOrAttacking,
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
    ..dgm("M5DUAL", &[Color::Red], 4, 5000)
};
static M5_BASE: CardDef = dgm("M5BASE", &[Color::Red], 3, 2000);

#[test]
fn m5_play_then_attack_fires_once_under_one_opt_key() {
    let reg = Registry::new(vec![&M5_DUAL, &M5_BASE]);
    let mut g = main_game();
    g.players[0].hand = vec!["M5DUAL".into()];
    g.players[0].deck = vec!["M5BASE".into(); 5];
    g.players[1].security = vec![SecCard::down("M5BASE".into())];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.play_from_hand(0, 0).expect("play");
    sim.settle().expect("settle [On Play]");
    assert_eq!(g.players[0].hand.len(), 1, "the [On Play] half drew 1");
    // Same turn: clear summoning sickness artificially (a granted ＜Rush＞ stand-in) and attack —
    // the [When Attacking] half must find the ONE key already spent (§15-14-1).
    let iid = g.players[0].battle.last().map(|i| i.iid).expect("played");
    if let Some(inst) = g.players[0].battle.last_mut() {
        inst.played_this_turn = false;
    }
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.attack(
        iid,
        crate::AttackTargetData::Player,
        crate::sim::attack::AttackFlags::NORMAL,
        0,
    )
    .expect("attack");
    sim.settle().expect("settle attack triggers");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the attack did NOT draw again: play + attack share one [Once Per Turn] key"
    );
}

#[test]
fn m5_attack_half_fires_and_a_digivolve_does_not() {
    let reg = Registry::new(vec![&M5_DUAL, &M5_BASE]);
    // Digivolve drive: stacking M5DUAL onto a base must NOT fire the play/attack box.
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M5BASE"], false));
    g.players[0].hand = vec!["M5DUAL".into()];
    g.players[0].deck = vec!["M5BASE".into(); 5];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::EffectDigivolveFromHand {
            target: 1,
            hand_index: 0,
            payment: Payment::Specified(0),
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        Some(crate::sim::EffectSource::effect(
            "M5BASE",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("digivolve");
    sim.settle().expect("settle digivolve triggers");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "only the §8-1-3 rule draw: a digivolve never fires the play/attack box"
    );
    // Attack drive: the same instance attacking DOES fire the box (fresh key use).
    if let Some(inst) = g.players[0].battle.last_mut() {
        inst.played_this_turn = false;
    }
    g.players[1].security = vec![SecCard::down("M5BASE".into())];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.attack(
        1,
        crate::AttackTargetData::Player,
        crate::sim::attack::AttackFlags::NORMAL,
        0,
    )
    .expect("attack");
    sim.settle().expect("settle attack triggers");
    assert_eq!(
        g.players[0].hand.len(),
        2,
        "the [When Attacking] half fired once on the attack"
    );
}

// ═══════════ M9 — When::EndOfAttackOrEndOfOpponentTurn (single OPT key) ═══════════

// A BT24-062-shaped box: `[End of Attack][End of Opponent's Turn][Once Per Turn]` draw 1.
// Revert-proof: drop the `responds_to` arm and NEITHER drive below draws.
static M9_DUAL: CardDef = CardDef {
    effects: &[Effect::new(
        When::EndOfAttackOrEndOfOpponentTurn,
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
    ..dgm("M9DUAL", &[Color::Black], 5, 7000)
};

#[test]
fn m9_end_of_attack_half_fires_once_per_turn() {
    let reg = Registry::new(vec![&M9_DUAL, &M5_BASE]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M9DUAL"], false));
    g.players[0].deck = vec!["M5BASE".into(); 5];
    g.players[1].security = vec![SecCard::down("M5BASE".into()); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.attack(
        1,
        crate::AttackTargetData::Player,
        crate::sim::attack::AttackFlags::NORMAL,
        0,
    )
    .expect("attack");
    sim.settle().expect("settle [End of Attack]");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the [End of Attack] half drew 1"
    );
    // A SECOND attack the same turn: the ONE §15-14-1 key is spent → no second draw.
    if let Some(inst) = g.players[0].battle.first_mut() {
        inst.suspended = false;
    }
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.attack(
        1,
        crate::AttackTargetData::Player,
        crate::sim::attack::AttackFlags::NORMAL,
        0,
    )
    .expect("attack 2");
    sim.settle().expect("settle");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the second attack-end did NOT fire again (one [Once Per Turn] key)"
    );
}

#[test]
fn m9_end_of_opponent_turn_half_fires_for_the_non_turn_player() {
    let reg = Registry::new(vec![&M9_DUAL, &M5_BASE]);
    let mut g = main_game();
    g.turn = 1; // the OPPONENT's turn is ending; the carrier belongs to p0 (non-turn player)
    g.players[0].battle.push(stack(1, &["M9DUAL"], false));
    g.players[0].deck = vec!["M5BASE".into(); 5];
    g.players[1].deck = vec!["M5BASE".into(); 5];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // §6-6: advancing out of the opponent's Main phase ends their turn — the
    // `Event::OpponentTurnEnded` broadcast reaches p0's box.
    sim.advance_phase().expect("end the opponent's turn");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the [End of Opponent's Turn] half drew 1 for the non-turn player"
    );
}

// ═══════════════ M8 — Op::ReturnToDeckBottom { top } (field → deck TOP routing) ═══════════════

#[test]
fn m8_return_to_deck_top_routes_the_top_card_to_the_next_draw() {
    let reg = Registry::new(vec![&M5_DUAL, &M5_BASE]);
    let mut g = main_game();
    g.players[0].deck = vec!["M5BASE".into(); 2];
    // A stacked instance: the top goes to the deck, the under-card is trashed (§4-7-8).
    g.players[0]
        .battle
        .push(stack(1, &["M5BASE", "M5DUAL"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ReturnToDeckBottom { iid: 1, top: true },
        None,
        0,
        0,
    )
    .expect("return to deck top");
    assert!(
        g.players[0].battle.is_empty(),
        "the instance left the field"
    );
    assert_eq!(
        g.players[0].deck.last().map(|card| card.as_str()),
        Some("M5DUAL"),
        "top: true puts the returned card on the deck TOP (the next draw)"
    );
    assert_eq!(g.players[0].deck.len(), 3);
    assert_eq!(
        g.players[0].trash,
        vec!["M5BASE".to_string()],
        "the digivolution under-card is trashed (§4-7-8)"
    );
    // Control: the default (top: false) still inserts at the BOTTOM (Vec head).
    let mut g = main_game();
    g.players[0].deck = vec!["M5BASE".into(); 2];
    g.players[0].battle.push(stack(1, &["M5DUAL"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ReturnToDeckBottom { iid: 1, top: false },
        None,
        0,
        0,
    )
    .expect("return to deck bottom");
    assert_eq!(
        g.players[0].deck.first().map(|card| card.as_str()),
        Some("M5DUAL"),
        "top: false keeps the original deck-BOTTOM routing"
    );
}

// ═══════════════ M10 — Op::ForceAttack { digimon_only } (Q5641 mandatory, Digimon pool) ═══════════════

static M10_DRIVER: CardDef = CardDef {
    number: "M10-DRIVER",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(attacker) = ctx
                    .all_digimons(crate::FilterData::your_digimon())
                    .first()
                    .cloned()
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ForceAttack {
                        attacker,
                        end_of_turn: false,
                        suspend: true,
                        digimon_only: true,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn m10_digimon_only_force_attack_hits_the_digimon_never_the_player() {
    let reg = Registry::new(vec![&M9_DUAL, &M5_BASE, &M10_DRIVER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M9DUAL"], false)); // DP 7000 attacker
    g.players[1].battle.push(stack(2, &["M5BASE"], true)); // a suspended DP 2000 target
    g.players[1].security = vec![SecCard::down("M5BASE".into()); 2];
    g.players[0]
        .battle
        .push(Instance::new(3, vec![M10_DRIVER.number.into()]));
    let mut engine = Engine::new(g, &reg);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 3 }),
        StepResult::Idle
    );
    let g = engine.committed();
    assert!(
        g.players[1].battle.is_empty(),
        "the forced attack battled (and deleted) the suspended Digimon"
    );
    assert_eq!(
        g.players[1].security.len(),
        2,
        "the player was never attacked (no security check)"
    );
}

#[test]
fn m10_digimon_only_with_no_digimon_target_is_a_no_op() {
    // A player attack IS legal (opponent security up, attacker able) — but `digimon_only`
    // empties the pool → mandatory-but-unable → no-op. Revert the filter and the attacker
    // suspends + checks security → both asserts fail.
    let reg = Registry::new(vec![&M9_DUAL, &M5_BASE]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M9DUAL"], false));
    g.players[1].security = vec![SecCard::down("M5BASE".into()); 2];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ForceAttack {
            attacker: 1,
            end_of_turn: false,
            suspend: true,
            digimon_only: true,
        },
        None,
        0,
        0,
    )
    .expect("no-op force");
    assert!(
        !g.players[0].battle[0].suspended,
        "no attack was declared (the attacker never suspended)"
    );
    assert_eq!(g.players[1].security.len(), 2, "no security check happened");
}

// ═══════ M11/M12 — owned reveal routing { enters_suspended, rest_to_deck_top } + owned reveal routing { to_deck_top } ═══════

static M11_LV4: CardDef = dgm("M11LV4", &[Color::Black], 4, 4000);
static M11_LV5: CardDef = CardDef {
    // A Lv.5 whose printed line accepts a black Lv.4 — the M12 digivolve target.
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("M11LV5", &[Color::Black], 5, 7000)
};

#[test]
fn m11_play_from_revealed_enters_suspended() {
    let reg = Registry::new(vec![&M11_LV4]);
    let mut g = main_game();
    g.players[0].deck = vec!["M11LV4".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![
            crate::OpData::BeginReveal { player: 0, n: 1 },
            crate::OpData::Simultaneous(crate::SimultaneousData::PlayWithoutPaying {
                sources: vec![DeckOffset(0)]
                    .into_iter()
                    .map(|offset| crate::PlaySourceData::Revealed {
                        batch: RevealBatch::new(0),
                        offset,
                    })
                    .collect(),
                trigger_on_play: true,
                enters_suspended: true,
                then_grant: None,
            }),
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::DeckBottom,
            },
        ],
        Some(crate::sim::EffectSource::effect(
            "M11LV4",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("play suspended");
    assert_eq!(g.players[0].battle.len(), 1, "the revealed card was played");
    assert!(
        g.players[0].battle[0].suspended,
        "M11: the card entered play SUSPENDED"
    );
}

#[test]
fn m12_play_from_revealed_rest_to_deck_top_keeps_revealed_order() {
    static R0: CardDef = dgm("R0", &[Color::Red], 3, 3000);
    static R1: CardDef = dgm("R1", &[Color::Red], 3, 3000);
    static R2: CardDef = dgm("R2", &[Color::Red], 3, 3000);
    static DEEP: CardDef = dgm("DEEP", &[Color::Red], 3, 3000);
    let reg = Registry::new(vec![&M11_LV4, &R0, &R1, &R2, &DEEP]);
    let mut g = main_game();
    // Deck tail = top: reveal order is R0 (offset 0), R1 (offset 1), R2 (offset 2).
    g.players[0].deck = vec!["DEEP".into(), "R2".into(), "R1".into(), "R0".into()];
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_sequence(
        vec![
            crate::OpData::BeginReveal { player: 0, n: 3 },
            crate::OpData::Simultaneous(crate::SimultaneousData::PlayWithoutPaying {
                sources: vec![DeckOffset(1)]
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
                rest: RevealRemainder::DeckTop,
            },
        ],
        Some(crate::sim::EffectSource::effect(
            "M11LV4",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("play from revealed");
    assert_eq!(g.players[0].battle.len(), 1);
    assert_eq!(g.players[0].battle[0].stack(), &["R1".to_string()]);
    // The rest (R0, R2) return to the deck TOP in revealed order: R0 = the next draw.
    assert_eq!(
        (g.players[0].deck)
            .iter()
            .map(|card| card.number().clone())
            .collect::<Vec<_>>(),
        vec!["DEEP".to_string(), "R2".to_string(), "R0".to_string()],
        "rest_to_deck_top preserves revealed top→bottom order on the deck TOP"
    );
}

#[test]
fn m12_digivolve_from_revealed_to_deck_top_draw_comes_from_the_unrevealed_deck() {
    let reg = Registry::new(vec![&M11_LV4, &M11_LV5]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M11LV4"], false));
    // Deck tail = top: reveals R0 (offset 0), M11LV5 (offset 1), R2 (offset 2); DRAWME + DEEP stay.
    g.players[0].deck = vec![
        "DEEP".into(),
        "DRAWME".into(),
        "R2".into(),
        "M11LV5".into(),
        "R0".into(),
    ];
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_sequence(
        vec![
            crate::OpData::BeginReveal { player: 0, n: 3 },
            crate::OpData::DigivolveRevealed {
                batch: RevealBatch::new(0),
                offset: DeckOffset(1),
                target: 1,
            },
            crate::OpData::RouteRevealed {
                batch: RevealBatch::new(0),
                routes: vec![],
                rest: RevealRemainder::DeckTop,
            },
        ],
        Some(crate::sim::EffectSource::effect(
            "M11LV4",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("digivolve from revealed");
    assert_eq!(
        g.players[0].battle[0].stack_top().map(String::as_str),
        Some("M11LV5"),
        "the chosen revealed card digivolved the target"
    );
    // Q1911: the §8-1-3 bonus draw pulled DRAWME (the unrevealed top) — NOT a returned card.
    assert_eq!(
        g.players[0].hand,
        vec!["DRAWME".to_string()],
        "the digivolve draw comes from the still-unrevealed deck"
    );
    // The rest (R0, R2) then land on the deck TOP in revealed order: R0 = the next draw.
    assert_eq!(
        (g.players[0].deck)
            .iter()
            .map(|card| card.number().clone())
            .collect::<Vec<_>>(),
        vec!["DEEP".to_string(), "R2".to_string(), "R0".to_string()],
        "to_deck_top puts the rest on top AFTER the digivolve draw, revealed order preserved"
    );
}

// ═══════════ M4 — DecodeSpec.name (§2-3-1-2 bare-bracket) + inherited ＜Decode＞ (§15-3) ═══════════

static M4_SPEC_NAMED: DecodeSpec = DecodeSpec {
    name: Some("M4TARGET"),
    ..DecodeSpec::EMPTY
};
// The printed carrier: ＜Decode ([M4TARGET])＞ on the top card.
static M4_DECODER: CardDef = CardDef {
    properties: &[Property::Decode {
        spec: &M4_SPEC_NAMED,
    }],
    ..dgm("M4DECODER", &[Color::Red], 5, 7000)
};
static M4_TARGET: CardDef = dgm("M4TARGET", &[Color::Red], 4, 4000);
// Same colour/level as the target but the WRONG name — the §2-3-1-2 name gate must exclude it.
static M4_WRONGNAME: CardDef = dgm("M4WRONG", &[Color::Red], 4, 4000);
// An "also treated as [M4TARGET]" card — alias-aware `name_is` must accept it.
static M4_ALIAS: CardDef = CardDef {
    also_named: &["M4TARGET"],
    ..dgm("M4ALIAS", &[Color::Blue], 3, 2000)
};

#[test]
fn m4_named_decode_spec_matches_exact_and_alias_names_only() {
    let reg = Registry::new(vec![&M4_DECODER, &M4_TARGET, &M4_WRONGNAME, &M4_ALIAS]);
    let mut g = main_game();
    // Under-cards: M4WRONG (same colour/level, wrong name), M4ALIAS (also_named). Only the alias
    // qualifies — a candidate pool of 1 → forced pick after the yes gate.
    g.players[0]
        .battle
        .push(stack(1, &["M4WRONG", "M4ALIAS", "M4DECODER"], false));
    let answers = [Answer::Indices(vec![0])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(0), None, 0)
        .expect("delete");
    let played: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert_eq!(
        played,
        vec!["M4ALIAS"],
        "the bare-bracket name slot admits the alias-named card and excludes the wrong-named one"
    );
    assert!(
        g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"M4WRONG".to_string()),
        "the wrong-named under-card trashed with the host"
    );
}

// The M4(b) inherited carrier: no printed ＜Decode＞; its INHERITED box grants the host
// ＜Decode ([M4TARGET])＞ while it sits in the digivolution cards.
static M4_INH_CARRIER: CardDef = CardDef {
    inherited_decode: &[&M4_SPEC_NAMED],
    ..dgm("M4INH", &[Color::Red], 4, 4000)
};
// A buried card with a PRINTED ＜Decode＞ only — §4-3-3: its icon must stay dead while buried.
static M4_PRINTED_ONLY: CardDef = CardDef {
    properties: &[Property::Decode {
        spec: &M4_SPEC_NAMED,
    }],
    ..dgm("M4PRINTED", &[Color::Red], 4, 4000)
};
// A plain top with NO Decode of its own.
static M4_PLAINTOP: CardDef = dgm("M4PLAIN", &[Color::Red], 5, 7000);

#[test]
fn m4_inherited_decode_fires_for_the_host() {
    let reg = Registry::new(vec![&M4_PLAINTOP, &M4_INH_CARRIER, &M4_TARGET]);
    let mut g = main_game();
    // Host top has NO printed Decode; the under M4INH carries the inherited spec; M4TARGET is
    // the matching under-card to play.
    g.players[0]
        .battle
        .push(stack(1, &["M4TARGET", "M4INH", "M4PLAIN"], false));
    let answers = [Answer::Indices(vec![0])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(0), None, 0)
        .expect("delete");
    // The ＜Decode＞ activation names its carrier (M4INH's inherited box), so the log reads
    // "M4PLAIN (inherited from M4INH) activated ＜Decode＞" names the acting card and donor.
    let tagged = sim.take_events().into_iter().any(|ev| {
        matches!(
            ev,
            ClientEvent::KeywordActivated { keyword: Kw::Decode, inherited_from: Some(from), .. }
            if from.card.as_deref() == Some("M4INH")
        )
    });
    assert!(
        tagged,
        "inherited ＜Decode＞ tags its KeywordActivated with inherited_from = carrier"
    );
    let played: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert_eq!(
        played,
        vec!["M4TARGET"],
        "the under-card's inherited ＜Decode＞ let the host play the matching card"
    );
}

#[test]
fn m4_buried_printed_decode_does_not_leak() {
    // §4-3-3: M4PRINTED's printed top-box ＜Decode＞ is buried (it is an under-card) and has NO
    // inherited_decode — the leave must play nothing. Revert-proof: scan under-card `properties`
    // instead of the narrow field and M4TARGET gets played → fail.
    let reg = Registry::new(vec![&M4_PLAINTOP, &M4_PRINTED_ONLY, &M4_TARGET]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["M4TARGET", "M4PRINTED", "M4PLAIN"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.delete(1, Cause::Effect, Some(0), None, 0)
        .expect("delete");
    assert!(
        g.players[0].battle.is_empty(),
        "a buried card's PRINTED ＜Decode＞ never fires (§4-3-3) — nothing played"
    );
}

// ═══════════ M6 — fixed-cost effect digivolve opens the WouldDigivolve window (Q5586) ═══════════

// The BT23-005-Elizamon-shaped reducer: "[All Turns] when this Digimon would digivolve, reduce
// the cost by 1" (no "by X" cost — the reduction just applies).
static M6_SOURCE: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReduceDigivolveCost(1),
                }))
            },
        },
    )],
    ..dgm("M6SOURCE", &[Color::Red], 3, 2000)
};
static M6_INTO: CardDef = dgm("M6INTO", &[Color::Red], 4, 5000);

#[test]
fn m6_fixed_cost_effect_digivolve_takes_would_digivolve_discounts() {
    // Q5586: the {Hand}[Main] fixed-cost-3 ignore-reqs digivolve combined with the source's
    // "−1 when this would digivolve" pays 2. Revert the `poll_would_digivolve` call in
    // `digivolve_from_hand` → full 3 paid → fail.
    let reg = Registry::new(vec![&M6_SOURCE, &M6_INTO]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M6SOURCE"], false));
    g.players[0].hand = vec!["M6INTO".into()];
    g.players[0].deck = vec!["M6INTO".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::EffectDigivolveFromHand {
            target: 1,
            hand_index: 0,
            payment: Payment::Specified(3),
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        Some(crate::sim::EffectSource::effect(
            "M6INTO",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("effect digivolve");
    assert_eq!(
        g.players[0].battle[0].stack_top().map(String::as_str),
        Some("M6INTO"),
        "the fixed-cost digivolve happened"
    );
    assert_eq!(g.memory, 10 - 2, "Q5586: paid 3 − 1 = 2 (window applied)");
}

// ═══════ M3 — Op::EffectDigivolveFromTrash (requirement-respecting trash digivolve) ═══════

// A Lv.5 whose only printed line takes a RED Lv.4 for cost 4 — the trash card being digivolved
// into. M6_SOURCE (red Lv.3) does NOT satisfy it; M11LV4 is BLACK — also unmet.
static M3_INTO: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("M3INTO", &[Color::Red], 5, 7000)
};
static M3_RED4: CardDef = dgm("M3RED4", &[Color::Red], 4, 4000);

#[test]
fn m3_trash_digivolve_pays_line_cost_minus_discount_and_fires_when_digivolving() {
    let reg = Registry::new(vec![&M3_INTO, &M3_RED4, &M5_DUAL]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M3RED4"], false)); // a red Lv.4 source → line met
    g.players[0].trash = vec!["M3INTO".into()];
    g.players[0].deck = vec!["M3RED4".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::EffectDigivolveFromTrash {
            controller: 0,
            target: 1,
            trash_index: 0,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: RequirementMode::RESPECT,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        Some(crate::sim::EffectSource::effect(
            "M3RED4",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("trash digivolve");
    assert_eq!(
        g.players[0].battle[0].stack_top().map(String::as_str),
        Some("M3INTO"),
        "the trash card stacked onto the source"
    );
    assert!(g.players[0].trash.is_empty(), "the card left the trash");
    assert_eq!(g.memory, 10 - 3, "paid the printed line 4 − discount 1 = 3");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "§8-1-3 digivolve bonus draw (a true digivolution, Q5579)"
    );
}

#[test]
fn m3_unmet_requirement_is_a_no_op() {
    // The source is a BLACK Lv.4 — M3INTO's only line wants RED Lv.4. §8-1-2: requirements are
    // RESPECTED (unlike Op::EffectDigivolveFromTrash) → no-op, the card stays in the trash. Revert the
    // `digivolve_line_cost` gate → the digivolve happens → fail.
    let reg = Registry::new(vec![&M3_INTO, &M11_LV4]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M11LV4"], false));
    g.players[0].trash = vec!["M3INTO".into()];
    g.players[0].deck = vec!["M11LV4".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::EffectDigivolveFromTrash {
            controller: 0,
            target: 1,
            trash_index: 0,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: RequirementMode::RESPECT,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        Some(crate::sim::EffectSource::effect(
            "M11LV4",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no-op");
    assert_eq!(
        g.players[0].battle[0].stack_top().map(String::as_str),
        Some("M11LV4"),
        "the unmet-requirement digivolve did not happen"
    );
    assert_eq!(g.players[0].trash.len(), 1, "the card stayed in the trash");
    assert_eq!(g.memory, 10, "nothing paid");
}

#[test]
fn m3_would_digivolve_window_stacks_with_the_discount() {
    // The M6 reducer (−1) as the source top: the trash digivolve opens the window with
    // `from_trash: true` → pays 4 − 1 (discount) − 1 (window) = 2.
    static M3_INTO_R3: CardDef = CardDef {
        // A line accepting a red Lv.3 for cost 4 (so M6_SOURCE qualifies as the source).
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..dgm("M3INTOR3", &[Color::Red], 4, 5000)
    };
    let reg = Registry::new(vec![&M3_INTO_R3, &M6_SOURCE]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M6SOURCE"], false));
    g.players[0].trash = vec!["M3INTOR3".into()];
    g.players[0].deck = vec!["M6SOURCE".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::EffectDigivolveFromTrash {
            controller: 0,
            target: 1,
            trash_index: 0,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: RequirementMode::RESPECT,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        Some(crate::sim::EffectSource::effect(
            "M6SOURCE",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("trash digivolve");
    assert_eq!(
        g.memory,
        10 - 2,
        "4 − 1 (discount) − 1 (WouldDigivolve) = 2"
    );
}

// ═══════════ M15 — CardDef::dynamic_line_cost (per-line board-priced digivolve, Q5714) ═══════════

static M15_SRC: CardDef = dgm("M15SRC", &[Color::Yellow], 5, 8000);
static M15_OTHER5: CardDef = dgm("M15OTH", &[Color::Yellow], 5, 8000);
// The Jupitermon shape: a flat yellow-Lv.5 line (cost 5) + a name-keyed line whose cost is
// "1 per security card" (printed sentinel 99 proves the dynamic value is what gets used).
static M15_INTO: CardDef = CardDef {
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name: Some("M15SRC"),
            level: Some(5),
            cost: 99,
            ..DigivolveReq::EMPTY
        },
    ],
    dynamic_line_cost: Some(|req, ctx| {
        (req.name == Some("M15SRC")).then(|| ctx.game.security_len(ctx.controller) as i32)
    }),
    ..dgm("M15INTO", &[Color::Yellow], 6, 13000)
};

#[test]
fn m15_dynamic_line_prices_only_its_own_line() {
    // Source M15SRC satisfies BOTH lines → costs {5 (flat), security-count (dynamic)}. With 3
    // security the dynamic line reads 3 — the cheaper distinct cost. Drive the standard digivolve
    // and answer the line choice with the cheaper mode (index 0 after sort/dedup = 3).
    let reg = Registry::new(vec![&M15_INTO, &M15_SRC, &M15_OTHER5]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M15SRC"], false));
    g.players[0].hand = vec!["M15INTO".into()];
    g.players[0].deck = vec!["M15SRC".into(); 3];
    g.players[0].security = vec![SecCard::down("M15SRC".into()); 3];
    let answers = [Answer::Number(0)]; // distinct sorted costs [3, 5] → pick 3
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.digivolve(0, 0, 1, false).expect("digivolve");
    assert_eq!(
        g.players[0].battle[0].stack_top().map(String::as_str),
        Some("M15INTO")
    );
    assert_eq!(
        g.memory,
        10 - 3,
        "the dynamic line cost = 1 per security card (3), not the printed 99"
    );
}

#[test]
fn m15_other_lines_keep_their_flat_cost_and_zero_security_reads_zero() {
    // (a) A source matching ONLY the flat line pays its printed 5 — the dynamic fn must not
    // reprice other lines. (b) Q5714: with 0 security the dynamic line costs 0.
    let reg = Registry::new(vec![&M15_INTO, &M15_SRC, &M15_OTHER5]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M15OTH"], false)); // flat line only (wrong name)
    g.players[0].hand = vec!["M15INTO".into()];
    g.players[0].deck = vec!["M15SRC".into(); 3];
    g.players[0].security = vec![SecCard::down("M15SRC".into()); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.digivolve(0, 0, 1, false).expect("digivolve");
    assert_eq!(g.memory, 10 - 5, "the flat line keeps its printed cost 5");

    // (b) name-line source, empty security → cost 0 (Q5714). Costs {5, 0} → answer picks 0.
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M15SRC"], false));
    g.players[0].hand = vec!["M15INTO".into()];
    g.players[0].deck = vec!["M15SRC".into(); 3];
    let answers = [Answer::Number(0)];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.digivolve(0, 0, 1, false).expect("digivolve");
    assert_eq!(g.memory, 10, "Q5714: 0 security ⇒ the dynamic line costs 0");
}

// ═══════ M14 — zone-card sum-capped pick (ChooseCardsSumCapped, printed play-cost axis) ═══════

static M14_PROMPT: PromptRef = PromptRef::new("m14", "m14", "m14", "m14");
// A BT24-078-shaped [Main]: pick any number of trash cards whose total printed play cost ≤ 4;
// gain 1 memory per pick (the assertion canary).
static M14_PICKER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let picks = ctx.pick_cards_sum_capped_play_cost_prompt(
                    ctx.controller,
                    CardZone::Trash,
                    CardFilter::any(),
                    4,
                    &M14_PROMPT,
                )?;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: picks.len() as i32,
                    },
                ]))
            },
        },
    )],
    ..dgm("M14PICK", &[Color::Purple], 5, 7000)
};
static M14_C2: CardDef = dgm("M14C2", &[Color::Purple], 2, 2000); // play cost 2 (dgm: cost = level)
static M14_C3: CardDef = dgm("M14C3", &[Color::Purple], 3, 3000); // play cost 3

#[test]
fn m14_sum_capped_zone_pick_validates_the_printed_cost_sum() {
    let reg = Registry::new(vec![&M14_PICKER, &M14_C2, &M14_C3]);
    let mut g = main_game();
    g.memory = 0; // below the §1-4-2 cap so the +1 gain is observable
    g.players[0].battle.push(stack(1, &["M14PICK"], false));
    g.players[0].trash = vec!["M14C2".into(), "M14C3".into(), "M14C3".into()];
    // Legal: indices {0,1} = printed 2 + 3 = 5 > 4 → ILLEGAL; {0} = 2 ≤ 4 → legal.
    let answers = [Answer::Indices(vec![0])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.emit_trigger(crate::LiveEvent::InvokedOnPlay { iid: 1 }, 0)
        .unwrap();
    sim.settle().expect("settle with a legal subset");
    assert_eq!(g.memory, 1, "one card picked (sum 2 ≤ cap 4) → +1 memory");
}

#[test]
fn m14_over_cap_subset_is_rejected_and_the_decision_reraised() {
    let reg = Registry::new(vec![&M14_PICKER, &M14_C2, &M14_C3]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M14PICK"], false));
    g.players[0].trash = vec!["M14C2".into(), "M14C3".into()];
    // 2 + 3 = 5 > 4: the recorded answer is ILLEGAL — the pick must NOT accept it. Revert the
    // server-side sum re-validation and this settles (memory +2) → fail.
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.emit_trigger(crate::LiveEvent::InvokedOnPlay { iid: 1 }, 0)
        .unwrap();
    let paused = sim.settle();
    assert!(
        paused.is_err(),
        "an over-cap subset is rejected — the decision is re-raised, never resolved"
    );
    // The re-raised decision carries the M14 wire shape (options + parallel values + cap).
    let d = paused.err().map(|e| e.0.kind.selection_kind().clone());
    match d {
        Some(DecisionKind::ChooseCardsSumCapped {
            options,
            values,
            cap,
            ..
        }) => {
            assert_eq!(options, vec!["M14C2".to_string(), "M14C3".into()]);
            assert_eq!(values, vec![2, 3], "parallel printed play costs");
            assert_eq!(cap, 4);
        }
        other => panic!("expected ChooseCardsSumCapped, got {other:?}"),
    }
}

#[test]
fn m14_empty_candidate_pool_auto_resolves_empty() {
    let reg = Registry::new(vec![&M14_PICKER, &M14_C2, &M14_C3]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M14PICK"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.emit_trigger(crate::LiveEvent::InvokedOnPlay { iid: 1 }, 0)
        .unwrap();
    sim.settle().expect("no candidates → no pause");
    assert_eq!(g.memory, 10, "empty pool → zero picks, no memory gained");
}

// ═══════════ M13 — Action::ActivateTrashMain ({Trash}[Main] player activation, Q5653) ═══════════

// A BT24-076-shaped `{Trash}[Main]` box: gain 1 memory (the canary), `[Once Per Turn]`.
static M13_TRASHMAIN: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Trash,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("M13TM", &[Color::Purple], 5, 7000)
};

#[test]
fn m13_trash_main_surfaces_and_activates_with_a_single_opt_key() {
    let reg = Registry::new(vec![&M13_TRASHMAIN, &M5_BASE]);
    let mut g = main_game();
    g.memory = 0; // below the §1-4-2 cap so the +1 gain is observable
    g.players[0].trash = vec!["M5BASE".into(), "M13TM".into()];
    let boxed = Action::ActivateTrashMain {
        player: 0,
        trash_idx: 1,
    };
    let legal = crate::legal_actions(&g, &reg).expect("board query settles");
    assert!(
        legal.contains(&boxed),
        "the {{Trash}}[Main] card is surfaced"
    );
    assert!(
        !legal.contains(&Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        }),
        "a trash card WITHOUT the box is not surfaced"
    );
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(boxed.clone()), StepResult::Idle);
    assert_eq!(e.committed().memory, 1, "the box ran (+1 memory)");
    // §15-14-1: this copy’s [Once Per Turn] allowance is spent — no longer surfaced,
    // and re-acting it is a no-op.
    assert!(
        !crate::legal_actions(e.committed(), &reg)
            .expect("board query settles")
            .contains(&boxed),
        "an at-cap trash-Main is no longer surfaced"
    );
    assert_eq!(e.act(boxed), StepResult::Idle);
    assert_eq!(e.committed().memory, 1, "re-activation is a no-op (at cap)");
}

#[test]
fn m13_trash_main_is_turn_and_phase_gated() {
    let reg = Registry::new(vec![&M13_TRASHMAIN]);
    let mut g = main_game();
    g.players[1].trash = vec!["M13TM".into()];
    // p1 is NOT the turn player → not surfaced for p1 (and out of Main for p0's own list).
    assert!(
        !crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::ActivateTrashMain { .. })),
        "only the turn player's trash-Main is surfaced"
    );
}

// ═══════════ M17 — AppFusionByEffect trash-sourced into-card (AppFuseSource) ═══════════

static M17_BASE: CardDef = dgm("M17BASE", &[Color::Purple], 4, 4000);
static M17_LINK: CardDef = dgm("M17LINK", &[Color::Purple], 3, 2000);
// The app-fusion result: fuses FROM [M17BASE] consuming a [M17LINK] link card, cost 2.
static M17_FUSED: CardDef = CardDef {
    app_fusion: &[AppFusionReq {
        link_card: "M17LINK",
        from_name: "M17BASE",
        cost: 2,
    }],
    ..dgm("M17FUSED", &[Color::Purple], 5, 7000)
};

#[test]
fn m17_trash_sourced_app_fusion_stacks_and_pays() {
    let reg = Registry::new(vec![&M17_BASE, &M17_LINK, &M17_FUSED]);
    let mut g = main_game();
    let mut host = stack(1, &["M17BASE"], false);
    host.links.push("M17LINK".into());
    g.players[0].battle.push(host);
    g.players[0].trash = vec!["M17FUSED".into()];
    g.players[0].deck = vec!["M17BASE".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::AppFusionByEffect {
            player: 0,
            target: 1,
            source: AppFuseSource::Trash { trash: 0 },
            link_from: 1,
        },
        Some(crate::sim::EffectSource::effect(
            "M17FUSED",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("trash app fusion");
    let inst = &g.players[0].battle[0];
    assert_eq!(
        inst.stack_top().map(String::as_str),
        Some("M17FUSED"),
        "the TRASH card app-fused on top"
    );
    assert_eq!(
        inst.stack().get(1).map(String::as_str),
        Some("M17LINK"),
        "§8-4-3: the consumed link card went on top of the old stack first"
    );
    assert!(inst.links.is_empty(), "the link card was consumed");
    assert!(g.players[0].trash.is_empty(), "the card left the trash");
    assert_eq!(
        g.memory,
        10 - 2,
        "the AppFusionReq cost is paid (not waived)"
    );
    assert_eq!(g.players[0].hand.len(), 1, "§8-4-3-3 draw");
}

// ═══════════ M16 — effect-link breeding-host widening (Q5682/Q5685) ═══════════

// A ＜Link＞ card whose condition accepts any Digimon (no gates), cost 1, limit 1.
static M16_LINKCARD: CardDef = CardDef {
    link: Some(LinkReq {
        min_level: None,
        traits: &[],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    ..dgm("M16LINK", &[Color::Blue], 3, 2000)
};

#[test]
fn m16_effect_link_reaches_a_breeding_host_and_stays_silent() {
    let reg = Registry::new(vec![&M16_LINKCARD, &M5_BASE]);
    let mut g = main_game();
    g.players[0].breeding.push(stack(1, &["M5BASE"], false));
    // The widened condition gate accepts the breeding host (Q5682 "on the field").
    {
        let reader = crate::sim::Reader::new(&g, &reg);
        assert!(
            reader.link_condition_ok(&"M16LINK".to_string(), 0, 1),
            "the [Link Condition] gate accepts a breeding-area host"
        );
    }
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.complete_link(0, 1, "M16LINK".into(), 0).unwrap();
    assert_eq!(
        g.players[0].breeding[0].links,
        vec!["M16LINK".to_string()],
        "the link card landed on the BREEDING instance (not trashed)"
    );
    assert!(
        g.players[0].trash.is_empty(),
        "revert-proof: a battle-only complete_link would trash the card"
    );
    // §3-4-7: NOTHING is enqueued for a breeding link (no [When Linking], no observers).
    assert!(
        g.pending.is_empty(),
        "a breeding link fires no triggers (§3-4-7)"
    );
    // …and the links travel with the §6-4 move to battle.
    if let Some(inst) = g.players[0].breeding.first_mut() {
        *inst.stack_mut() = vec!["M5BASE".into()]; // Lv.3 top → movable
    }
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    assert!(
        sim.move_breeding_to_battle(0).unwrap().is_some(),
        "the Digimon moves"
    );
    assert_eq!(
        g.players[0].battle[0].links,
        vec!["M16LINK".to_string()],
        "the link card travels with the instance on the §6-4 move"
    );
}

#[test]
fn m16_player_link_action_stays_battle_only() {
    // §10-1: the PLAYER action never reaches a breeding host — `link_plan` is battle-gated and
    // `legal_actions` never surfaces one. Revert the explicit gate in `link_plan` and the plan
    // returns Some → fail.
    let reg = Registry::new(vec![&M16_LINKCARD, &M5_BASE]);
    let mut g = main_game();
    g.players[0].breeding.push(stack(1, &["M5BASE"], false));
    g.players[0].hand = vec!["M16LINK".into()];
    let reader = crate::sim::Reader::new(&g, &reg);
    assert!(
        !reader.can_link(0, LinkSource::Hand(0), 1),
        "the player Action::Link cannot target a breeding-area Digimon"
    );
    assert!(
        !crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::Link { .. })),
        "no Link action is surfaced for a breeding-only board"
    );
}

// ═══════════ M7 — breeding-host effect-driven digivolve family (§3-4-7, Q4300) ═══════════

// An into-card with a [When Digivolving] +5 memory box — the §3-4-7 canary: it must fire on a
// BATTLE digivolve and stay SILENT on a breeding one.
static M7_INTO: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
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
    )],
    ..dgm("M7INTO", &[Color::Purple], 4, 5000)
};
static M7_BASE: CardDef = dgm("M7BASE", &[Color::Purple], 3, 2000);

#[test]
fn m7_trash_digivolve_reaches_a_breeding_host_without_when_digivolving() {
    // Run from 0: at the +10 cap a clamped +5 fires-vs-silent would be indistinguishable.
    let reg = Registry::new(vec![&M7_INTO, &M7_BASE]);
    let mut g = main_game();
    g.memory = 0; // below the §1-4-2 cap so the ±5 outcome is observable
    g.players[0].breeding.push(stack(1, &["M7BASE"], false));
    g.players[0].trash = vec!["M7INTO".into()];
    g.players[0].deck = vec!["M7BASE".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::EffectDigivolveFromTrash {
            target: 1,
            trash_index: 0,
            payment: Payment::Specified(0),
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        Some(crate::sim::EffectSource::effect(
            "M7BASE",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("breeding trash digivolve");
    sim.settle().expect("settle");
    assert_eq!(
        g.players[0].breeding[0].stack_top().map(String::as_str),
        Some("M7INTO"),
        "the trash card stacked onto the BREEDING host (revert the find_field widening → fail)"
    );
    assert!(g.players[0].trash.is_empty());
    assert_eq!(g.players[0].hand.len(), 1, "the §8-1-3 draw still happens");
    assert!(
        g.digivolved_this_turn,
        "a breeding digivolve counts as digivolved-this-turn"
    );
    assert_eq!(
        g.memory, 0,
        "§3-4-7 / Q4300: NO [When Digivolving] fires on a breeding digivolve"
    );
}

#[test]
fn m7_battle_control_still_fires_when_digivolving() {
    // The SAME into-card on a BATTLE host: [When Digivolving] fires (+5 memory) — proves the
    // breeding silence above is the zone branch, not a broken trigger.
    let reg = Registry::new(vec![&M7_INTO, &M7_BASE]);
    let mut g = main_game();
    g.memory = 0; // below the §1-4-2 cap so the ±5 outcome is observable
    g.players[0].battle.push(stack(1, &["M7BASE"], false));
    g.players[0].trash = vec!["M7INTO".into()];
    g.players[0].deck = vec!["M7BASE".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::EffectDigivolveFromTrash {
            target: 1,
            trash_index: 0,
            payment: Payment::Specified(0),
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        Some(crate::sim::EffectSource::effect(
            "M7BASE",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("battle trash digivolve");
    sim.settle().expect("settle");
    assert_eq!(g.memory, 5, "[When Digivolving] fired on the battle host");
}

#[test]
fn m7_blast_digivolve_validates_the_line_on_a_breeding_host() {
    let reg = Registry::new(vec![&M7_INTO, &M7_BASE, &M5_BASE]);
    // Met line: purple Lv.3 breeding host → the free blast digivolve lands.
    let mut g = main_game();
    g.players[0].breeding.push(stack(1, &["M7BASE"], false));
    g.players[0].hand = vec!["M7INTO".into()];
    g.players[0].deck = vec!["M7BASE".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::BlastDigivolve {
            target: 1,
            hand_index: 0,
            payment: Payment::WithoutPaying,
        },
        Some(crate::sim::EffectSource::effect(
            "M7BASE",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("breeding blast");
    assert_eq!(
        g.players[0].breeding[0].stack_top().map(String::as_str),
        Some("M7INTO"),
        "the blast-family digivolve reached the breeding host"
    );
    // Unmet line: a RED Lv.3 breeding host fails M7INTO's purple line → no-op (reqs respected).
    let mut g = main_game();
    g.players[0].breeding.push(stack(1, &["M5BASE"], false));
    g.players[0].hand = vec!["M7INTO".into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::BlastDigivolve {
            target: 1,
            hand_index: 0,
            payment: Payment::WithoutPaying,
        },
        Some(crate::sim::EffectSource::effect(
            "M5BASE",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no-op blast");
    assert_eq!(
        g.players[0].breeding[0].stack_top().map(String::as_str),
        Some("M5BASE"),
        "an unmet line on the breeding host is a no-op (requirements still enforced)"
    );
    assert_eq!(g.players[0].hand.len(), 1, "the hand card stayed put");
}

#[test]
fn m7_trash_card_plays_to_an_empty_breeding_area_only() {
    let reg = Registry::new(vec![&M7_BASE, &M7_INTO]);
    let mut g = main_game();
    g.players[0].trash = vec!["M7BASE".into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::PlayTrashCardToBreeding {
            player: 0,
            trash_index: 0,
            payment: Payment::WithoutPaying,
        },
        Some(crate::sim::EffectSource::effect(
            "M7INTO",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("trash to breeding");
    sim.settle().expect("settle");
    assert_eq!(g.players[0].breeding.len(), 1, "the card entered breeding");
    assert!(g.players[0].trash.is_empty());
    assert!(
        g.players[0].breeding[0].played_this_turn,
        "Q2532: summoning sickness applies"
    );
    // Occupied breeding → no-op (only an EMPTY space is legal).
    g.players[0].trash = vec!["M7BASE".into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::PlayTrashCardToBreeding {
            player: 0,
            trash_index: 0,
            payment: Payment::WithoutPaying,
        },
        Some(crate::sim::EffectSource::effect(
            "M7INTO",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no-op");
    assert_eq!(g.players[0].trash.len(), 1, "occupied breeding → no-op");
}

#[test]
fn m7_suspend_and_place_under_reach_a_breeding_host() {
    let reg = Registry::new(vec![&M7_BASE, &M7_INTO]);
    let mut g = main_game();
    g.players[0].breeding.push(stack(1, &["M7BASE"], false));
    g.players[0].trash = vec!["M7INTO".into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // Suspend the breeding carrier (the BT20-083 inherited cost) — a silent direct write.
    sim.apply_op(
        crate::OpData::Suspend { iid: 1 },
        Some(crate::sim::EffectSource::effect(
            "M7BASE",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("suspend");
    assert!(
        g.players[0].breeding[0].suspended,
        "the breeding instance suspended (revert the suspend widening → fail)"
    );
    assert!(
        g.pending.is_empty(),
        "§3-4-7: no Event::Suspended broadcast for a breeding suspend"
    );
    // Place a trash card under the breeding host (the BT20-083 [On Deletion] shape).
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::PlaceTrashCardsUnder {
            order: PlacementOrder::Choose,
            player: 0,
            host: 1,
            indices: vec![0],
            below_top: false,
        },
        Some(crate::sim::EffectSource::effect(
            "M7INTO",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("place under");
    assert_eq!(
        g.players[0].breeding[0].stack(),
        vec!["M7INTO".to_string(), "M7BASE".into()],
        "the trash card landed at the BOTTOM of the breeding host's stack"
    );
}

// ═══════════ M18 — [Link Effect][On Deletion] fires when the host is deleted ═══════════

// A BT24-036/057/071-shaped link card: its `[Link Effect][On Deletion]` (active_at: Link) draws 1
// for its controller. Revert-proof: drop the `links` scan in `enqueue_deletion_triggers` and the
// deleted host's linked box never fires → no draw.
static M18_LINK: CardDef = CardDef {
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
    ..dgm("M18LINK", &[Color::Blue], 4, 3000)
};

#[test]
fn m18_link_on_deletion_fires_for_the_deleted_host() {
    let reg = Registry::new(vec![&M18_LINK]);
    let mut g = main_game();
    let mut host = stack(1, &["M18LINK"], false);
    // The host carries the link card whose [Link Effect][On Deletion] must fire on the host's death.
    host.links = vec!["M18LINK".into()];
    g.players[0].battle.push(host);
    g.players[0].deck = vec!["M18LINK".into(); 3];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.delete(1, crate::Cause::Effect, Some(0), None, 0)
        .expect("delete host");
    sim.settle().expect("settle deletion triggers");
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the deleted host's [Link Effect][On Deletion] fired once (M18)"
    );
}

// ═══════════ M1 — §7-3 Assembly (BT24-062 / 081 shapes) ═══════════

// A BT24-081-shaped Assembly card: `Assembly -6: [Titamon]×[SkullBaluchimon]` — two exact name
// slots, placed from trash, flat discount 6. Play cost 14 → 14 − 6 = 8.
fn titamon(def: &CardDef) -> bool {
    crate::card_def::name_contains(def, "タイタモン")
}
fn skullbaluchimon(def: &CardDef) -> bool {
    crate::card_def::name_contains(def, "スカルバルキモン")
}
static M1_ASM81: CardDef = CardDef {
    play_cost: CardNumber::new(14),
    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: None,
                is: |card| titamon(card.definition()),
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: |card| skullbaluchimon(card.definition()),
                count: 1,
            },
        ]),
        distinct_names: false,
    }),
    ..dgm("M1ASM81", &[Color::Purple], 7, 14000)
};
static M1_TITAMON: CardDef = dgm("タイタモン", &[Color::Purple], 6, 11000);
static M1_SKULLB: CardDef = dgm("スカルバルキモン", &[Color::Green], 6, 11000);

#[test]
fn m1_assembly_places_exact_named_trash_cards_and_flat_discounts_the_cost() {
    let reg = Registry::new(vec![&M1_ASM81, &M1_TITAMON, &M1_SKULLB]);
    let mut g = main_game();
    g.memory = 3; // pay 8 → −5
    g.players[0].hand = vec!["M1ASM81".into()];
    g.players[0].trash = vec![
        "タイタモン".into(),
        "スカルバルキモン".into(),
        "M1TITAMON-x".into(),
    ];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // Place both named materials (trash indices 0 and 1) under the Assembly card.
    sim.assembly(0, 0, &[0, 1]).expect("no pause");
    sim.settle().expect("settle");
    assert_eq!(
        g.players[0].battle.len(),
        1,
        "the Assembly card landed on the field"
    );
    assert_eq!(
        g.players[0].battle[0].stack(),
        vec![
            "スカルバルキモン".to_string(),
            "タイタモン".into(),
            "M1ASM81".into()
        ],
        "materials placed underneath (bottom), Assembly card on top"
    );
    assert_eq!(
        g.players[0].trash,
        vec!["M1TITAMON-x".to_string()],
        "the two placed cards left the trash"
    );
    assert_eq!(g.memory, -5, "cost 14 − discount 6 = 8 paid (3 − 8 = −5)");
    assert!(
        g.players[0].hand.is_empty(),
        "the Assembly card left the hand"
    );
}

#[test]
fn m1_assembly_rejects_a_non_exact_or_non_matching_material_set() {
    let reg = Registry::new(vec![&M1_ASM81, &M1_TITAMON, &M1_SKULLB]);
    // Only a Titamon in trash → the [SkullBaluchimon] slot can't be filled → no-op.
    let mut g = main_game();
    g.players[0].hand = vec!["M1ASM81".into()];
    g.players[0].trash = vec!["タイタモン".into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.assembly(0, 0, &[0]).expect("no pause");
    drop(sim);
    assert!(
        g.players[0].battle.is_empty(),
        "one-of-two slots unfilled → Assembly not performed"
    );
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the Assembly card stays in hand"
    );
    assert_eq!(g.players[0].trash.len(), 1, "the trash is untouched");
    // Both names present PLUS an extra card → over-count (§7-3-2-4 exact) → no-op.
    let mut g2 = main_game();
    g2.players[0].hand = vec!["M1ASM81".into()];
    g2.players[0].trash = vec![
        "タイタモン".into(),
        "スカルバルキモン".into(),
        "タイタモン".into(),
    ];
    let mut sim2 = crate::sim::Sim::new(&mut g2, &reg, &[]);
    sim2.assembly(0, 0, &[0, 1, 2]).expect("no pause");
    drop(sim2);
    assert!(
        g2.players[0].battle.is_empty(),
        "3 cards for 2 exact slots → not performed"
    );
}

// A BT24-062-shaped Assembly card: `Assembly -2: [Blimpmon]/[TS]-trait Tamer` — one slot ORing a
// name-match with a card-TYPE+trait match (which XrosMaterialSpec can't express), count 1, discount 2.
fn blimpmon_or_ts_tamer(def: &CardDef) -> bool {
    crate::card_def::name_contains(def, "ブリンプモン")
        || (def.card_type == CardType::Tamer
            && crate::card_def::base_traits(def).any(|t| t == "TS"))
}
static M1_ASM62: CardDef = CardDef {
    play_cost: CardNumber::new(5),
    assembly: Some(AssemblyReq {
        discount: 2,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: |card| blimpmon_or_ts_tamer(card.definition()),
            count: 1,
        }]),
        distinct_names: false,
    }),
    ..dgm("M1ASM62", &[Color::Black], 5, 6000)
};
static M1_TS_TAMER: CardDef = CardDef {
    traits: &[crate::TypeTrait::TS],
    ..CardDef {
        number: "M1TSTAMER",
        name: "M1TSTAMER",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
};

#[test]
fn m1_assembly_predicate_slot_accepts_the_type_or_name_alternative() {
    let reg = Registry::new(vec![&M1_ASM62, &M1_TS_TAMER]);
    let mut g = main_game();
    g.players[0].hand = vec!["M1ASM62".into()];
    g.players[0].trash = vec!["M1TSTAMER".into()]; // the TS-Tamer alternative of the OR slot
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.assembly(0, 0, &[0]).expect("no pause");
    sim.settle().expect("settle");
    assert_eq!(
        g.players[0].battle.first().map(|i| i.stack().clone()),
        Some(vec!["M1TSTAMER".to_string(), "M1ASM62".into()]),
        "the [TS]-Tamer filled the [ブリンプモン]-OR-[TS]-Tamer slot"
    );
    assert_eq!(g.memory, 10 - (5 - 2), "cost 5 − 2 = 3 paid");
}

#[test]
fn breeding_play_checks_payment_before_moving_either_source() {
    let reg = Registry::new(vec![&M7_BASE]);
    for player in 0..2 {
        for from_hand in [true, false] {
            for (memory, payment, locked, occupied, succeeds, paid) in [
                (-7, Payment::Specified(3), false, false, true, 3),
                (-8, Payment::Specified(3), false, false, false, 0),
                (0, Payment::Specified(3), true, false, false, 0),
                (0, Payment::Specified(3), false, true, false, 0),
                (-10, Payment::WithoutPaying, false, false, true, 0),
            ] {
                let mut g = main_game();
                g.memory = if player == 0 { memory } else { -memory };
                g.cant_play_digimon_by_effect = locked.then_some(player);
                if occupied {
                    g.players[player]
                        .breeding
                        .push(stack(100, &["M7BASE"], false));
                }
                let source = if from_hand {
                    &mut g.players[player].hand
                } else {
                    &mut g.players[player].trash
                };
                source.push("M7BASE".into());
                let op = if from_hand {
                    crate::OpData::PlayHandCardToBreeding {
                        player,
                        hand_index: 0,
                        payment,
                    }
                } else {
                    crate::OpData::PlayTrashCardToBreeding {
                        player,
                        trash_index: 0,
                        payment,
                    }
                };
                let report = crate::sim::Sim::new(&mut g, &reg, &[])
                    .apply_op(op, None, player, 0)
                    .expect("breeding entry");
                assert_eq!(report.took(), succeeds);
                assert_eq!(crate::memory_from(&g, player), memory - paid);
                assert_eq!(
                    g.players[player].breeding.len(),
                    usize::from(occupied || succeeds)
                );
                let source = if from_hand {
                    &g.players[player].hand
                } else {
                    &g.players[player].trash
                };
                assert_eq!(source.len(), usize::from(!succeeds));
            }
        }
    }
}

#[test]
fn breeding_discount_obeys_player_lock_for_both_sources() {
    static COSTLY: CardDef = CardDef {
        play_cost: CardNumber::new(12),
        ..dgm("M7BASE", &[Color::Purple], 3, 2000)
    };
    let reg = Registry::new(vec![&COSTLY, &crate::cards::card_bt8_071::CARD]);
    for player in 0..2 {
        for from_hand in [true, false] {
            for locked in [false, true] {
                let mut g = main_game();
                g.memory = 0;
                if locked {
                    g.players[1 - player]
                        .battle
                        .push(stack(100, &["BT8-071"], false));
                }
                if from_hand {
                    g.players[player].hand.push("M7BASE".into());
                } else {
                    g.players[player].trash.push("M7BASE".into());
                }
                let payment = Payment::PrintedCost { discount: 9 };
                let op = if from_hand {
                    crate::OpData::PlayHandCardToBreeding {
                        player,
                        hand_index: 0,
                        payment,
                    }
                } else {
                    crate::OpData::PlayTrashCardToBreeding {
                        player,
                        trash_index: 0,
                        payment,
                    }
                };
                let report = crate::sim::Sim::new(&mut g, &reg, &[])
                    .apply_op(op, None, player, 0)
                    .expect("breeding play");
                assert_eq!(report.took(), !locked);
                assert_eq!(crate::memory_from(&g, player), if locked { 0 } else { -3 });
                assert_eq!(g.players[player].breeding.len(), usize::from(!locked));
                assert_eq!(
                    g.players[player].hand.len() + g.players[player].trash.len(),
                    usize::from(locked)
                );
            }
        }
    }
}
