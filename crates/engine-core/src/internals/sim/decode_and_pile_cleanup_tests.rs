//! (BT22 "Cyber Sleuth / Hacker's Memory") — engine-mechanism tests. Each drives the REAL
//! engine path and FAILS if the mechanism is reverted (no fixture masks the logic):
//!   N1  ＜Decode (spec)＞ (§16-36): on a NON-BATTLE leave, play 1 matching under-card for free; does NOT
//!       fire on a battle leave; TWO decodes each play independently (015 Omnimon, Q4870); a decline
//!       plays nothing; trait+level-or-lower matching (021/028).
//!   N2  ＜Fragment «n»＞ (§16-37): prevent a deletion by choosing+trashing `n` digivolution cards;
//!       unpayable (fewer than `n`) → not offered → deletion proceeds.
//!   N3  face-down digivolution cards: place from trash (count-hidden), count toward the TOTAL but
//!       excluded from `stack`; trash the bottom face-down as a cost; dumped to trash on leave.
//!   N4  effect Tamer-source digivolve −N: reuses `Op::AddNextDigivolveDiscount` + `DigivolveFromHand
//!       NormalCost` (NO new primitive) — pays the reduced cost AND respects the printed line's reqs.
//!   N5  absorb `[Main]` effects by trait: a carrier gains the `[Main]` of its [Flame]-trait
//!       digivolution cards (and NOT a non-[Flame] card's `[Main]`).
//!   N6  play a link card on leave (`Op::PlayLinkCardAsDigimon`): a host's link card enters as a Digimon.
//!   F2  Q6693/Q6694: a CS Tamer-source digivolve does NOT fire board "when your Digimon digivolves"
//!       observers, but the digivolved card's OWN `[When Digivolving]` DOES fire; a Digimon-source
//!       digivolve DOES fire the observer; SPIRIT evolution (Tamer→Hybrid) is EXCLUDED (still fires).

use crate::*;

/// A stand-in for the card-authored label the two named-under-card ops carry. These cases drive
/// the ops directly, with no card behind them.
static NAMED_PICK: PromptRef = PromptRef::new(
    "Choose the specified digivolution card",
    "指定の進化元カードを選ぶ",
    "選擇指定的進化元卡片",
    "选择指定的进化源卡片",
);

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
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g
}

// ═══════════════════════════════ N1 — ＜Decode (spec)＞ (§16-36) ═══════════════════════════════

static DEC_BLUE4: DecodeSpec = DecodeSpec {
    colors: &[Color::Blue],
    level: Some(4),
    ..DecodeSpec::EMPTY
};
static DECODER: CardDef = CardDef {
    properties: &[Property::Decode { spec: &DEC_BLUE4 }],
    ..dgm("DECODER", &[Color::Blue], 5, 7000)
};
static BLUE4: CardDef = dgm("BLUE4", &[Color::Blue], 4, 4000);
static RED3: CardDef = dgm("RED3", &[Color::Red], 3, 3000);

#[test]
fn n1_decode_plays_matching_under_card_on_non_battle_leave() {
    // A ＜Decode (blue Lv.4)＞ Digimon (iid 1) with a blue Lv.4 + a red Lv.3 in its digivolution cards,
    // deleted by an EFFECT (non-battle). §16-36: play the ONE matching (blue Lv.4) under-card for free.
    let reg = Registry::new(vec![&DECODER, &BLUE4, &RED3]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["RED3", "BLUE4", "DECODER"])); // under: RED3(0), BLUE4(1)
    let answers = [Answer::Indices(vec![0])]; // accept the ＜Decode＞; the single BLUE4 candidate → forced pick
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(0), None, 0)
        .expect("delete");
    // The carrier left (non-preventing); the blue Lv.4 was played; the red Lv.3 trashed with the host.
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "the ＜Decode＞ Digimon still leaves"
    );
    let names: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert_eq!(
        names,
        vec!["BLUE4"],
        "only the matching blue Lv.4 under-card was played, got {names:?}"
    );
    assert!(
        g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"RED3".to_string()),
        "non-matching under-card trashed with host"
    );
}

#[test]
fn n1_decode_does_not_fire_on_battle_leave() {
    // The SAME board, but a BATTLE loss (§16-36 carve-out) → ＜Decode＞ does not fire, nothing played.
    let reg = Registry::new(vec![&DECODER, &BLUE4, &RED3]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["RED3", "BLUE4", "DECODER"]));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.delete(1, Cause::Battle, None, None, 0).expect("delete");
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "host deleted in battle"
    );
    assert!(
        g.players[0].battle.is_empty(),
        "§16-36 does not fire on a battle leave → nothing played"
    );
}

#[test]
fn n1_decode_declined_plays_nothing() {
    let reg = Registry::new(vec![&DECODER, &BLUE4, &RED3]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["RED3", "BLUE4", "DECODER"]));
    let answers = [Answer::Indices(vec![])]; // decline the optional ＜Decode＞
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(0), None, 0)
        .expect("delete");
    assert!(
        g.players[0].battle.is_empty(),
        "declined ＜Decode＞ plays nothing"
    );
}

// 015 Omnimon — TWO ＜Decode＞ specs (Red/Black Lv.3 + Blue/Yellow Lv.3), each plays ONE independently.
static DEC_RB3: DecodeSpec = DecodeSpec {
    colors: &[Color::Red, Color::Black],
    level: Some(3),
    ..DecodeSpec::EMPTY
};
static DEC_BY3: DecodeSpec = DecodeSpec {
    colors: &[Color::Blue, Color::Yellow],
    level: Some(3),
    ..DecodeSpec::EMPTY
};
static OMNI: CardDef = CardDef {
    properties: &[
        Property::Decode { spec: &DEC_RB3 },
        Property::Decode { spec: &DEC_BY3 },
    ],
    ..dgm("OMNI", &[Color::Blue], 7, 13000)
};
static BLUE3: CardDef = dgm("BLUE3", &[Color::Blue], 3, 3000);

