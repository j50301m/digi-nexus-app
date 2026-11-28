//! (BT18) — engine-mechanism tests. Each drives the REAL engine path and FAILS if the
//! mechanism is reverted (no fixture masks the logic):
//!   N1  ＜Iceclad＞ (§16-35): a Digimon-vs-Digimon battle decided by digivolution-card COUNT instead
//!       of DP (incl. equal → both lose, and the metric is count not DP).
//!   N2  spirit-evolution-onto-named-Tamer gated by "≥N matching under-cards" + the two-name OR set.
//!   N3  `Op::PlaceDigivolutionCardsOnSecurity`: a chosen under-card lands face-down in security
//!       (top vs bottom; out-of-range / top-index / unknown host = no-op).
//!   §3  `Op::PlaceHandCardOnSecurityTopFacedown { face_up: true }` (hand card → face-up security) and
//!       the source-relative DP-threshold board grant (`PersistentApply::SourceDpThresholdGrant`).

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

// ════════════════════════════════ N1 — ＜Iceclad＞ battle by count ════════════════════════════════

// A printed ＜Iceclad＞ Digimon — LOW DP on purpose so a DP battle would always lose; the win/lose
// must be decided by digivolution-card COUNT instead.
static ICECLAD: CardDef = CardDef {
    properties: &[Property::Iceclad],
    ..dgm("ICECLAD", &[Color::Blue], 5, 1000)
};
// A plain opponent with HIGH DP but few under-cards.
static BIGDP: CardDef = dgm("BIGDP", &[Color::Red], 5, 12000);
// Filler under-cards (any Digimon card id works as a stack member).
static FILLER: CardDef = dgm("FILLER", &[Color::Blue], 2, 1000);

fn n1_reg() -> Registry {
    Registry::new(vec![&ICECLAD, &BIGDP, &FILLER])
}

#[test]
fn n1_iceclad_wins_on_higher_digivolution_count_despite_lower_dp() {
    // Iceclad (1000 DP) has 3 under-cards (count 3); BIGDP (12000 DP) has 1 under-card (count 1).
    // By DP, Iceclad would lose; by ＜Iceclad＞ COUNT, Iceclad WINS → BIGDP is deleted, Iceclad survives.
    let reg = n1_reg();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["FILLER", "FILLER", "FILLER", "ICECLAD"], false)); // count 3
    g.players[1]
        .battle
        .push(stack(2, &["FILLER", "BIGDP"], false)); // count 1
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let b_deleted = sim
        .battle(1, 2, BattleComparison::Rules, 0)
        .expect("battle");
    assert!(
        b_deleted,
        "Iceclad won by count → the attack target BIGDP was deleted"
    );
    assert!(
        crate::find_instance(&g, 1).is_some(),
        "Iceclad (higher count) survives"
    );
    assert!(
        crate::find_instance(&g, 2).is_none(),
        "BIGDP (lower count) deleted despite higher DP"
    );
}

#[test]
fn n1_iceclad_loses_on_lower_count_even_with_far_higher_dp_would_have_won() {
    // REVERT-PROOF / metric check: give Iceclad a HUGE DP (so a DP battle would make it win) but FEWER
    // under-cards than the opponent. Under ＜Iceclad＞, the COUNT decides → Iceclad LOSES.
    static ICECLAD_HUGE: CardDef = CardDef {
        properties: &[Property::Iceclad],
        ..dgm("ICEHUGE", &[Color::Blue], 7, 90000)
    };
    let reg = Registry::new(vec![&ICECLAD_HUGE, &BIGDP, &FILLER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["ICEHUGE"], false)); // count 0
    g.players[1]
        .battle
        .push(stack(2, &["FILLER", "FILLER", "BIGDP"], false)); // count 2
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let b_deleted = sim
        .battle(1, 2, BattleComparison::Rules, 0)
        .expect("battle");
    assert!(
        !b_deleted,
        "the attack target BIGDP (higher count) was NOT deleted"
    );
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "ICEHUGE lost on COUNT despite 90000 DP"
    );
    assert!(
        crate::find_instance(&g, 2).is_some(),
        "BIGDP survives (higher count)"
    );
}

