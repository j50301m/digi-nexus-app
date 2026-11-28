//! (BT10 "Xros Encounter") — M9 DigiXros material-source family engine tests. Each builds
//! throwaway `CardDef` statics and drives the new sources through the shared `Sim::digixros_core`
//! (via the `Action::DigiXros` path or `Op::DigiXrosFromTrash`) + the M9c/M9d/M9e ops. Mirrors
//! `material_save_and_redirection_tests.rs`.
//!
//! M9a  `XrosMaterial::{UnderTamer, Trash}` — an under-Tamer material resolves, is removed, and
//!      suspends a permitting Tamer; a trash material works only through the effect-driven
//!      `Op::DigiXrosFromTrash`, and the player `Action::DigiXros` path rejects it.
//! M9b  `XrosMaterial::Wildcard` + `BuffKind::XrosWildcard` — a wildcard fills any ONE slot only
//!      while its Digimon carries the one-turn permission; each permitted copy fills one slot.

use crate::sim::Sim;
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
    inst(iid, &[card])
}

fn inst(iid: Iid, cards: &[&str]) -> Instance {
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

// The DigiXros card: 2 single-max slots ("AAA" by name, "BBB" by name), reduction 2 each, play
// cost 5. So fully placing both materials → cost 5 − 2*2 = 1.
const fn xros_card() -> CardDef {
    CardDef {
        number: "XROS",
        name: "XROS",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(5),
        digixros: &[XrosReq {
            materials: &[
                XrosMaterialSpec {
                    name: crate::NameRequirement::Exact(&["AAA"]),
                    ..XrosMaterialSpec::EMPTY
                },
                XrosMaterialSpec {
                    name: crate::NameRequirement::Exact(&["BBB"]),
                    ..XrosMaterialSpec::EMPTY
                },
            ],
            cost_reduction: 2,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    }
}

static XROS: CardDef = xros_card();
static AAA: CardDef = dgm("AAA", &[Color::Red], 3, 2000);
static BBB: CardDef = dgm("BBB", &[Color::Red], 3, 2000);
// A non-matching Digimon — only usable as a wildcard.
static ZZZ: CardDef = dgm("ZZZ", &[Color::Red], 3, 2000);
// A Tamer that DECLARES the under-Tamer DigiXros permission ([Your Turn]).
static PERMIT_TAMER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldBePlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.game.turn() == ctx.controller
            })),
            run: |ctx| {
                static GATE: PromptRef = PromptRef::new("Permit?", "Permit?", "Permit?", "Permit?");
                Ok(if ctx.activation_gate(&GATE)? {
                    crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Suspend {
                            iid: ctx.self_iid.clone().unwrap(),
                        }],
                        replace: crate::ReplaceData::PermitDigiXros {
                            members: vec![0],
                            reduction: 0,
                            under_tamer: usize::MAX,
                            trash: 0,
                        },
                    })
                } else {
                    crate::OutcomeData::Nothing
                })
            },
        },
    )],
    ..tamer("PERMIT", &[Color::Red])
};
static PLAIN_TAMER: CardDef = tamer("PLAIN", &[Color::Red]);

fn registry() -> Registry {
    Registry::new(vec![&XROS, &AAA, &BBB, &ZZZ, &PERMIT_TAMER, &PLAIN_TAMER])
}

// ═══════════════════════════ M9b: wildcard material ═══════════════════════════

#[test]
fn m9b_wildcard_fills_one_slot_with_permission() {
    // ZZZ does not match the "BBB" slot by name, but with the wildcard permission on its iid it
    // fills that slot. AAA fills the "AAA" slot normally → both placed, cost 5 − 2*2 = 1.
    let reg = registry();
    let mut g = main_game();
    g.players[0].hand = vec!["XROS".into(), "AAA".into()];
    g.players[0].battle.push({
        let mut z = on_field(1, "ZZZ");
        z.buffs.push(Buff::rule(
            BuffKind::XrosWildcard,
            crate::DurationData::ThisTurn,
        ));
        z
    });
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.digixros(
        0,
        0,
        &[
            crate::XrosMaterialData::Hand(1),
            crate::XrosMaterialData::Wildcard(1),
        ],
    )
    .expect("no pause");
    drop(sim);
    // A new XROS instance with AAA + ZZZ underneath.
    let xros = g.players[0]
        .battle
        .iter()
        .find(|i| i.stack_top() == Some(&"XROS".to_string()))
        .expect("XROS played");
    assert_eq!(xros.stack().len(), 3, "XROS on top of its 2 materials");
    assert!(
        xros.stack().contains(&"ZZZ".to_string()),
        "wildcard ZZZ placed"
    );
    // The wildcard battle Digimon left the field (only the new XROS remains).
    assert!(
        g.players[0].battle.iter().all(|i| i.iid != 1),
        "wildcard battle Digimon was consumed"
    );
    // Cost: 5 − 2 reduction * 2 placed = 1, paid toward opponent (p1 side ⇒ memory drops by 1).
    assert_eq!(g.memory, 4, "reduced DigiXros cost 1 paid");
}