#[test]
fn n1_two_decodes_each_play_one_independently() {
    // Q4870: with a Red Lv.3 (matches spec 1) and a Blue Lv.3 (matches spec 2), each ＜Decode＞ plays its
    // OWN card — both are played (not a combo of two from one).
    let reg = Registry::new(vec![&OMNI, &RED3, &BLUE3]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["RED3", "BLUE3", "OMNI"]));
    let answers = [Answer::Number(0), Answer::Indices(vec![0])]; // each spec's single candidate → forced pick
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(0), None, 0)
        .expect("delete");
    let mut names: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        vec!["BLUE3", "RED3"],
        "each ＜Decode＞ played one matching card, got {names:?}"
    );
}

// 028 Ariemon — ＜Decode (Lv.6 or lower [Aqua])＞: trait-OR-set + level-or-lower matching.
static DEC_AQUA_LE6: DecodeSpec = DecodeSpec {
    traits: &["Aqua", "水棲哺乳類型"],
    level: Some(6),
    level_or_lower: true,
    ..DecodeSpec::EMPTY
};
static ARIEMON: CardDef = CardDef {
    properties: &[Property::Decode {
        spec: &DEC_AQUA_LE6,
    }],
    ..dgm("ARIEMON", &[Color::Blue], 6, 12000)
};
static AQUA4: CardDef = CardDef {
    traits: &[crate::TypeTrait::TEST_AQUA],
    ..dgm("AQUA4", &[Color::Blue], 4, 4000)
};

#[test]
fn n1_decode_trait_and_level_or_lower_matching() {
    // AQUA4 (Lv.4 [Aqua]) satisfies "Lv.6 or lower [Aqua]"; RED3 (no Aqua) does not.
    let reg = Registry::new(vec![&ARIEMON, &AQUA4, &RED3]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["RED3", "AQUA4", "ARIEMON"]));
    let answers = [Answer::Indices(vec![0])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(0), None, 0)
        .expect("delete");
    let names: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert_eq!(
        names,
        vec!["AQUA4"],
        "the [Aqua] Lv.4 (≤6) under-card was played, got {names:?}"
    );
}

#[test]
fn n1_decode_spec_matches_unit() {
    // Direct matcher coverage: colour-set / trait-set / exact vs level-or-lower.
    assert!(DEC_BLUE4.matches(&BLUE4));
    assert!(!DEC_BLUE4.matches(&RED3)); // wrong colour
    assert!(!DEC_BLUE4.matches(&BLUE3)); // wrong level (exact 4)
    assert!(DEC_AQUA_LE6.matches(&AQUA4)); // [Aqua] Lv.4 ≤ 6
    assert!(!DEC_AQUA_LE6.matches(&RED3)); // no matching trait
}

// ═══════════════════════════════ N2 — ＜Fragment «n»＞ (§16-37) ═══════════════════════════════

static FRAG: CardDef = CardDef {
    properties: &[Property::Fragment { count: 3 }],
    ..dgm("FRAG", &[Color::Purple], 6, 11000)
};
static U1: CardDef = dgm("U1", &[Color::Purple], 3, 3000);
static U2: CardDef = dgm("U2", &[Color::Purple], 4, 5000);
static U3: CardDef = dgm("U3", &[Color::Purple], 5, 7000);

#[test]
fn n2_fragment_prevents_deletion_by_trashing_three_digivolution_cards() {
    // ＜Fragment «3»＞ with exactly 3 digivolution cards → pay the cost (forced 3-of-3 pick), deletion
    // is prevented; the 3 under-cards are trashed, the carrier survives.
    let reg = Registry::new(vec![&FRAG, &U1, &U2, &U3]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["U1", "U2", "U3", "FRAG"])); // 3 under-cards + top
    let answers = [Answer::Indices(vec![0, 1, 2])]; // pay; 3-of-3 pick is forced
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    let left = sim
        .delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(!left, "§16-37: the deletion was prevented");
    let carrier = crate::find_instance(&g, 1);
    assert!(carrier.is_some(), "the ＜Fragment＞ Digimon survives");
    let (p, ix) = carrier.unwrap();
    assert_eq!(
        g.players[p].battle[ix].stack(),
        vec!["FRAG".to_string()],
        "the 3 digivolution cards were trashed"
    );
    for c in ["U1", "U2", "U3"] {
        assert!(
            g.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &c.to_string()),
            "{c} was trashed as the ＜Fragment＞ cost"
        );
    }
}

#[test]
fn n2_fragment_activation_is_tagged_with_the_keyword_for_the_ui() {
    // 122.mov: a ＜Fragment＞ prevent surfaced only "X's effect [Prevent]" with an empty box —
    // the player couldn't tell WHICH keyword saved the Digimon. The activation event must now
    // carry `prevent_kw: Some("Fragment")` so the UI can name it + show its glossary reminder.
    let reg = Registry::new(vec![&FRAG, &U1, &U2, &U3]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["U1", "U2", "U3", "FRAG"]));
    let answers = [Answer::Indices(vec![0, 1, 2])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    let tagged = sim.take_events().into_iter().any(|ev| {
        matches!(
            ev,
            ClientEvent::EffectActivated { timing: Some(EffectTiming::Prevent), prevent_kw: Some(kw), .. }
            if kw == "Fragment"
        )
    });
    assert!(
        tagged,
        "the ＜Fragment＞ prevent tags its activation with prevent_kw = \"Fragment\""
    );
}