#[test]
fn n1_iceclad_equal_count_both_lose() {
    // §14-2-1: equal counts ⇒ both lose. DP is irrelevant (Iceclad 1000 vs BIGDP 12000, but counts equal).
    let reg = n1_reg();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["FILLER", "FILLER", "ICECLAD"], false)); // count 2
    g.players[1]
        .battle
        .push(stack(2, &["FILLER", "FILLER", "BIGDP"], false)); // count 2
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.battle(1, 2, BattleComparison::Rules, 0)
        .expect("battle");
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "equal count → Iceclad also lost"
    );
    assert!(
        crate::find_instance(&g, 2).is_none(),
        "equal count → BIGDP also lost (§14-2-1)"
    );
}

#[test]
fn n1_no_iceclad_uses_dp_not_count() {
    // Without ＜Iceclad＞ anywhere, the SAME boards are decided by DP — the low-DP/high-count side now
    // LOSES. Proves the count branch fires ONLY for ＜Iceclad＞ (it is not the default metric).
    static PLAIN_LOW: CardDef = dgm("PLAINLOW", &[Color::Blue], 5, 1000);
    let reg = Registry::new(vec![&PLAIN_LOW, &BIGDP, &FILLER]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["FILLER", "FILLER", "FILLER", "PLAINLOW"], false)); // count 3, DP 1000
    g.players[1]
        .battle
        .push(stack(2, &["FILLER", "BIGDP"], false)); // count 1, DP 12000
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let b_deleted = sim
        .battle(1, 2, BattleComparison::Rules, 0)
        .expect("battle");
    assert!(
        !b_deleted,
        "by DP the high-DP BIGDP wins → it is not deleted"
    );
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "the low-DP attacker lost by DP (count ignored)"
    );
    assert!(
        crate::find_instance(&g, 2).is_some(),
        "BIGDP (higher DP) survives"
    );
}

// ════════════════════════════════ N2 — spirit ≥N-under gate + two-name OR ════════════════════════════════

// A [Hybrid] under-card (the predicate the under-gate counts).
static N2_HYBRID: CardDef = CardDef {
    traits: &[],
    form: Form::Hybrid,
    ..dgm("N2HYB", &[Color::Red], 4, 4000)
};
// A NON-[Hybrid] under-card (must NOT count toward the gate).
static N2_PLAIN: CardDef = dgm("N2PLAIN", &[Color::Red], 4, 4000);

fn is_hybrid(d: &CardDef) -> bool {
    crate::card_def::base_traits(d).any(|t| t == "ハイブリッド体")
}

// The spirit Mega: digivolves onto a [TakuyaT] OR [KojiT] Tamer w/ ≥2 [Hybrid] under-cards, cost 6.
static N2_MEGA: CardDef = CardDef {
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 6,
        },

        cost: SpiritCost::Memory(6),
        names: &["TakuyaT", "KojiT"],
        min_under_cards: 2,
        under_pred: Some(|card| is_hybrid(card.definition())),
        ..SpiritEvolution::EMPTY
    }],
    traits: &[],
    form: Form::Hybrid,
    ..dgm("N2MEGA", &[Color::White], 7, 13000)
};
static TAKUYA_T: CardDef = tamer("TakuyaT", &[Color::Red]);
static KOJI_T: CardDef = tamer("KojiT", &[Color::Blue]);
static OTHER_T: CardDef = tamer("OtherT", &[Color::Red]);

fn n2_reg() -> Registry {
    Registry::new(vec![
        &N2_MEGA, &N2_HYBRID, &N2_PLAIN, &TAKUYA_T, &KOJI_T, &OTHER_T,
    ])
}

// Build a Tamer instance with `under` cards UNDER the named Tamer top (the Tamer is the active top).
fn tamer_with_under(iid: Iid, under: &[&str], tamer_name: &str) -> Instance {
    let mut cards: Vec<&str> = under.to_vec();
    cards.push(tamer_name);
    stack(iid, &cards, false)
}

#[test]
fn n2_offered_only_with_enough_hybrid_under_cards() {
    let reg = n2_reg();
    // Tamer with 2 [Hybrid] under-cards → the ≥2 spirit line IS offered.
    let mut g = main_game();
    g.players[0]
        .battle
        .push(tamer_with_under(1, &["N2HYB", "N2HYB"], "TakuyaT"));
    g.players[0].hand = vec!["N2MEGA".into()];
    let costs = {
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        super::digivolve::line_costs(&sim.reader().digivolve_costs(
            0,
            0,
            1,
            super::LineQuery::PLAIN,
        ))
    };
    assert!(
        costs.contains(&6),
        "≥2 [Hybrid] under → cost-6 spirit line offered: {costs:?}"
    );
}

