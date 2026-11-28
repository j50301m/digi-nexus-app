//! (BT19) — engine-mechanism tests. Each drives the REAL engine path and FAILS if the
//! mechanism is reverted (no fixture masks the logic):
//!   N1  DP-deletion-cap "maximum" augmentation — REUSE of `Modifier::DpDeletionCapBonus` +
//!       `common::dp_deletion_cap_bonus` (the BT9/BT17 X-Antibody mechanism; Q3060/Q3061 = Q1799/Q1801).
//!   N2  face-up bottom security from trash / field — `Op::{ToSecurityFromTrash,FieldToSecurity}
//!       { face_up }` (hand source already covered by `Op::PlaceHandCardOnSecurityTopFacedown`).
//!   N3  `When::OptionTrashedFromBattle` broadcast (fired at `Sim::trash_instance` for an in-battle
//!       Option) + `Op::PlaceOptionFromHandInBattle`.
//!   N4  A Tamer pays Suspend during Would to permit Trash materials for this DigiXros.
//!   N5  granted "＜Alliance＞ twice" — `BuffKind::AllianceExtra` makes `alliance_step` pump twice.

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

const fn option(number: &'static str, colors: &'static [Color]) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Option,
        colors,
        play_cost: CardNumber::new(1),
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
    g.memory = 5;
    g.next_iid = 50;
    g
}

// ════════════════════════════════ N1 — DP-deletion-cap bonus (REUSE) ════════════════════════════════

// A provider Digimon carrying the BT9/BT17 X-Antibody "[Your Turn] add 2000 to the max DP a
// DP-based deletion can choose" persistent — exactly the BT19 007/009/011 contributors' shape.
static CAP_PROVIDER: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::DpDeletionCapBonus {
                amount: 2000,
                scope: DpDeletionCapScope::ThisDigimon,
            }]
        }),
    }],
    ..dgm("CAPPROV", &[Color::Blue], 5, 6000)
};
static CAP_PLAIN: CardDef = dgm("CAPPLAIN", &[Color::Blue], 5, 6000);

#[test]
fn n1_dp_deletion_cap_bonus_sums_provider_modifiers() {
    let reg = Registry::new(vec![&CAP_PROVIDER, &CAP_PLAIN]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["CAPPROV"], false));
    // The provider surfaces `DpDeletionCapBonus(2000)` through the one `collect_modifiers`.
    assert!(
        crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::DpDeletionCapBonus {
            amount: 2000,
            scope: DpDeletionCapScope::ThisDigimon
        }),
        "provider contributes DpDeletionCapBonus(2000)"
    );
    // Synthetic ThisDigimon provider: only its actual resolving host receives the increase.
    let ctx = Ctx::new(
        &g,
        &reg,
        None,
        None,
        0,
        crate::LiveEvent::TurnEnded,
        When::Main,
        None,
        None,
        None,
        &[],
        0,
    )
    .with_rules_source(Some(
        super::EffectSource::effect("CAPPROV", super::BoxIdx::Effect(0)).on_instance(Some(1)),
    ));

    assert_eq!(
        ctx.dp_deletion_cap_bonus(),
        2000,
        "helper returns the +2000 cap bonus"
    );
}

#[test]
fn n1_dp_deletion_cap_bonus_zero_without_provider() {
    let reg = Registry::new(vec![&CAP_PROVIDER, &CAP_PLAIN]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["CAPPLAIN"], false));
    let ctx = Ctx::new(
        &g,
        &reg,
        None,
        None,
        0,
        crate::LiveEvent::TurnEnded,
        When::Main,
        None,
        None,
        None,
        &[],
        0,
    );
    assert_eq!(
        ctx.dp_deletion_cap_bonus(),
        0,
        "no provider → 0 (Q3061: a '≤ this Digimon's DP' pick is NOT widened)"
    );
}

// ════════════════════════════════ N2 — face-up bottom security ════════════════════════════════

static SEC_CARD: CardDef = dgm("SECCARD", &[Color::Green], 3, 3000);
static SEC_EGG: CardDef = dgm("SECEGG", &[Color::Green], 2, 1000);