#[test]
fn n2_fragment_declined_lets_deletion_proceed() {
    let reg = Registry::new(vec![&FRAG, &U1, &U2, &U3]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["U1", "U2", "U3", "FRAG"]));
    let answers = [Answer::Indices(vec![])]; // decline the optional cost
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    let left = sim
        .delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(left, "declined ＜Fragment＞ → the deletion proceeds");
    assert!(crate::find_instance(&g, 1).is_none());
}

#[test]
fn n2_fragment_unpayable_with_fewer_cards_is_not_offered() {
    // Only 2 digivolution cards for ＜Fragment «3»＞ → unpayable → not offered → deletion proceeds.
    let reg = Registry::new(vec![&FRAG, &U1, &U2]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["U1", "U2", "FRAG"]));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]); // no answer consumed (not offered)
    let left = sim
        .delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(
        left,
        "＜Fragment «3»＞ with only 2 under-cards is unpayable → deletion proceeds"
    );
    assert!(crate::find_instance(&g, 1).is_none());
}

// ═══════════════════════════ N3 — face-down digivolution cards ═══════════════════════════

static HOST: CardDef = dgm("HOST", &[Color::Green], 5, 7000);
static BASE: CardDef = dgm("BASE", &[Color::Green], 3, 3000);
static VER: CardDef = dgm("VER", &[Color::Green], 4, 4000);

#[test]
fn n3_place_facedown_from_trash_joins_the_pile_face_down_at_the_bottom() {
    // Place 3 trash cards face down as HOST's bottom digivolution cards. They count toward the TOTAL
    // (§4-3-2) but are NOT in `stack` (§4-7-9), and the trash loses them.
    let reg = Registry::new(vec![&HOST, &BASE, &VER]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["BASE", "HOST"])); // 1 face-up under-card + top
    g.players[0].trash = vec!["VER".into(), "VER".into(), "VER".into()];
    let answers = [Answer::Indices(vec![0, 1, 2])];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_sequence(
        vec![crate::OpData::PlaceFacedownAsDigivolution {
            player: 0,
            host: 1,
            source: FacedownSource::Trash {
                order: PlacementOrder::Choose,
                indices: vec![0, 1, 2],
            },
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    let (p, ix) = crate::find_instance(&g, 1).unwrap();
    assert_eq!(
        g.players[p].battle[ix].facedown_digivolution().len(),
        3,
        "3 face-down digivolution cards"
    );
    assert_eq!(
        g.players[p].battle[ix].stack(),
        vec![
            "VER".to_string(),
            "VER".to_string(),
            "VER".to_string(),
            "BASE".to_string(),
            "HOST".to_string()
        ],
        "the three face-down cards sit at the bottom of the one pile (§4-4-2)"
    );
    assert_eq!(
        g.players[p].battle[ix].face_down_ids().len(),
        3,
        "and they are the face-down ones"
    );
    assert!(
        g.players[0].trash.is_empty(),
        "the 3 placed cards left the trash"
    );
    // TOTAL digivolution count = 1 face-up + 3 face-down = 4; face-down-only count = 3.
    assert_eq!(
        crate::cards::common::digivolution_card_count(&g, 1),
        4,
        "face-down cards count toward the total"
    );
    assert_eq!(crate::cards::common::facedown_digivolution_count(&g, 1), 3);
}

#[test]
fn n3_trash_bottom_facedown_as_cost() {
    // Trash the BOTTOM face-down digivolution card (the `Vec` tail). One goes to the trash, one remains.
    let reg = Registry::new(vec![&HOST, &VER, &BASE]);
    let mut g = main_game();
    let mut i = inst(1, &["HOST"]);
    i.set_facedown_digivolution(vec!["BASE".into(), "VER".into()]); // tail (VER) = bottom
    g.players[0].battle.push(i);
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::TrashBottomFacedownDigivolution { iid: 1 }],
        None,
        0,
        0,
    )
    .expect("no pause");
    let (p, ix) = crate::find_instance(&g, 1).unwrap();
    assert_eq!(
        g.players[p].battle[ix].facedown_digivolution(),
        vec!["BASE".to_string()],
        "the bottom (tail) was trashed"
    );
    assert!(
        g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"VER".to_string()),
        "the trashed bottom face-down card reached the trash"
    );
}

#[test]
fn n3_facedown_digivolution_dumped_to_trash_on_leave() {
    // §4-7-8: when the host leaves, its face-down digivolution cards are dumped to the owner's trash.
    let reg = Registry::new(vec![&HOST, &VER]);
    let mut g = main_game();
    let mut i = inst(1, &["HOST"]);
    i.set_facedown_digivolution(vec!["VER".into()]);
    g.players[0].battle.push(i);
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.delete(1, Cause::Effect, Some(0), None, 0)
        .expect("delete");
    assert!(crate::find_instance(&g, 1).is_none());
    assert!(
        g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"VER".to_string()),
        "the face-down digivolution card was dumped to trash on leave"
    );
}

// ═══════════════════ N4 — effect Tamer-source digivolve −N (no new primitive) ═══════════════════

static RIE: CardDef = tamer("RIE", &[Color::Red]);
static NOTRIE: CardDef = tamer("NOTRIE", &[Color::Red]);
// A Royal-Knight-style Digimon printing a Tamer-source line ("[Rie Kishibe]: Cost 5").
static LORDK: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        name_exact: Some("RIE"),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("LORDK", &[Color::Red], 6, 11000)
};