#[test]
fn n2_not_offered_with_too_few_under_cards() {
    // REVERT-PROOF: only 1 [Hybrid] under (< 2) → the line is NOT offered.
    let reg = n2_reg();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(tamer_with_under(1, &["N2HYB"], "TakuyaT"));
    g.players[0].hand = vec!["N2MEGA".into()];
    let costs = {
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        super::digivolve::line_costs(&sim.reader().digivolve_costs(
            0,
            0,
            1,
            super::LineQuery::PLAIN,
        ))
    };
    assert!(
        costs.is_empty(),
        "only 1 [Hybrid] under (< 2) → spirit line NOT offered: {costs:?}"
    );
}

#[test]
fn n2_under_predicate_filters_non_hybrid_cards() {
    // 3 NON-[Hybrid] under-cards do NOT satisfy the [Hybrid] ≥2 gate (predicate filters them out).
    let reg = n2_reg();
    let mut g = main_game();
    g.players[0].battle.push(tamer_with_under(
        1,
        &["N2PLAIN", "N2PLAIN", "N2PLAIN"],
        "TakuyaT",
    ));
    g.players[0].hand = vec!["N2MEGA".into()];
    let costs = {
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        super::digivolve::line_costs(&sim.reader().digivolve_costs(
            0,
            0,
            1,
            super::LineQuery::PLAIN,
        ))
    };
    assert!(
        costs.is_empty(),
        "non-[Hybrid] under-cards don't satisfy the predicate gate: {costs:?}"
    );
}

#[test]
fn n2_gate_is_at_least_n_not_exactly_n() {
    // Q2925/2966/3055: MORE than N still qualifies — 5 [Hybrid] under-cards (> 2) STILL offers the line.
    let reg = n2_reg();
    let mut g = main_game();
    g.players[0].battle.push(tamer_with_under(
        1,
        &["N2HYB", "N2HYB", "N2HYB", "N2HYB", "N2HYB"],
        "KojiT",
    ));
    g.players[0].hand = vec!["N2MEGA".into()];
    let costs = {
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        super::digivolve::line_costs(&sim.reader().digivolve_costs(
            0,
            0,
            1,
            super::LineQuery::PLAIN,
        ))
    };
    assert!(
        costs.contains(&6),
        "≥2 (here 5) [Hybrid] under → line still offered (≥N not ==N): {costs:?}"
    );
}

#[test]
fn n2_two_name_or_accepts_either_named_tamer() {
    // The OR-set [TakuyaT, KojiT] accepts the SECOND name too (KojiT here, a different colour).
    let reg = n2_reg();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(tamer_with_under(1, &["N2HYB", "N2HYB"], "KojiT"));
    g.players[0].hand = vec!["N2MEGA".into()];
    let costs = {
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        super::digivolve::line_costs(&sim.reader().digivolve_costs(
            0,
            0,
            1,
            super::LineQuery::PLAIN,
        ))
    };
    assert!(
        costs.contains(&6),
        "[KojiT] (the 2nd OR name) is accepted: {costs:?}"
    );
}

#[test]
fn n2_non_listed_tamer_name_rejected_even_with_enough_under() {
    // A Tamer whose name is NOT in the OR-set → never offered, even with plenty of [Hybrid] under.
    let reg = n2_reg();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(tamer_with_under(1, &["N2HYB", "N2HYB", "N2HYB"], "OtherT"));
    g.players[0].hand = vec!["N2MEGA".into()];
    let costs = {
        let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        super::digivolve::line_costs(&sim.reader().digivolve_costs(
            0,
            0,
            1,
            super::LineQuery::PLAIN,
        ))
    };
    assert!(
        costs.is_empty(),
        "an unlisted Tamer name is rejected: {costs:?}"
    );
}

// ════════════════════════════════ N3 — Op::PlaceDigivolutionCardsOnSecurity ════════════════════════════════

static N3_TOP: CardDef = dgm("N3TOP", &[Color::Yellow], 6, 11000);
static N3_UNDER_A: CardDef = dgm("N3UNDERA", &[Color::Yellow], 4, 4000);
static N3_UNDER_B: CardDef = dgm("N3UNDERB", &[Color::Yellow], 5, 6000);