#[test]
fn m9b_wildcard_rejected_without_permission() {
    // ZZZ has no wildcard permission, so preparation fails without consuming materials.
    let reg = registry();
    let mut g = main_game();
    g.players[0].hand = vec!["XROS".into(), "AAA".into()];
    g.players[0].battle.push(on_field(1, "ZZZ")); // no permission buff
    g.ensure_card_ids();
    let mut expected = g.clone();
    // The failed prepared source returns to the hand's end; nothing else is spent.
    expected.players[0].hand.rotate_left(1);
    let snapshot = serde_json::to_string(&expected).expect("serialize");
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.digixros(
        0,
        0,
        &[
            crate::XrosMaterialData::Hand(1),
            crate::XrosMaterialData::Wildcard(1),
        ],
    )
    .expect("no pause");
    drop(sim);
    let after = serde_json::to_string(&g).expect("serialize");
    assert_eq!(
        snapshot, after,
        "no-permission wildcard returns the incoming card without spending materials"
    );
}

// ═══════════════════════════ M9a: under-Tamer material ═══════════════════════════

#[test]
fn m9a_under_tamer_material_resolves_removed_and_suspends_tamer() {
    // PERMIT_TAMER stores AAA + BBB under it. Using both under-Tamer cards as DigiXros materials is
    // legal ([Your Turn] window open), removes them from under the Tamer, and SUSPENDS the Tamer.
    let reg = registry();
    let mut g = main_game();
    g.players[0].hand = vec!["XROS".into()];
    // Tamer instance: stack = [AAA (stored), BBB (stored), PERMIT (top)].
    g.players[0].battle.push(inst(1, &["AAA", "BBB", "PERMIT"]));
    let mut sim = Sim::new(&mut g, &reg, &[Answer::Bool(true)]);
    sim.digixros(
        0,
        0,
        &[
            crate::XrosMaterialData::UnderTamer(1, 0),
            crate::XrosMaterialData::UnderTamer(1, 1),
        ],
    )
    .expect("no pause");
    drop(sim);
    // The Tamer still on field with ONLY its top card (the stored materials were removed).
    let t = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("Tamer still on field");
    assert_eq!(
        t.stack(),
        vec!["PERMIT".to_string()],
        "stored materials removed"
    );
    assert!(
        t.suspended,
        "the permitting Tamer was suspended as the cost"
    );
    // A new XROS with AAA + BBB underneath.
    let xros = g.players[0]
        .battle
        .iter()
        .find(|i| i.stack_top() == Some(&"XROS".to_string()))
        .expect("XROS played");
    assert_eq!(xros.stack().len(), 3, "XROS on top of AAA + BBB");
}

#[test]
fn m9a_under_tamer_material_rejected_without_permission() {
    // A plain Tamer grants no current-play permit for its under-cards.
    let reg = registry();
    let mut g = main_game();
    g.players[0].hand = vec!["XROS".into()];
    g.players[0].battle.push(inst(1, &["AAA", "BBB", "PLAIN"]));
    g.ensure_card_ids();
    let snapshot = serde_json::to_string(&g).expect("serialize");
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.digixros(
        0,
        0,
        &[
            crate::XrosMaterialData::UnderTamer(1, 0),
            crate::XrosMaterialData::UnderTamer(1, 1),
        ],
    )
    .expect("no pause");
    drop(sim);
    let after = serde_json::to_string(&g).expect("serialize");
    assert_eq!(
        snapshot, after,
        "no permitting Tamer ⇒ under-Tamer DigiXros is a no-op"
    );
}

// ═══════════════════════════ M9a: DigiXros from trash + action rejects trash ═══════════════════════════