#[test]
fn n4_tamer_source_digivolve_with_discount_pays_reduced_cost() {
    // Rie's own effect reduces this particular Tamer evolution by 3. Like real BT22-090,
    // encode that payment directly; the ST12-15 next-Digimon one-shot has a different subject.
    let reg = Registry::new(vec![&RIE, &LORDK, &RED3]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["RIE"]));
    g.players[0].hand = vec!["LORDK".into()];
    g.players[0].deck = vec!["RED3".into(); 5]; // §8-1-3 bonus-draw source
    let mem_before = g.memory;
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 1,
            hand_index: 0,
            payment: Payment::PrintedCost { discount: 3 },
            requirements: RequirementMode::RESPECT,
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    let top = crate::find_instance(&g, 1)
        .and_then(|(p, ix)| g.players[p].battle[ix].stack_top().cloned());
    assert_eq!(
        top.as_deref(),
        Some("LORDK"),
        "Rie digivolved into LordKnightmon"
    );
    // Paid the reduced digivolution cost 5 − 3 = 2 (memory moved 2 toward the opponent).
    assert_eq!(
        g.memory,
        mem_before - 2,
        "paid the reduced cost (5 − 3 = 2), not the full 5"
    );
    // LordKnightmon left the hand (the §8-1-3 bonus draw replaces it with a deck card, so the hand is
    // non-empty — assert the specific card is gone, not emptiness).
    assert!(
        !g.players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"LORDK".to_string()),
        "LordKnightmon left the hand"
    );
}

#[test]
fn n4_tamer_source_digivolve_respects_reqs() {
    // A Tamer whose name does NOT match LordKnightmon's [Rie Kishibe] line → the op no-ops (reqs met is
    // enforced by the shared `Sim::digivolve`).
    let reg = Registry::new(vec![&NOTRIE, &LORDK, &RED3]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["NOTRIE"]));
    g.players[0].hand = vec!["LORDK".into()];
    g.players[0].deck = vec!["RED3".into(); 5];
    let mem_before = g.memory;
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 1,
            hand_index: 0,
            payment: Payment::PrintedCost { discount: 3 },
            requirements: RequirementMode::RESPECT,
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    let top = crate::find_instance(&g, 1)
        .and_then(|(p, ix)| g.players[p].battle[ix].stack_top().cloned());
    assert_eq!(
        top.as_deref(),
        Some("NOTRIE"),
        "no digivolve — the line's reqs are not met"
    );
    assert_eq!(
        g.players[0].hand,
        vec!["LORDK".to_string()],
        "LordKnightmon stays in hand"
    );
    assert_eq!(g.memory, mem_before, "no cost paid");
}

// ═══════════════════════ N5 — absorb `[Main]` effects by trait ═══════════════════════

static BOLT: CardDef = CardDef {
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        donors: EffectDonors::Traits {
            traits: &["火炎型"],
            level: None,
        },
        subset: EffectSubset::Main,
    }],
    ..dgm("BOLT", &[Color::Red], 6, 12000)
};
// A [Flame]-trait Lv.4 with a `[Main]` that draws 1 — absorbed by Boltmon.
static FLAME_MAIN: CardDef = CardDef {
    traits: &[crate::TypeTrait::FLAME],
    effects: &[Effect::new(
        When::Main,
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
    ..dgm("FLAMEM", &[Color::Red], 4, 4000)
};
// A NON-[Flame] Lv.4 with a `[Main]` that must NOT be absorbed.
static WATER_MAIN: CardDef = CardDef {
    traits: &[crate::TypeTrait::TEST_WATER],
    effects: &[Effect::new(
        When::Main,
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
    ..dgm("WATERM", &[Color::Blue], 4, 4000)
};

#[test]
fn n5_absorbs_main_effect_of_flame_trait_digivolution_card_only() {
    // Boltmon (no printed `[Main]`) stacked over a [Flame] `[Main]` card and a [Water] `[Main]` card:
    // it gains ONLY the [Flame] card's `[Main]` (draw 1) — the [Water] one is not absorbed (draw once).
    let reg = Registry::new(vec![&BOLT, &FLAME_MAIN, &WATER_MAIN]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["WATERM", "FLAMEM", "BOLT"]));
    g.players[0].deck = vec!["FLAMEM".into(); 5];
    let hand_before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].hand.len(),
        hand_before + 1,
        "Boltmon activated the absorbed [Flame] `[Main]` (draw 1) — the [Water] `[Main]` is NOT absorbed"
    );
}

#[test]
fn n5_no_flame_under_card_means_no_activatable_main() {
    // Boltmon with only a [Water] `[Main]` under-card (no [Flame]) — nothing to absorb, no printed
    // `[Main]` → `ActivateMain` is a no-op (drew nothing).
    let reg = Registry::new(vec![&BOLT, &WATER_MAIN]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["WATERM", "BOLT"]));
    g.players[0].deck = vec!["WATERM".into(); 5];
    let hand_before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        e.committed().players[0].hand.len(),
        hand_before,
        "no [Flame] card to absorb → no `[Main]` runs"
    );
}