fn n3_reg() -> Registry {
    Registry::new(vec![&N3_TOP, &N3_UNDER_A, &N3_UNDER_B])
}

#[test]
fn n3_under_card_lands_face_down_at_security_bottom() {
    let reg = n3_reg();
    let mut g = main_game();
    // Stack bottom→top: UNDERA(0), UNDERB(1), TOP(2). index 0 = a digivolution card (under the top).
    g.players[0]
        .battle
        .push(stack(1, &["N3UNDERA", "N3UNDERB", "N3TOP"], false));
    g.players[0].security = vec!["SEC-A".into(), "SEC-B".into()]; // existing security (bottom→top order)
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            {
                let card = crate::SelectedUnderCardData::test_selected(1, 0);
                crate::OpData::Simultaneous(
                    crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: card.host(),
                        cards: vec![card],
                        bottom: true,
                    },
                )
            },
            Some(crate::sim::EffectSource::effect(
                "effect",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("op");
    }
    // UNDERA left the stack (TOP + UNDERB remain, UNDERB now a dv-card under TOP).
    let (p, ix) = crate::find_instance(&g, 1).expect("host alive");
    assert_eq!(
        g.players[p].battle[ix]
            .stack()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["N3UNDERB", "N3TOP"],
        "UNDERA was extracted from the stack"
    );
    // The placed card sits at security BOTTOM (index 0), FACE DOWN.
    assert_eq!(
        g.players[0].security.first().map(|s| s.card.as_str()),
        Some("N3UNDERA")
    );
    assert!(
        !g.players[0].security[0].faceup,
        "§3-1-3-5: placed face down"
    );
    assert_eq!(g.players[0].security.len(), 3, "one card added to security");
}

#[test]
fn n3_top_destination_pushes_to_security_top() {
    let reg = n3_reg();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["N3UNDERA", "N3UNDERB", "N3TOP"], false));
    g.players[0].security = vec!["SEC-A".into()];
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            {
                let card = crate::SelectedUnderCardData::test_selected(1, 1);
                crate::OpData::Simultaneous(
                    crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: card.host(),
                        cards: vec![card],
                        bottom: false,
                    },
                )
            },
            Some(crate::sim::EffectSource::effect(
                "effect",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("op");
    }
    assert_eq!(
        g.players[0].security.last().map(|s| s.card.as_str()),
        Some("N3UNDERB"),
        "bottom:false places at the security TOP (tail)"
    );
}