#[test]
fn m9a_digixros_from_trash_with_trash_material() {
    // Immortal Ruler (BT10-104): play the XROS card from the trash, with a TRASH material allowed.
    let reg = registry();
    let mut g = main_game();
    // Trash: [BBB (idx 0), XROS (idx 1)]. AAA is a hand material.
    g.players[0].trash = vec!["BBB".into(), "XROS".into()];
    g.players[0].hand = vec!["AAA".into()];
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::DigiXrosFromTrash {
            player: 0,
            trash_idx: 1,
            materials: vec![
                crate::XrosMaterialData::Hand(0),
                crate::XrosMaterialData::Trash(0),
            ],
        },
        Some(crate::sim::EffectSource::effect(
            "XROS",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no pause");
    drop(sim);
    // A new XROS instance with AAA (hand) + BBB (trash) underneath.
    let xros = g.players[0]
        .battle
        .iter()
        .find(|i| i.stack_top() == Some(&"XROS".to_string()))
        .expect("XROS played from trash");
    assert_eq!(xros.stack().len(), 3, "XROS on top of AAA + BBB");
    assert!(
        xros.stack().contains(&"BBB".to_string()),
        "trash material placed"
    );
    // Both the trash XROS card and the trash BBB material left the trash.
    assert!(
        g.players[0].trash.is_empty(),
        "trash card + trash material consumed"
    );
}

#[test]
fn m9a_action_path_rejects_trash_material() {
    // Without printed or paid permission, a player DigiXros cannot use Trash materials.
    let reg = registry();
    let mut g = main_game();
    g.players[0].hand = vec!["XROS".into(), "AAA".into()];
    g.players[0].trash = vec!["BBB".into()];
    g.ensure_card_ids();
    let mut expected = g.clone();
    // The failed prepared source returns to the hand's end; nothing else is spent.
    expected.players[0].hand.rotate_left(1);
    let snapshot = serde_json::to_string(&expected).expect("serialize");
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.digixros(
        0,
        0,
        &[
            crate::XrosMaterialData::Hand(1),
            crate::XrosMaterialData::Trash(0),
        ],
    )
    .expect("no pause");
    drop(sim);
    let after = serde_json::to_string(&g).expect("serialize");
    assert_eq!(
        snapshot, after,
        "no printed or acquired Trash permission: return the incoming card, retain all materials"
    );
}

// ═══════════════════════════ A2 (review): M1 reactor fires by-effect only ═══════════════════════════

// A buried card whose INHERITED `When::ThisDigivolutionCardTrashed` reactor draws 1 when it is
// trashed from under a Digimon BY AN EFFECT (Q1931). It rides UNDER a DigiXros battle material, so a
// DigiXros that consumes that material trashes it as a §7-2-2-7 under-card.
static A2_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::ThisDigivolutionCardTrashed,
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
    ..dgm("A2REACT", &[Color::Red], 3, 2000)
};

fn a2_reg() -> Registry {
    Registry::new(vec![&XROS, &AAA, &BBB, &A2_REACTOR])
}

#[test]
fn a2_player_digixros_does_not_fire_this_digivolution_card_trashed() {
    // A player `Action::DigiXros` consumes a battle material [A2REACT (under), AAA (top)]. AAA is
    // placed under the XROS; A2REACT is trashed as a §7-2-2-7 under-card — but a player's own
    // DigiXros is NOT an effect (Q1931), so the M1 reactor must NOT fire (no draw). Revert
    // `by_effect` to a hard `true` in `digixros_core` and this fails (a spurious draw).
    let reg = a2_reg();
    let mut g = main_game();
    g.players[0].hand = vec!["XROS".into(), "BBB".into()];
    // Battle material: A2REACT buried under AAA → consuming it trashes A2REACT.
    g.players[0].battle.push(inst(1, &["A2REACT", "AAA"]));
    g.players[0].deck = vec!["BBB".into(); 3]; // a draw source (so a spurious draw is observable)
    g.ensure_card_ids();
    let before_deck = g.players[0].deck.len();
    let mut sim = Sim::new(&mut g, &reg, &[]);
    // BBB (hand idx 1) fills the "BBB" slot; the battle material AAA fills the "AAA" slot.
    sim.digixros(
        0,
        0,
        &[
            crate::XrosMaterialData::Hand(1),
            crate::XrosMaterialData::Battle(1),
        ],
    )
    .expect("no pause");
    sim.settle().expect("settle pending reactors");
    drop(sim);
    // The reactor card reached the trash (consumed as an under-card)...
    assert!(
        g.players[0].trash.iter().any(|x| x == "A2REACT"),
        "the material's under-card was trashed"
    );
    // ...but the M1 reactor did NOT fire — both the XROS card and the BBB material left the hand
    // (→ empty) and NOTHING was drawn back. A spurious by-effect fire would draw 1 → hand len 1.
    assert_eq!(
        g.players[0].hand.len(),
        0,
        "a player DigiXros is not 'by an effect' — the M1 reactor did NOT fire (no draw to hand)"
    );
    // The draw deck is untouched (a spurious reactor draw would have popped it).
    assert_eq!(
        g.players[0].deck.len(),
        before_deck,
        "no spurious reactor draw on a player DigiXros"
    );
}

#[test]
fn effect_digixros_rule_residue_does_not_fire_effect_trash() {
    // The EFFECT-driven `Op::DigiXrosFromTrash` (BT10-104) consumes a battle material whose under-card
    // is the M1 reactor: Q2251 classifies its disposal as rule residue.
    let reg = a2_reg();
    let mut g = main_game();
    g.players[0].trash = vec!["XROS".into()]; // the XROS card is played from the trash (effect path)
    g.players[0].hand = vec!["BBB".into()];
    g.players[0].battle.push(inst(1, &["A2REACT", "AAA"])); // battle material w/ buried reactor
    g.players[0].deck = vec!["BBB".into(); 3]; // a draw source
    let before_hand = g.players[0].hand.len();
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::DigiXrosFromTrash {
            player: 0,
            trash_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(0),
                crate::XrosMaterialData::Battle(1),
            ],
        },
        Some(crate::sim::EffectSource::effect(
            "XROS",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no pause");
    sim.settle().expect("settle pending reactors");
    drop(sim);
    assert!(
        g.players[0].trash.iter().any(|x| x == "A2REACT"),
        "the material's under-card was trashed"
    );
    assert_eq!(g.players[0].deck.len(), 3, "rule residue does not draw");
    assert_eq!(g.players[0].hand.len(), before_hand - 1);
}

// ═══════════════════════════ M9c / M9d / M9e: under-Tamer placement ops ═══════════════════════════

#[test]
fn m9c_play_under_tamer_card_as_digimon() {
    // M9c (BT10-089/090): free-play AAA stored under a Tamer onto the field as a Digimon.
    let reg = registry();
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["AAA", "PLAIN"])); // AAA stored under the Tamer
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::PlayUnderTamerCardAsDigimon {
            card: crate::SelectedUnderCardData::test_selected(1, 0),
        },
        Some(crate::sim::EffectSource::effect(
            "PLAIN",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no pause");
    drop(sim);
    // The Tamer keeps only its top; AAA became a fresh battle Digimon.
    let t = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("Tamer");
    assert_eq!(t.stack(), vec!["PLAIN".to_string()], "stored AAA removed");
    assert!(
        g.players[0]
            .battle
            .iter()
            .any(|i| i.iid != 1 && i.stack() == vec!["AAA".to_string()]),
        "AAA played as a Digimon"
    );
    assert_eq!(g.memory, 5, "free play: no cost paid");
}

#[test]
fn m9d_place_under_tamer_card_under_digimon() {
    // M9d (BT10-012/015/026): move AAA from under a Tamer to under a Digimon as a digivolution card.
    let reg = registry();
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["AAA", "PLAIN"])); // AAA stored under the Tamer
    g.players[0].battle.push(on_field(2, "BBB")); // the destination host
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::PlaceUnderTamerStackCardUnderDigimon {
            card: crate::SelectedUnderCardData::test_selected(1, 0),
            dest_host: 2,
            bottom: true,
        },
        Some(crate::sim::EffectSource::effect(
            "PLAIN",
            crate::sim::BoxIdx::Effect(0),
        )),
        0,
        0,
    )
    .expect("no pause");
    drop(sim);
    let t = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("Tamer");
    assert_eq!(
        t.stack(),
        vec!["PLAIN".to_string()],
        "AAA removed from under Tamer"
    );
    let host = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .expect("host");
    assert_eq!(
        host.stack(),
        vec!["AAA".to_string(), "BBB".to_string()],
        "AAA placed at the bottom under BBB"
    );
}