#[test]
fn n5_absorb_inactive_when_absorber_is_buried() {
    // §4-3-2: `absorbs_main_effects_of_trait` is Boltmon's PRINTED top-box effect — active ONLY while
    // Boltmon is the TOP card. Bury Boltmon under a plain top Digimon (no [Main], no absorb) over a
    // [Flame] [Main] card: activating the TOP card's Main must NOT surface the buried Boltmon's absorb.
    // Revert-proof for the top-card-only `absorbed_main_effects` fix (a bottom-scan would draw 1 here).
    static TOPPER: CardDef = dgm("TOPPER", &[Color::Red], 7, 12000);
    let reg = Registry::new(vec![&BOLT, &FLAME_MAIN, &TOPPER]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(inst(1, &["FLAMEM", "BOLT", "TOPPER"]));
    g.players[0].deck = vec!["FLAMEM".into(); 5];
    let hand_before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert_eq!(
        e.committed().players[0].hand.len(),
        hand_before,
        "a BURIED Boltmon must not leak its [Flame] absorb onto the top card"
    );
}

// ═══════════════════════ N6 — play a link card on leave ═══════════════════════

static FAKE: CardDef = dgm("FAKE", &[Color::Purple], 4, 4000);
static LINKDGM: CardDef = dgm("LINKDGM", &[Color::Blue], 3, 3000);

#[test]
fn n6_play_link_card_as_digimon() {
    // Fakemon (iid 1) with a link card → `Op::PlayLinkCardAsDigimon` plays it as a fresh battle Digimon
    // and removes it from `links`.
    let reg = Registry::new(vec![&FAKE, &LINKDGM]);
    let mut g = main_game();
    let mut i = inst(1, &["FAKE"]);
    i.links = vec!["LINKDGM".into()];
    g.players[0].battle.push(i);
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::PlayLinkCardAsDigimon {
            host: 1,
            link_index: 0,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    let (p, ix) = crate::find_instance(&g, 1).unwrap();
    assert!(
        g.players[p].battle[ix].links.is_empty(),
        "the link card left `links`"
    );
    let played: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter(|i| i.iid != 1)
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert_eq!(
        played,
        vec!["LINKDGM"],
        "the link card entered play as a Digimon, got {played:?}"
    );
}

// ═══════════════════════ F2 — Q6693 Tamer-source digivolve observer suppression ═══════════════════════

// A board observer: "[Your Turn] when one of your Digimon digivolves, gain 3 memory."
static OBS: CardDef = CardDef {
    number: "OBS",
    name: "OBS",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    effects: &[Effect::new(
        When::WhenYouDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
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
static YUUKO: CardDef = tamer("YUUKO", &[Color::Purple]);
// Eater-Eve-like: digivolves FROM the Tamer [Yuuko] (free) and has its OWN `[When Digivolving]` (draw 1).
static EVE: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        name_exact: Some("YUUKO"),
        cost: 0,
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
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("EVE", &[Color::Purple], 5, 7000)
};
// A plain Lv.4 Digimon source + a Lv.5 that digivolves normally from a Lv.4 Digimon (free).
static D4: CardDef = dgm("D4", &[Color::Green], 4, 4000);
static D5: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        level: Some(4),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    ..dgm("D5", &[Color::Green], 5, 6000)
};

#[test]
fn f2_tamer_source_digivolve_suppresses_board_observer_but_keeps_self_trigger() {
    // Yuuko (Tamer, iid 1) digivolves into Eve (a normal Digimon). §Q6693: the board "when your Digimon
    // digivolves" observer (OBS) does NOT fire; §Q6694: Eve's OWN `[When Digivolving]` DOES fire.
    let reg = Registry::new(vec![&YUUKO, &EVE, &OBS, &RED3]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["YUUKO"]));
    g.players[0].battle.push(inst(2, &["OBS"]));
    g.players[0].hand = vec!["EVE".into()];
    g.players[0].deck = vec!["RED3".into(); 5]; // bonus draw + Eve's self-draw source
    let mem_before = g.memory;
    let hand_before = g.players[0].hand.len(); // = 1 (EVE)
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 1,
            hand_index: 0,
            payment: Payment::FULL,
            requirements: RequirementMode::RESPECT,
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    sim.settle().expect("settle");
    assert_eq!(
        g.memory, mem_before,
        "the board WhenYouDigivolve observer did NOT fire on a Tamer-source digivolve"
    );
    // hand: −1 (EVE played) + 1 (bonus draw) + 1 (Eve's own `[When Digivolving]` draw) = +1.
    assert_eq!(
        g.players[0].hand.len(),
        hand_before + 1,
        "Eve's OWN `[When Digivolving]` still fired (Q6694)"
    );
}

#[test]
fn f2_digimon_source_digivolve_still_fires_board_observer() {
    // Control: a Digimon (D4) → Digimon (D5) digivolve DOES fire the board observer (OBS gains 3).
    let reg = Registry::new(vec![&D4, &D5, &OBS, &RED3]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["D4"]));
    g.players[0].battle.push(inst(2, &["OBS"]));
    g.players[0].hand = vec!["D5".into()];
    g.players[0].deck = vec!["RED3".into(); 5];
    g.memory = 0; // below the §1-4-2 cap so the observer's +3 is observable
    let mem_before = g.memory;
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 1,
            hand_index: 0,
            payment: Payment::FULL,
            requirements: RequirementMode::RESPECT,
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    sim.settle().expect("settle");
    assert_eq!(
        g.memory,
        mem_before + 3,
        "a Digimon-source digivolve DOES fire the board observer"
    );
}

// A spirit (Hybrid) card that digivolves onto a purple Tamer — result carries `digivolve_onto_tamer`.
static SPIRIT: CardDef = CardDef {
    form: Form::Hybrid,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Purple),
        cost: SpiritCost::Memory(0),

        ..SpiritEvolution::EMPTY
    }],
    ..dgm("SPIRIT", &[Color::Purple], 4, 5000)
};