#[test]
fn n3_top_index_and_out_of_range_are_no_ops() {
    let reg = n3_reg();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["N3UNDERA", "N3TOP"], false)); // len 2 → top index is 1
    g.players[0].security = vec!["SEC-A".into()];
    let before = g.players[0].security.len();
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        // stack_index 1 is the TOP (not a dv-card) → no-op.
        sim.apply_op(
            {
                let card = crate::SelectedUnderCardData::test_selected(1, 1);
                crate::OpData::Simultaneous(
                    crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: card.host(),
                        cards: vec![card],
                        bottom: true,
                    },
                )
            },
            Some(crate::sim::EffectSource::effect(
                "effect",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("op");
        // stack_index 9 is out of range → no-op.
        sim.apply_op(
            {
                let card = crate::SelectedUnderCardData::test_selected(1, 9);
                crate::OpData::Simultaneous(
                    crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: card.host(),
                        cards: vec![card],
                        bottom: true,
                    },
                )
            },
            Some(crate::sim::EffectSource::effect(
                "effect",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("op");
        // unknown host → no-op.
        sim.apply_op(
            {
                let card = crate::SelectedUnderCardData::test_selected(999, 0);
                crate::OpData::Simultaneous(
                    crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: card.host(),
                        cards: vec![card],
                        bottom: true,
                    },
                )
            },
            Some(crate::sim::EffectSource::effect(
                "effect",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("op");
    }
    assert_eq!(
        g.players[0].security.len(),
        before,
        "top-index / out-of-range / unknown host = no-op"
    );
    assert_eq!(
        g.players[0].battle[0].stack().len(),
        2,
        "the host stack is untouched by the no-op calls"
    );
}

// ════════════════════════════════ §3 — face-up-bottom-security hand placement ════════════════════════════════

static FU_CARD: CardDef = dgm("FUCARD", &[Color::Green], 3, 3000);

#[test]
fn s3_hand_card_placed_face_up_at_security_bottom() {
    let reg = Registry::new(vec![&FU_CARD]);
    let mut g = main_game();
    g.players[0].hand = vec!["FUCARD".into()];
    g.players[0].security = vec!["SEC-A".into(), "SEC-B".into()];
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::PlaceHandCardOnSecurityTopFacedown {
                player: 0,
                index: 0,
                bottom: true,
                face_up: true,
            },
            Some(crate::sim::EffectSource::effect(
                "effect",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("op");
    }
    assert!(g.players[0].hand.is_empty(), "the card left the hand");
    assert_eq!(
        g.players[0].security.first().map(|s| s.card.as_str()),
        Some("FUCARD")
    );
    assert!(g.players[0].security[0].faceup, "placed FACE UP (§15-14-5)");
}

#[test]
fn s3_face_up_false_stays_face_down() {
    // REVERT-PROOF: the same op WITHOUT face_up keeps the original face-down placement.
    let reg = Registry::new(vec![&FU_CARD]);
    let mut g = main_game();
    g.players[0].hand = vec!["FUCARD".into()];
    g.players[0].security = vec!["SEC-A".into()];
    {
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::PlaceHandCardOnSecurityTopFacedown {
                player: 0,
                index: 0,
                bottom: true,
                face_up: false,
            },
            Some(crate::sim::EffectSource::effect(
                "effect",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("op");
    }
    assert!(
        !g.players[0].security[0].faceup,
        "face_up:false → face down (§3-1-3-5)"
    );
}

// ════════════════════════════════ §3 — source-relative DP-threshold board grant ════════════════════════════════

// A source carrying "[All Turns] all of the OPPONENT's Digimon with DP ≤ this Digimon's gain
// Restrict(AttackPlayers)" via the new SourceDpThresholdGrant.
static DPGRANT_SOURCE: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::SourceDpThresholdGrant {
            grants: &[Modifier::Restrict(Restriction::AttackPlayers)],
        },
    }],
    ..dgm("DPSRC", &[Color::Green], 5, 8000)
};
static DP_LOW: CardDef = dgm("DPLOW", &[Color::Red], 4, 5000); // ≤ 8000 → restricted
static DP_HIGH: CardDef = dgm("DPHIGH", &[Color::Red], 6, 11000); // > 8000 → NOT restricted

#[test]
fn s3_source_dp_threshold_grant_restricts_only_le_dp_opponents() {
    let reg = Registry::new(vec![&DPGRANT_SOURCE, &DP_LOW, &DP_HIGH]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["DPSRC"], false)); // source (8000 DP)
    g.players[1].battle.push(stack(2, &["DPLOW"], false)); // 5000 ≤ 8000
    g.players[1].battle.push(stack(3, &["DPHIGH"], false)); // 11000 > 8000
    // The ≤-DP opponent is restricted from attacking players; the higher-DP one is NOT.
    assert!(
        crate::collect_modifiers(&g, &reg, 2)
            .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
        "DP ≤ source → granted Restrict(AttackPlayers)"
    );
    assert!(
        !crate::collect_modifiers(&g, &reg, 3)
            .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
        "DP > source → NOT granted (source-relative threshold)"
    );
}

#[test]
fn s3_source_dp_threshold_grant_tracks_live_source_dp() {
    // REVERT-PROOF / live-compare: drop the SOURCE's DP below the high opponent via a buff so the
    // high opponent is no longer ≤ source — it stays unrestricted; the low one stays restricted.
    let reg = Registry::new(vec![&DPGRANT_SOURCE, &DP_LOW, &DP_HIGH]);
    let mut g = main_game();
    let mut src = stack(1, &["DPSRC"], false);
    // -4000 DP buff on the source → effective 4000. Now DPLOW (5000) is > source, DPHIGH (11000) too.
    src.buffs.push(Buff::rule(
        BuffKind::Dp(-4000),
        crate::DurationData::Permanent,
    ));
    g.players[0].battle.push(src);
    g.players[1].battle.push(stack(2, &["DPLOW"], false)); // 5000 > 4000 now
    assert!(
        !crate::collect_modifiers(&g, &reg, 2)
            .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
        "after the source DP drop, the 5000 opponent is > source → no longer restricted"
    );
}