#[test]
fn n2_trash_to_security_face_up_bottom() {
    let reg = Registry::new(vec![&SEC_CARD]);
    let mut g = main_game();
    g.players[0].trash = vec!["SECCARD".into()];
    g.players[0].security = vec!["EXIST".into()];
    {
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::ToSecurityFromTrash {
                player: 0,
                index: 0,
                top: false,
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
    assert!(g.players[0].trash.is_empty(), "card left the trash");
    assert_eq!(
        g.players[0].security.first().map(|s| s.card.as_str()),
        Some("SECCARD"),
        "placed at the BOTTOM (index 0)"
    );
    assert!(
        g.players[0].security[0].faceup,
        "placed FACE UP (§3-1-3-5 / §15-14-5)"
    );
}

#[test]
fn n2_trash_to_security_face_up_false_stays_face_down() {
    // REVERT-PROOF: face_up:false keeps the original face-down placement.
    let reg = Registry::new(vec![&SEC_CARD]);
    let mut g = main_game();
    g.players[0].trash = vec!["SECCARD".into()];
    {
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::ToSecurityFromTrash {
                player: 0,
                index: 0,
                top: false,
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

#[test]
fn n2_field_to_security_face_up_trashes_undercards() {
    let reg = Registry::new(vec![&SEC_CARD, &SEC_EGG]);
    let mut g = main_game();
    // A battle Digimon with one under-card (SECEGG) and the top SECCARD.
    g.players[0]
        .battle
        .push(stack(1, &["SECEGG", "SECCARD"], false));
    {
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::FieldToSecurity {
                iid: 1,
                top: false,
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
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "instance left the field"
    );
    assert_eq!(
        g.players[0].security.first().map(|s| s.card.as_str()),
        Some("SECCARD"),
        "top card lands at security bottom"
    );
    assert!(g.players[0].security[0].faceup, "placed FACE UP");
    assert!(
        g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"SECEGG".to_string()),
        "§4-7-8: the under-card was trashed"
    );
}

// ════════════════════════════════ N3 — option trashed-from-battle + place-from-hand ════════════════════════════════

static OPT: CardDef = option("OPTCARD", &[Color::Blue]);
// A reactor that gains 1 memory whenever an Option is trashed from the battle area.
static OPT_REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::OptionTrashedFromBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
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
    ..dgm("OPTREACT", &[Color::Blue], 4, 4000)
};

#[test]
fn n3_trashing_in_battle_option_fires_reactor() {
    let reg = Registry::new(vec![&OPT, &OPT_REACTOR]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0].battle.push(stack(1, &["OPTREACT"], false)); // the reactor
    g.players[0]
        .battle
        .push(stack(2, &["OPTCARD"], false).with_effect_placement()); // the in-battle Option
    {
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::TrashOptionInBattle { iid: 2 },
            Some(crate::sim::EffectSource::effect(
                "effect",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("op");
        sim.settle().expect("settle");
    }
    assert!(
        crate::find_instance(&g, 2).is_none(),
        "the in-battle Option was trashed"
    );
    assert_eq!(
        g.memory, 1,
        "the OptionTrashedFromBattle reactor gained 1 memory for p0"
    );
}

#[test]
fn n3_trashing_a_digimon_does_not_fire_the_option_reactor() {
    // REVERT-PROOF / gate: the reactor must fire ONLY for an Option, not a Digimon stray that also
    // routes through `trash_instance`.
    let reg = Registry::new(vec![&OPT, &OPT_REACTOR]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0].battle.push(stack(1, &["OPTREACT"], false));
    g.players[0].battle.push(stack(2, &["OPTREACT"], false)); // a Digimon, not an Option
    {
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::TrashOptionInBattle { iid: 2 },
            Some(crate::sim::EffectSource::effect(
                "effect",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("op");
        sim.settle().expect("settle");
    }
    assert_eq!(
        g.memory, 0,
        "a trashed Digimon does NOT fire OptionTrashedFromBattle"
    );
}

#[test]
fn n3_place_option_from_hand_in_battle() {
    let reg = Registry::new(vec![&OPT]);
    let mut g = main_game();
    g.players[0].hand = vec!["OPTCARD".into()];
    {
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::PlaceOptionFromHandInBattle {
                player: 0,
                hand_index: 0,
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
    assert!(g.players[0].hand.is_empty(), "the Option left the hand");
    assert!(
        g.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top() == Some(&"OPTCARD".to_string())),
        "the Option is now a battle-area instance"
    );
}

// ════════════════════════════════ N4 — trash DigiXros materials via Tamer ════════════════════════════════

const fn xros4() -> CardDef {
    CardDef {
        number: "XROS4",
        name: "XROS4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(3),
        digixros: &[XrosReq {
            materials: &[
                XrosMaterialSpec {
                    name: crate::NameRequirement::Exact(&["MATA"]),
                    ..XrosMaterialSpec::EMPTY
                },
                XrosMaterialSpec {
                    name: crate::NameRequirement::Exact(&["MATB"]),
                    ..XrosMaterialSpec::EMPTY
                },
            ],
            cost_reduction: 0,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    }
}
static XROS4: CardDef = xros4();
static MATA: CardDef = dgm("MATA", &[Color::Red], 3, 2000);
static MATB: CardDef = dgm("MATB", &[Color::Red], 3, 2000);
static TRASH_PERMIT_TAMER: CardDef = CardDef {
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
                static GATE: PromptRef =
                    PromptRef::new("Permit?", "許可する？", "允許？", "允许？");
                Ok(if ctx.activation_gate(&GATE)? {
                    crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Suspend {
                            iid: ctx.self_iid.clone().expect("Tamer source"),
                        }],
                        replace: crate::ReplaceData::PermitDigiXros {
                            members: vec![0],
                            reduction: 0,
                            under_tamer: 0,
                            trash: usize::MAX,
                        },
                    })
                } else {
                    crate::OutcomeData::Nothing
                })
            },
        },
    )],
    ..tamer("TPERMIT", &[Color::Red])
};
static PLAIN_TAMER4: CardDef = tamer("PLAIN4", &[Color::Red]);

fn n4_reg() -> Registry {
    Registry::new(vec![
        &XROS4,
        &MATA,
        &MATB,
        &TRASH_PERMIT_TAMER,
        &PLAIN_TAMER4,
    ])
}

#[test]
fn n4_trash_material_legal_via_permitting_tamer_suspends_it() {
    let reg = n4_reg();
    let mut g = main_game();
    g.players[0].hand = vec!["XROS4".into(), "MATA".into()]; // XROS4 idx 0, MATA idx 1
    g.players[0].trash = vec!["MATB".into()]; // trash material at idx 0
    g.players[0].battle.push(stack(1, &["TPERMIT"], false)); // the permitting Tamer
    {
        let answers = [Answer::Bool(true)];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        sim.digixros(
            0,
            0,
            &[
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Trash(0),
            ],
        )
        .expect("no pause");
    }
    // The DigiXros was performed: a new XROS4 with MATA + MATB underneath.
    let xros = g.players[0]
        .battle
        .iter()
        .find(|i| i.stack_top() == Some(&"XROS4".to_string()))
        .expect("XROS4 played");
    assert_eq!(xros.stack().len(), 3, "XROS4 on top of its 2 materials");
    assert!(xros.stack().contains(&"MATA".to_string()));
    assert!(xros.stack().contains(&"MATB".to_string()));
    assert_eq!(g.memory, 2, "the full cost was paid once");
    assert!(g.players[0].hand.is_empty());
    assert!(
        g.players[0].trash.is_empty(),
        "the trash material was consumed"
    );
    // The permitting Tamer was SUSPENDED as the cost.
    let t = g.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("Tamer still on field");
    assert!(
        t.suspended,
        "the permitting Tamer was suspended as the cost"
    );
}

#[test]
fn n4_trash_material_illegal_without_permitting_tamer() {
    // A plain Tamer grants no permission; the failed incoming card returns to the hand tail.
    let reg = n4_reg();
    let mut g = main_game();
    g.players[0].hand = vec!["XROS4".into(), "MATA".into()];
    g.players[0].trash = vec!["MATB".into()];
    g.players[0].battle.push(stack(1, &["PLAIN4"], false)); // no permission
    g.ensure_card_ids();
    let mut expected = g.clone();
    expected.players[0].hand.rotate_left(1);
    let snapshot = serde_json::to_string(&expected).expect("serialize");
    {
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
    }
    let after = serde_json::to_string(&g).expect("serialize");
    assert_eq!(
        snapshot, after,
        "without permission, only the incoming card returns to the hand tail"
    );
}

// ════════════════════════════════ N5 — granted ＜Alliance＞ twice ════════════════════════════════

static ALNC_ATK: CardDef = CardDef {
    properties: &[Property::Alliance],
    ..dgm("ALNCATK", &[Color::Red], 5, 3000)
};
static ALNC_ALLY: CardDef = dgm("ALNCALLY", &[Color::Red], 3, 2000);

fn n5_reg() -> Registry {
    Registry::new(vec![&ALNC_ATK, &ALNC_ALLY])
}

#[test]
fn n5_alliance_extra_pumps_twice() {
    let reg = n5_reg();
    let mut g = main_game();
    g.current_attack = Some(crate::AttackState::declared(
        1,
        1,
        crate::AttackTargetData::Player,
    ));
    // Attacker (iid 1) with ＜Alliance＞ + a turn-long AllianceExtra(1); two eligible allies (2, 3).
    let mut atk = stack(1, &["ALNCATK"], false);
    atk.buffs.push(Buff::rule(
        BuffKind::AllianceExtra(1),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(atk);
    g.players[0].battle.push(stack(2, &["ALNCALLY"], false));
    g.players[0].battle.push(stack(3, &["ALNCALLY"], false));
    let base = crate::effective_dp(&g, &reg, 1);
    {
        // Two pumps → two ally picks consumed (ally 2 then ally 3).
        let answers = [
            Answer::Number(2),
            Answer::Iids(vec![2]),
            Answer::Iids(vec![3]),
        ];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        sim.emit_attacking(1, crate::AttackTargetData::Player, 0)
            .expect("declared triggers");
        sim.settle().expect("two independent keyword copies");
    }
    assert!(
        g.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .unwrap()
            .suspended,
        "first ally suspended"
    );
    assert!(
        g.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .unwrap()
            .suspended,
        "second ally suspended (＜Alliance＞ fired twice)"
    );
    // DP added twice (each ally's 2000 DP snapshot).
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        base + 4000,
        "both allies' DP added to the attacker"
    );
    // Both granted copies remain available until their duration ends.
    assert!(
        g.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap()
            .buffs
            .iter()
            .any(|b| matches!(b.kind, BuffKind::AllianceExtra(_))),
        "the AllianceExtra grant remains for its duration"
    );
}

#[test]
fn n5_plain_alliance_pumps_once() {
    // REVERT-PROOF: WITHOUT the extra grant, ＜Alliance＞ fires exactly once — only one ally suspends.
    let reg = n5_reg();
    let mut g = main_game();
    g.current_attack = Some(crate::AttackState::declared(
        1,
        1,
        crate::AttackTargetData::Player,
    ));
    g.players[0].battle.push(stack(1, &["ALNCATK"], false)); // no AllianceExtra buff
    g.players[0].battle.push(stack(2, &["ALNCALLY"], false));
    g.players[0].battle.push(stack(3, &["ALNCALLY"], false));
    let base = crate::effective_dp(&g, &reg, 1);
    {
        let answers = [Answer::Iids(vec![2])];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        sim.alliance_step(1, 0).expect("no pause");
        // The accepted pump announces itself — the ally's suspend and the DP
        // pump need a "who did this" line in the log. Revert the KeywordActivated emit in
        // `alliance_pump_once` → fails.
        assert!(
            sim.events.iter().any(|ev| matches!(
                ev,
                ClientEvent::KeywordActivated {
                    card,
                    keyword: Kw::Alliance,
                    ..
                } if card.card.as_deref() == Some("ALNCATK")
            )),
            "an accepted <Alliance> logs a KeywordActivated naming the attacker; got {:?}",
            sim.events
        );
    }
    assert!(
        g.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .unwrap()
            .suspended,
        "the one ally suspended"
    );
    assert!(
        !g.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .unwrap()
            .suspended,
        "the SECOND ally is NOT suspended (plain ＜Alliance＞ fires once)"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        base + 2000,
        "only one ally's DP added"
    );
}