#[test]
fn f2_spirit_evolution_is_excluded_and_still_fires_board_observer() {
    // Spirit Evolution treats the Tamer as a Digimon (§8-1) — the board observer STILL fires. This
    // revert-proofs the `!result_is_spirit` clause (BT7-081 Bokomon relies on it).
    let reg = Registry::new(vec![&YUUKO, &SPIRIT, &OBS, &RED3]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["YUUKO"]));
    g.players[0].battle.push(inst(2, &["OBS"]));
    g.players[0].hand = vec!["SPIRIT".into()];
    g.players[0].deck = vec!["RED3".into(); 5];
    g.memory = 0; // below the §1-4-2 cap so the observer's +3 is observable
    let mem_before = g.memory;
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::EffectDigivolveFromHand {
            controller: 0,
            target: 1,
            hand_index: 0,
            payment: Payment::FULL,
            requirements: RequirementMode::RESPECT,
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    sim.settle().expect("settle");
    assert_eq!(
        g.memory,
        mem_before + 3,
        "Spirit Evolution is EXCLUDED from F2 → the board observer still fires"
    );
}

// ═══════════ Mother Eater INH rescue — the breeding-area board-prevent scan ═══════════
// Engine-level revert-proof test for the `poll_would_leave_board_prevent` breeding-area extension: a
// BREEDING-area `ActiveAt::Breeding` `When::WouldLeaveBoard` responder must intercept a battle
// Digimon's would-leave and redirect it under the breeding host. Reverting the deletion.rs breeding
// scan makes the leaver hit the trash instead → this test fails.
fn breeding_rescue_handler(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(crate::OutcomeData::Nothing);
    };
    let crate::LiveEvent::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(crate::OutcomeData::Nothing);
    };
    let targets = members
        .iter()
        .filter(|m| m.by_player != Some(ctx.controller))
        .map(|m| m.iid.clone())
        .collect();
    Ok(crate::OutcomeData::Sequence(
        crate::SimultaneousData::PlaceUnder { targets, host: me }.into_ops(),
    ))
}

static BREEDING_RESCUER: CardDef = CardDef {
    number: "T-BRESCUE",
    name: "Breeding Rescuer",
    card_type: CardType::DigiEgg,
    colors: &[Color::White],
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Breeding,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| breeding_rescue_handler(ctx),
        },
    )],
    ..CardDef::EMPTY
};
static BRESCUE_LEAVER: CardDef = dgm("BLEAVER", &[Color::Red], 4, 4000);
/// The Digimon hatched over the rescuer. §4-3-3: a `{Breeding}` inherited box is live only as a
/// DIGIVOLUTION card, so the rescuer has to be buried for its box to exist at all.
static BRESCUE_HOST: CardDef = dgm("BHOST", &[Color::White], 3, 1000);

#[test]
fn me_breeding_board_prevent_intercepts_would_leave() {
    let reg = Registry::new(vec![&BREEDING_RESCUER, &BRESCUE_HOST, &BRESCUE_LEAVER]);
    let mut g = main_game();
    // The rescuer is a digivolution card of the breeding Digimon (§4-3-3).
    g.players[0].breeding.push(inst(1, &["T-BRESCUE", "BHOST"]));
    g.players[0].battle.push(inst(2, &["BLEAVER"])); // your battle Digimon
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // The opponent (player 1) deletes your battle Digimon by an effect.
    sim.delete(2, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    drop(sim);
    assert!(
        crate::find_instance(&g, 2).is_none(),
        "the leaver is removed from the battle area"
    );
    assert!(
        g.players[0].breeding[0]
            .stack()
            .contains(&"BLEAVER".to_string()),
        "the leaver was placed under the breeding rescuer (board-prevent reached the breeding source)"
    );
    assert!(
        !g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"BLEAVER".to_string()),
        "the deletion was prevented — the leaver did NOT hit the trash"
    );
}

// ══════════════════ post-merge review fixes (2026-07-02 /code-review) ══════════════════

// A "when one of your OPPONENT's digivolution cards is trashed → draw 1" broadcast reactor
// (the BT2-085 Joe Kido shape, assertion channel = hand size).
static DVT_REACTOR: CardDef = CardDef {
    number: "T-DVT",
    name: "T-DVT",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    effects: &[Effect::new(
        When::DigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::DigivolutionCardTrashed { ref hosts } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !hosts
                    .iter()
                    .any(|(_, facts)| facts.owner == 1 - ctx.controller)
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
    ..CardDef::EMPTY
};
static FD_TOP: CardDef = dgm("FDTOP", &[Color::Purple], 4, 5000);
static FD_CARD: CardDef = dgm("FDX", &[Color::Purple], 3, 3000);

#[test]
fn facedown_rule_residue_does_not_fire_dv_trash() {
    // Q1037 / §4-7-8: face-down residue follows the same rule disposal.
    let reg = Registry::new(vec![&FD_TOP, &FD_CARD, &DVT_REACTOR]);
    let mut g = main_game();
    let mut host = inst(1, &["FDTOP"]); // single-card stack: NO face-up under-cards to note
    host.set_facedown_digivolution(vec!["FDX".into()]);
    g.players[0].battle.push(host);
    g.players[1].battle.push(inst(10, &["T-DVT"]));
    g.players[1].deck = vec!["FDX".into(); 2];
    let hand_before = g.players[1].hand.len();
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    sim.settle().expect("settle");
    drop(sim);
    assert!(
        g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"FDX".to_string()),
        "the face-down digivolution card reached the trash"
    );
    assert_eq!(
        g.players[1].hand.len(),
        hand_before,
        "Q1037: rule residue does not trigger a digivolution-card trash"
    );
}

// Two same-NAME printings with different DP, so a DP-threshold play-lock can bar one copy
// while the other stays playable (Q4860 "as many as possible").
static EAT_LOW: CardDef = CardDef {
    number: "EATL",
    name: "Eaterling",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static EAT_HIGH: CardDef = CardDef {
    number: "EATH",
    name: "Eaterling",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    ..CardDef::EMPTY
};
static EAT_HOST: CardDef = dgm("EHOST", &[Color::Purple], 6, 11000);
fn lock_always(_: &PersistentCtx) -> bool {
    true
}
static DP_LOCKER: CardDef = CardDef {
    number: "T-LCK",
    name: "T-LCK",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentCantPlayDigimonUnderDp { dp: 6000 },
        condition: Some(lock_always),
    }],
    ..CardDef::EMPTY
};