#[test]
fn m9e_stage_play_under_tamer_cards_drained_on_play() {
    // Stage within this play's real Would window. Pre-existing staged cards belong
    // to an enclosing preparation and must not be stolen by a newly started play.
    static STAGER: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::StagePlayUnderTamerCards {
                            order: PlacementOrder::Choose,
                            player: 0,
                            sources: vec![(1, 0)]
                                .into_iter()
                                .map(|(host, position)| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(host),
                                        position,
                                    )
                                })
                                .collect(),
                        }],
                        replace: crate::ReplaceData::ReducePlayCost(0),
                    }))
                },
            },
        )],
        ..tamer("PLAIN", &[Color::Purple])
    };
    let reg = Registry::new(vec![&AAA, &BBB, &STAGER]);
    let mut g = main_game();
    g.players[0].hand = vec!["BBB".into()];
    g.players[0].battle.push(inst(1, &["AAA", "PLAIN"]));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.play_from_hand(0, 0).expect("no pause");
    drop(sim);
    // The Tamer lost its stored AAA.
    let t = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("Tamer");
    assert_eq!(
        t.stack(),
        vec!["PLAIN".to_string()],
        "staged AAA removed from under Tamer"
    );
    // BBB on the field WITH AAA as its bottom digivolution card.
    let bbb = g.players[0]
        .battle
        .iter()
        .find(|i| i.stack_top() == Some(&"BBB".to_string()))
        .expect("BBB played");
    assert_eq!(
        bbb.stack(),
        vec!["AAA".to_string(), "BBB".to_string()],
        "staged AAA is BBB's bottom digivolution card"
    );
    // The staging buffer is drained.
    assert!(
        g.pending_play_under_cards.is_empty(),
        "staging buffer drained"
    );
}