#[test]
fn play_up_to_n_skips_locked_copy_and_plays_the_playable_one() {
    // Q4860: a play-locked matching under-card must not consume a `count` slot — the loop skips
    // it and still plays the OTHER same-name copy the lock doesn't reach. Revert-proof: counting
    // the no-op play re-picks the locked lowest copy until `count` is exhausted and the playable
    // copy never enters.
    let reg = Registry::new(vec![&EAT_LOW, &EAT_HIGH, &EAT_HOST, &DP_LOCKER]);
    let mut g = main_game();
    // under: EATL(0, dp 3000 → locked), EATH(1, dp 8000 → playable); top EHOST.
    g.players[0]
        .battle
        .push(inst(1, &["EATL", "EATH", "EHOST"]));
    g.players[1].battle.push(inst(10, &["T-LCK"])); // opponent's ≤6000-DP play-lock
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::PlayUpToNNamedFromDigivolution {
            host: 1,
            name: "Eaterling".into(),
            count: 2,
            optional: false,
            pick: NAMED_PICK.clone(),
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    sim.settle().expect("settle");
    drop(sim);
    let played: Vec<&str> = g.players[0]
        .battle
        .iter()
        .filter(|i| i.iid != 1)
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert_eq!(
        played,
        vec!["EATH"],
        "the playable high-DP copy was played despite the locked lower copy, got {played:?}"
    );
    let (p, ix) = crate::find_instance(&g, 1).expect("host");
    assert!(
        g.players[p].battle[ix]
            .stack()
            .contains(&"EATL".to_string()),
        "the locked copy stays in the digivolution cards (not consumed, not trashed)"
    );
}

// A breeding-area WouldLeaveBoard rescuer (the BT22-007 Mother Eater shape): optional
// (yes/no), prevents the leave on acceptance. The gate is DELIBERATELY a bare `pick_yesno`
// (no PromptText): the decision must still be explained via the engine's own source
// resolution — `Sim::top_card` covering the breeding area. Reverting that
// coverage makes this fixture's prompt source-less and the construction gate fails every
// test that reaches this responder (see `breeding_responder_prompt_names_its_card`).
fn rescuer_run(ctx: &Ctx) -> RunResult {
    if !ctx.pick_yesno()? {
        return Ok(crate::OutcomeData::Nothing);
    }
    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
        cost_sequence: Vec::new(),
        replace: crate::ReplaceData::PreventLeaves {
            targets: match &ctx.event {
                crate::LiveEvent::WouldLeaveBoard { members } => {
                    members.iter().map(|m| m.iid.clone()).collect()
                }
                _ => vec![],
            },
        },
    }))
}
static RESCUER: CardDef = CardDef {
    number: "T-RSC",
    name: "T-RSC",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    effects: &[Effect::new(
        When::WouldLeaveBoard,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Breeding,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| rescuer_run(ctx),
        },
    )],
    ..CardDef::EMPTY
};
static BVICTIM: CardDef = dgm("BVIC", &[Color::Black], 4, 4000);
/// The Digimon hatched over `RESCUER`, so its `{Breeding}` box sits on a digivolution card.
static BHOST: CardDef = dgm("BRHOST", &[Color::Black], 3, 1000);

#[test]
fn breeding_rescue_offers_one_gate_per_copy_in_the_stack() {
    // §15-14-1 counts `[X Per Turn]` PER COPY (Q4943): two copies of the rescuer among ONE
    // breeding Digimon's digivolution cards are two separate effects, so one leave gets TWO
    // offers and declining the first does not spend the second's. Revert-proof: cap the shared
    // counter at the printed 1 and the second offer never comes — the second answer goes unspent
    // and `expect` fires on the still-pending pause.
    let reg = Registry::new(vec![&RESCUER, &BHOST, &BVICTIM]);
    let mut g = main_game();
    g.players[0]
        .breeding
        .push(inst(2, &["T-RSC", "T-RSC", "BRHOST"]));
    g.players[0].battle.push(inst(1, &["BVIC"]));
    let answers = [Answer::Number(2), Answer::Bool(false), Answer::Bool(false)]; // decline both copies
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("two rescue offers, then the leave");
    drop(sim);
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "both declined → the leave proceeds"
    );

    // The second copy really is a second chance: decline the first, accept the second.
    let mut g2 = main_game();
    g2.players[0]
        .breeding
        .push(inst(2, &["T-RSC", "T-RSC", "BRHOST"]));
    g2.players[0].battle.push(inst(1, &["BVIC"]));
    let answers2 = [Answer::Number(1), Answer::Bool(true), Answer::Bool(false)]; // choose the second physical copy
    let mut sim2 = crate::sim::Sim::new(&mut g2, &reg, &answers2);
    sim2.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("accepted rescue");
    drop(sim2);
    assert!(
        crate::find_instance(&g2, 1).is_some(),
        "the second copy's rescue prevented the leave"
    );

    // A SINGLE copy is still asked once and once only.
    let mut g3 = main_game();
    g3.players[0].breeding.push(inst(2, &["T-RSC", "BRHOST"]));
    g3.players[0].battle.push(inst(1, &["BVIC"]));
    let answers3 = [Answer::Bool(false)];
    let mut sim3 = crate::sim::Sim::new(&mut g3, &reg, &answers3);
    sim3.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("exactly one offer from one copy");
    drop(sim3);
    assert!(crate::find_instance(&g3, 1).is_none());
}

// A BREEDING-area responder's pause must name its card — `Sim::top_card` resolves
// the breeding stack's face into `prompt.source` (battle-only resolution left it `None`,
// an unexplained ask a player cannot attribute), and the `{Breeding}` box's own card rides
// alongside as `inherited_from`, exactly as a battle-area inherited box does. The box lives on a
// DIGIVOLUTION card (§4-3-3), so without that second half the window would name only the Digimon
// hatched over it.
// Revert-proof: undo the breeding arm in `top_card` and `source` comes back `None`; drop
// `ActiveAt::Breeding` from `printed_on` and `inherited_from` does.
#[test]
fn breeding_responder_prompt_names_its_card() {
    let reg = Registry::new(vec![&RESCUER, &BHOST, &BVICTIM]);
    let mut g = main_game();
    g.players[0].breeding.push(inst(2, &["T-RSC", "BRHOST"]));
    g.players[0].battle.push(inst(1, &["BVIC"]));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let err = sim
        .delete(1, Cause::Effect, Some(1), None, 0)
        .expect_err("the rescue offer must pause");
    let d = *err.0;
    assert_eq!(d.chooser, 0);
    assert_eq!(
        d.prompt.source.as_deref(),
        Some("BRHOST"),
        "breeding responder's prompt must carry the stack's face"
    );
    assert_eq!(
        d.prompt.inherited_from.as_deref(),
        Some("T-RSC"),
        "and name the digivolution card the breeding box is printed on"
    );
    assert!(!d.prompt.link, "a digivolution card, not a link card");
    assert_eq!(d.prompt.source_iid, Some(2));
}

// A host whose printed `When::WhenUnderPlaced` self-trigger draws 1 (count-only — ignores
// `placed`), plus an identity-gated sibling that draws 5 ONLY if `placed` names a card.
static FD_OBS_HOST: CardDef = CardDef {
    number: "FOBS",
    name: "FOBS",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    effects: &[
        Effect::new(
            When::WhenUnderPlaced,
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
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::UnderPlaced { placed, .. } = &ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if placed.is_empty() {
                        return Ok(crate::OutcomeData::Nothing); // §4-7-9: face-down ids are not referenceable
                    }
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 5,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[test]
fn facedown_placement_fires_count_only_under_placed_trigger_without_identity() {
    // N3: a face-down placement IS a public under-add (§4-4-2 — the ST23 under-Tamer face-down
    // precedent fires its trigger too), so the count-only `WhenUnderPlaced` trigger fires ONCE —
    // but with an EMPTY `placed` list, so an identity-gating reactor stays silent (§4-7-9).
    // Revert-proof: dropping the `emit_under_placed_typed` in the face-down op draws nothing.
    let reg = Registry::new(vec![&FD_OBS_HOST, &FD_CARD]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &["FOBS"]));
    g.players[0].trash = vec!["FDX".into(), "FDX".into()];
    g.players[0].deck = vec!["FDX".into(); 8];
    let hand_before = g.players[0].hand.len();
    let answers = [Answer::Indices(vec![0, 1]), Answer::Number(2)];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.apply_sequence(
        vec![crate::OpData::PlaceFacedownAsDigivolution {
            player: 0,
            host: 1,
            source: FacedownSource::Trash {
                order: PlacementOrder::Choose,
                indices: vec![0, 1],
            },
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    sim.settle().expect("settle");
    drop(sim);
    assert_eq!(
        g.players[0].hand.len(),
        hand_before + 1,
        "count-only trigger fired exactly once; the identity-gated one (draw 5) saw an empty `placed`"
    );
}

#[test]
fn mixed_rule_residue_does_not_fire_dv_trash() {
    // §4-7-8 + §15-4-3: ONE simultaneous leave = ONE `DigivolutionCardTrashed` broadcast, even
    // when the leaver has BOTH a face-up digivolution pile and an N3 face-down pile. The un-gated
    // reactor (no OPT, no cost) draws once per broadcast — exactly 1, not 2. Revert-proof: a
    // SECOND note anywhere on the leave path (e.g. re-adding one inside `remove_battle_instance`
    // next to the caller's `trash_whole_stack` fold) double-broadcasts (draw 2).
    let reg = Registry::new(vec![&FD_TOP, &FD_CARD, &DVT_REACTOR]);
    let mut g = main_game();
    let mut host = inst(1, &["FDX", "FDTOP"]); // ONE face-up under-card + the top
    host.set_facedown_digivolution(vec!["FDX".into()]);
    g.players[0].battle.push(host);
    g.players[1].battle.push(inst(10, &["T-DVT"]));
    g.players[1].deck = vec!["FDX".into(); 4];
    let hand_before = g.players[1].hand.len();
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    sim.settle().expect("settle");
    drop(sim);
    assert_eq!(
        g.players[0].trash.iter().filter(|c| *c == "FDX").count(),
        2,
        "both the face-up under-card and the face-down card reached the trash"
    );
    assert_eq!(
        g.players[1].hand.len(),
        hand_before,
        "one simultaneous rule disposal still creates no effect-trash trigger"
    );
}
