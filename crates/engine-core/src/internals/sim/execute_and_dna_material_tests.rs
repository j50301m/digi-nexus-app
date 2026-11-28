//! (BT20) — engine-mechanism tests. Each drives the REAL engine path and FAILS if the
//! mechanism is reverted (no fixture masks the logic):
//!   N1  ＜Execute＞ (§16-38): an end-of-turn attack that may target an UNSUSPENDED opponent Digimon
//!       and deletes the attacker after the attack; does NOT fire on the opponent's turn.
//!   N2  ＜Scapegoat＞ (§16-32): prevent a non-own-effect deletion by deleting ANOTHER of your Digimon;
//!       does NOT trigger vs the controller's OWN delete effect.
//!   N3  ＜Partition (cards)＞ (§16-29): on a non-battle, non-own-effect leave, play 1 of each specified
//!       under-card for free (all-or-nothing).
//!   N4  Restriction::OnPlayEffects (§15-1-3): a restricted Digimon/Tamer can't activate [On Play];
//!       Restriction::Unsuspend keeps a Tamer suspended.
//!   N5  Op::FlipSecurityFaceUp (Q4370): flips the TOPMOST face-down security card face up; a second
//!       flip with the top already up reveals the next face-down card down the stack.
//!   N6  Event::SecurityChecked.face_up + When::WhenYouCheckFaceUpSecurity: a face-up check fires both
//!       the checker's own SecurityChecked self-trigger AND a board observer on another own Digimon; a
//!       face-DOWN check fires neither face-up-gated reactor.
//!   N7  CardDef::dna_treat_as: a material "also treated as Lv.X [Name] for [Target]'s DNA digivolution"
//!       satisfies the target's color+level DNA line (and the ＜Blast DNA＞ name line); a plain Lv.6 does not.
//!   N8  board-wide would-leave DNA rescue + Event::WouldLeave.kind: Paildramon-deleted / Dinobeemon-returned
//!       trigger a DNA digivolve into ID:DM in hand; a leaver consumed as DNA material is not double-processed.
//!   N9  source-play-cost digivolve line (BT20-101 sentinel): a Lv.6 [Vortex Warriors] source with printed
//!       play_cost ≥ 10 satisfies the cost-1 line; play_cost 9 or non-[Vortex Warriors] does not.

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

// ════════════════════════════════ N1 — ＜Execute＞ (§16-38) ════════════════════════════════

// A printed ＜Execute＞ Digimon (7000 DP) and a LOW-DP opponent so the battle is decisive.
static EXEC: CardDef = CardDef {
    properties: &[Property::Execute],
    ..dgm("EXEC", &[Color::Purple], 5, 7000)
};
static SMALL: CardDef = dgm("SMALL", &[Color::Red], 3, 2000);

#[test]
fn n1_execute_attacks_unsuspended_opponent_and_self_deletes() {
    let reg = Registry::new(vec![&EXEC, &SMALL]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["EXEC"], false)); // controller's ＜Execute＞ Digimon
    g.players[1].battle.push(stack(2, &["SMALL"], false)); // opponent's UNSUSPENDED Digimon
    // legal_attack_targets = [Player, Digimon(2)]; labels = [decline, player, "2"]. Mode 2 picks the
    // UNSUSPENDED Digimon (index 1 of targets) — impossible WITHOUT `allow_unsuspended_target`
    // (targets would be [Player] only → mode 2 out of range → re-raise → expect() panics = revert-proof).
    let answers = [Answer::Number(2)];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.queue_end_turn_keywords(0)
        .expect("queue end-turn keywords");
    sim.settle().expect("resolve end-turn keywords");
    let attack_ids: Vec<u64> = sim
        .events
        .iter()
        .filter_map(|event| match event {
            ClientEvent::AttackDeclared { attack_id, .. }
            | ClientEvent::Deleted { attack_id, .. } => *attack_id,
            _ => None,
        })
        .collect();
    assert_eq!(
        attack_ids,
        vec![1, 1, 1],
        "deleting the battle target and the ＜Execute＞ attacker belong to the same attack"
    );
    drop(sim);
    assert!(
        crate::find_instance(&g, 2).is_none(),
        "the unsuspended opponent Digimon was attacked and deleted in battle"
    );
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "§16-38: the ＜Execute＞ Digimon is deleted after the attack"
    );
}

#[test]
fn n1_execute_does_not_fire_on_opponents_turn() {
    let reg = Registry::new(vec![&EXEC, &SMALL]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["EXEC"], false));
    g.players[1].battle.push(stack(2, &["SMALL"], false));
    // The opponent (player 1) ending their turn runs `execute_step(1)` — it scans players[1] only,
    // so player 0's ＜Execute＞ Digimon is NOT offered an attack and is NOT deleted.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.queue_end_turn_keywords(1)
        .expect("queue end-turn keywords");
    sim.settle().expect("resolve end-turn keywords");
    assert!(
        crate::find_instance(&g, 1).is_some(),
        "the ＜Execute＞ Digimon survives — it does not fire on the opponent's turn"
    );
    assert!(
        crate::find_instance(&g, 2).is_some(),
        "the opponent's Digimon is untouched on its own turn"
    );
}

// ════════════════════════════════ N2 — ＜Scapegoat＞ (§16-32) ════════════════════════════════

static SCAPEGOAT_DGM: CardDef = CardDef {
    properties: &[Property::Scapegoat],
    ..dgm("SCAPE", &[Color::Purple], 6, 12000)
};
static ALLY: CardDef = dgm("ALLY", &[Color::Purple], 4, 4000);

#[test]
fn n2_scapegoat_prevents_opponent_delete_by_sacrificing_another_own_digimon() {
    // Player 0's ＜Scapegoat＞ Digimon (iid 1) is deleted by the OPPONENT's effect (`by_player = 1`).
    // §16-32: the controller may delete 1 of their OTHER Digimon (iid 3) to prevent it.
    let reg = Registry::new(vec![&SCAPEGOAT_DGM, &ALLY]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["SCAPE"], false));
    g.players[0].battle.push(stack(3, &["ALLY"], false)); // the sacrifice
    let answers = [Answer::Iids(vec![3])]; // pick the ally as the ＜Scapegoat＞ sacrifice
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    let deleted = sim
        .delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(!deleted, "§16-32: the deletion was PREVENTED");
    assert!(
        crate::find_instance(&g, 1).is_some(),
        "the ＜Scapegoat＞ Digimon survives"
    );
    assert!(
        crate::find_instance(&g, 3).is_none(),
        "the sacrificed OTHER Digimon was deleted to pay the cost"
    );
}

#[test]
fn n2_scapegoat_does_not_trigger_vs_controllers_own_effect() {
    // The SAME board, but player 0 deletes their own ＜Scapegoat＞ Digimon by THEIR OWN effect
    // (`by_player = 0`). §16-32 fires only "OTHER THAN by one of your effects" → no prevention; the
    // ＜Scapegoat＞ Digimon is deleted and the ally is untouched (no sacrifice prompt consumed).
    let reg = Registry::new(vec![&SCAPEGOAT_DGM, &ALLY]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["SCAPE"], false));
    g.players[0].battle.push(stack(3, &["ALLY"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let deleted = sim
        .delete(1, Cause::Effect, Some(0), None, 0)
        .expect("delete");
    assert!(
        deleted,
        "by your OWN effect → ＜Scapegoat＞ doesn't fire → deleted"
    );
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "the ＜Scapegoat＞ Digimon is deleted by its controller's own effect"
    );
    assert!(
        crate::find_instance(&g, 3).is_some(),
        "the ally is untouched — no ＜Scapegoat＞ sacrifice"
    );
}

// Triage (review lens 1 P2): the "prevented" log event must fire only when the
// sacrifice actually resolves. Here the chosen sacrifice carries ＜Evade＞ and its controller
// accepts — the sacrifice SURVIVES, §15-7-2 denies the prevention, and the ＜Scapegoat＞ holder
// is deleted. Reverting the emit back to before the sacrifice delete logs a phantom
// "SCAPE prevented" activation → this fails.
static ALLY_EVADE: CardDef = CardDef {
    properties: &[Property::Evade],
    ..dgm("ALLYEV", &[Color::Purple], 4, 4000)
};

#[test]
fn n2_scapegoat_failed_sacrifice_logs_no_phantom_prevent() {
    let reg = Registry::new(vec![&SCAPEGOAT_DGM, &ALLY_EVADE]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["SCAPE"], false));
    g.players[0].battle.push(stack(3, &["ALLYEV"], false));
    // pick the ＜Evade＞ ally as the sacrifice, then accept ITS evade (the sacrifice survives).
    let answers = [Answer::Iids(vec![3]), Answer::Bool(true)];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    let deleted = sim
        .delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    let prevent_sources: Vec<Option<String>> = sim
        .events
        .iter()
        .filter_map(|ev| match ev {
            ClientEvent::EffectActivated {
                source,
                timing: Some(EffectTiming::Prevent),
                ..
            } => Some(source.card.clone()),
            _ => None,
        })
        .collect();
    assert!(
        deleted,
        "the sacrifice evaded → §15-7-2 denies the ＜Scapegoat＞ prevention → deleted"
    );
    assert!(
        crate::find_instance(&g, 3).is_some(),
        "the ＜Evade＞ sacrifice survived (suspended, not deleted)"
    );
    assert!(
        !prevent_sources.contains(&Some("SCAPE".to_string())),
        "no phantom ＜Scapegoat＞ prevent line for a prevention that never happened; got {prevent_sources:?}"
    );
    assert!(
        prevent_sources.contains(&Some("ALLYEV".to_string())),
        "the sacrifice's own accepted ＜Evade＞ still logs its (real) prevent; got {prevent_sources:?}"
    );
}

// ════════════════════════════════ N3 — ＜Partition (cards)＞ (§16-29) ════════════════════════════════

static YEL6: CardDef = dgm("YEL6", &[Color::Yellow], 6, 11000);
static GRN6: CardDef = dgm("GRN6", &[Color::Green], 6, 11000);
// ＜Partition (Yellow Lv.6 & Green/Black Lv.6)＞ — a colour-OR-set + level matcher per slot.
static PART: CardDef = CardDef {
    properties: &[Property::Partition {
        specs: &[
            PartitionSpec {
                colors: &[Color::Yellow],
                level: Some(6),
                name: None,
            },
            PartitionSpec {
                colors: &[Color::Green, Color::Black],
                level: Some(6),
                name: None,
            },
        ],
    }],
    ..dgm("PART", &[Color::Yellow, Color::Green], 7, 15000)
};

fn n3_reg() -> Registry {
    Registry::new(vec![&YEL6, &GRN6, &PART])
}

#[test]
fn n3_partition_plays_one_of_each_under_card_for_free_on_non_battle_non_own_leave() {
    // ＜Partition＞ Digimon (iid 1) with a Yellow Lv.6 + Green Lv.6 in its digivolution cards, deleted
    // by the OPPONENT's effect (non-battle, non-own). §16-29: play 1 of each specified under-card free.
    let reg = n3_reg();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["YEL6", "GRN6", "PART"], false)); // top = PART, under = YEL6, GRN6
    let answers = [Answer::Indices(vec![0, 1])]; // accept the all-or-nothing ＜Partition＞ play
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
    sim.delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete");
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "the ＜Partition＞ Digimon still leaves (§16-29 is non-preventing)"
    );
    // The two specified under-cards were played as fresh battle Digimon (next_iid 50, 51).
    let battle = &g.players[0].battle;
    assert_eq!(
        battle.len(),
        2,
        "both specified under-cards were played for free"
    );
    let names: Vec<&str> = battle
        .iter()
        .filter_map(|i| i.stack_top().map(|c| c.as_str()))
        .collect();
    assert!(
        names.contains(&"YEL6") && names.contains(&"GRN6"),
        "exactly the Yellow Lv.6 and Green Lv.6 specified cards were played, got {names:?}"
    );
}

#[test]
fn n3_partition_does_not_fire_on_battle_leave() {
    // The SAME board, but the leave is a BATTLE loss (§16-29 carve-out) → ＜Partition＞ does not fire,
    // the under-cards are trashed with the host (no free play). No yes/no answer consumed.
    let reg = n3_reg();
    let mut g = main_game();
    g.players[0]
        .battle
        .push(stack(1, &["YEL6", "GRN6", "PART"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.delete(1, Cause::Battle, None, None, 0).expect("delete");
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "host deleted in battle"
    );
    assert!(
        g.players[0].battle.is_empty(),
        "§16-29 does not fire on a battle leave → nothing played"
    );
}

// ════════════════════ N4 — Restriction::OnPlayEffects (§15-1-3) + Unsuspend-on-Tamer ════════════════════

// An [On Play] that gains 2 memory for its controller — an observable side effect of activation.
static ONPLAY_GAIN: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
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
    ..dgm("ONPLAY", &[Color::Yellow], 4, 4000)
};
// The same [On Play] on a TAMER (Q4718: the restriction names "Digimon or Tamers").
static ONPLAY_TAMER: CardDef = CardDef {
    number: "ONPLAYT",
    name: "ONPLAYT",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    effects: &[Effect::new(
        When::OnPlay,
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

fn restrict_buff(r: Restriction) -> Buff {
    Buff::rule(BuffKind::Restrict(r), crate::DurationData::Permanent)
}

#[test]
fn n4_onplayeffects_blocks_a_restricted_digimons_on_play() {
    // iid 1 is restricted (OnPlayEffects), iid 2 is NOT. Both fire `Event::Played`; only iid 2's
    // [On Play] runs → memory gains 2 once. Revert the gate ⇒ iid 1 also gains ⇒ memory 4 ⇒ fail.
    let reg = Registry::new(vec![&ONPLAY_GAIN]);
    let mut g = main_game();
    g.memory = 0;
    let mut restricted = stack(1, &["ONPLAY"], false);
    restricted
        .buffs
        .push(restrict_buff(Restriction::OnPlayEffects));
    g.players[0].battle.push(restricted);
    g.players[0].battle.push(stack(2, &["ONPLAY"], false)); // unrestricted control
    for origin in 0..3 {
        let mut game = g.clone();
        let mut sim = crate::sim::Sim::new(&mut game, &reg, &[]);
        let event = |iid| crate::LiveEvent::Played {
            play: Box::new(crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                iid,
                player: 0,
                card: "ONPLAY".into(),
                facts: None,
                is_digimon: true,
                is_tamer: false,
                from_zone: Some(PlayedFrom::Hand),
                by_effect: origin == 2,
                by_decode: false,
                material_count: (origin == 1).then_some(2),
            })),
        };
        sim.emit_trigger(event(2), 0).unwrap(); // control: runs
        sim.emit_trigger(event(1), 0).unwrap(); // restricted: suppressed
        sim.settle().expect("settle");
        assert_eq!(
            game.memory, 2,
            "only the unrestricted subject runs, for ordinary, DigiXros, and effect play"
        );
    }
}

#[test]
fn n4_onplayeffects_blocks_a_restricted_tamers_on_play() {
    // The restriction names "Digimon or Tamers" (Q4718) — a restricted TAMER likewise can't activate
    // its [On Play]. iid 1 restricted Tamer (no gain), iid 2 unrestricted Tamer (gains 2).
    let reg = Registry::new(vec![&ONPLAY_TAMER]);
    let mut g = main_game();
    g.memory = 0;
    let mut restricted = stack(1, &["ONPLAYT"], false);
    restricted
        .buffs
        .push(restrict_buff(Restriction::OnPlayEffects));
    g.players[0].battle.push(restricted);
    g.players[0].battle.push(stack(2, &["ONPLAYT"], false));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.emit_trigger(crate::LiveEvent::InvokedOnPlay { iid: 1 }, 0)
        .unwrap(); // restricted Tamer: suppressed
    sim.emit_trigger(crate::LiveEvent::InvokedOnPlay { iid: 2 }, 0)
        .unwrap(); // unrestricted Tamer: runs
    sim.settle().expect("settle");
    assert_eq!(
        g.memory, 2,
        "the restricted TAMER's [On Play] was suppressed; only the unrestricted Tamer gained memory"
    );
}

#[test]
fn n4_unsuspend_restriction_keeps_a_tamer_suspended() {
    // Q4718: Chaosmon also bars "their Digimon or Tamers from unsuspending". The turn-player unsuspend
    // sweep iterates the WHOLE battle vec (Tamers included), so a suspended Tamer carrying
    // `Restriction::Unsuspend` stays suspended through its owner's unsuspend phase.
    let reg = Registry::new(vec![&ONPLAY_TAMER]);
    let mut g = main_game();
    g.turn = 0;
    g.phase = Phase::Unsuspend;
    let mut tamer = stack(1, &["ONPLAYT"], true); // a SUSPENDED Tamer
    tamer.buffs.push(restrict_buff(Restriction::Unsuspend));
    g.players[0].battle.push(tamer);
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.advance_phase()
        .expect("advance through the unsuspend phase");
    assert!(
        g.players[0].battle[0].suspended,
        "Restriction::Unsuspend keeps the TAMER suspended through the unsuspend sweep"
    );
}

// ═══════ P2-1 — player-scoped OnPlay lock (cant_on_play_effects_by, BT20-037 Q4348) ═══════

// An [On Play] Digimon that gains its controller +2 memory — the lock probe (play cost 3 via `dgm`).
static ONPLAY_PROBE: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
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
    ..dgm("ONPLAY", &[Color::Red], 3, 3000)
};

// Q4348: a card the locked player PLAYS LATER (a BRAND-NEW iid that never carried the per-instance
// `Restriction::OnPlayEffects` grant) is STILL denied its [On Play] by the player-scoped
// `cant_on_play_effects_by` lock — checked at the same `Event::Played` choke. The control case (no
// lock) proves the probe's [On Play] is genuinely wired, so the difference is solely the gate. Revert
// the player-scoped branch in `emit_trigger` → the [On Play] +2 fires → the locked assertion fails.
#[test]
fn p2_1_player_scoped_lock_blocks_a_later_played_card() {
    let reg = Registry::new(vec![&ONPLAY_PROBE]);
    // Control: no lock → the freshly played card's [On Play] +2 DOES fire (3 cost paid, then +2).
    let mut g = main_game();
    g.players[0].hand = vec!["ONPLAY".into()];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    assert_eq!(
        crate::memory_from(e.committed(), 0),
        before - 3 + 2,
        "control: without the lock the [On Play] +2 fires (cost 3 paid)"
    );
    // Locked: p0 (the turn player) can't activate [On Play] this turn → the SAME play pays the cost
    // but the [On Play] +2 is suppressed even though this is a fresh instance the lock never touched.
    let mut g = main_game();
    g.players[0].hand = vec!["ONPLAY".into()];
    g.cant_on_play_effects_by = Some(0);
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle
    );
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack() == vec!["ONPLAY".to_string()]),
        "the card was still played (only its [On Play] is suppressed)"
    );
    assert_eq!(
        crate::memory_from(c, 0),
        before - 3,
        "the player-scoped lock suppresses the late-played card's [On Play] +2 (only cost 3 paid)"
    );
}

// ════════════════════════════ N5 — Op::FlipSecurityFaceUp (Q4370) ════════════════════════════

#[test]
fn n5_flip_reveals_topmost_face_down_then_the_next() {
    let reg = Registry::new(vec![]);
    let mut g = main_game();
    // security Vec: index 0 = bottom, tail = TOP (the §13 check side / `push`/`pop` end).
    g.players[1].security = vec![
        SecCard::down("S-BOTTOM".into()),
        SecCard::down("S-MID".into()),
        SecCard::down("S-TOP".into()),
    ];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // First flip: the TOP (tail) face-down card is revealed.
    sim.apply_op(crate::OpData::FlipSecurityFaceUp { player: 1 }, None, 0, 0)
        .expect("flip");
    // P2-2 (Goal 3): the reveal emits exactly one rich event naming the now-public top card.
    // Revert the `SecurityCardFlippedFaceUp` push in `Op::FlipSecurityFaceUp` → this count is 0 → fail.
    let events = sim.take_events();
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(
                e,
                ClientEvent::SecurityCardFlippedFaceUp { player: 1, card }
                    if card.card.as_deref() == Some("S-TOP")
            ))
            .count(),
        1,
        "the flip emits a SecurityCardFlippedFaceUp event naming the revealed top card"
    );
    assert_eq!(
        g.players[1]
            .security
            .iter()
            .map(|s| s.faceup)
            .collect::<Vec<_>>(),
        vec![false, false, true],
        "the first flip reveals only the TOP (tail) face-down card"
    );
    // Second flip with the top ALREADY up: Q4370 → the NEXT face-down card down the stack.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(crate::OpData::FlipSecurityFaceUp { player: 1 }, None, 0, 0)
        .expect("flip 2");
    assert_eq!(
        g.players[1]
            .security
            .iter()
            .map(|s| s.faceup)
            .collect::<Vec<_>>(),
        vec![false, true, true],
        "the second flip skips the already-up top and reveals the next face-down card"
    );
}

#[test]
fn n5_flip_is_a_noop_when_no_face_down_card_or_bad_player() {
    let reg = Registry::new(vec![]);
    let mut g = main_game();
    g.players[1].security = vec![SecCard::up("S-UP".into())]; // already all face up
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(crate::OpData::FlipSecurityFaceUp { player: 1 }, None, 0, 0)
        .expect("flip");
    // P2-2: a no-op flip (no face-down card flipped) emits NO reveal event.
    let events = sim.take_events();
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, ClientEvent::SecurityCardFlippedFaceUp { .. })),
        "a no-op flip (all face up) emits no reveal event"
    );
    assert!(
        g.players[1].security.iter().all(|s| s.faceup),
        "an all-face-up stack is unchanged (no panic)"
    );
    // Out-of-range player id is a no-op, never an index panic.
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_op(crate::OpData::FlipSecurityFaceUp { player: 9 }, None, 0, 0)
        .expect("flip bad player is a no-op");
}

// ═══════════ N6 — Event::SecurityChecked.face_up + When::WhenYouCheckFaceUpSecurity ═══════════

// The CHECKER's own SELF box (BT20-005 Kapurimon shape): "[Your Turn] when this Digimon checks a
// FACE-UP security card, gain 1 memory" — reuses the existing `When::SecurityChecked` self-trigger
// but GATES on the new `face_up` field in its `run` (BT12-088's reactor ignores it).
static N6_CHECKER: CardDef = CardDef {
    effects: &[Effect::new(
        When::SecurityChecked,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::SecurityChecked { face_up, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !face_up {
                    return Ok(crate::OutcomeData::Nothing); // only a FACE-UP check fires this self box
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("N6CHK", &[Color::Black], 5, 7000)
};

// A SEPARATE own Digimon (BT20-052 Oblivimon shape): "[Your Turn] when YOUR Digimon check face-up
// security cards, …" — the board observer via the NEW `When::WhenYouCheckFaceUpSecurity`. No
// `face_up` re-gate (the sweep only dispatches it on a face-up check).
static N6_BOARD: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenYouCheckFaceUpSecurity,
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
    ..dgm("N6BRD", &[Color::Black], 5, 6000)
};

// A plain Option in security (no [Security] effect, no Security-Digimon battle) — just checked + trashed.
static N6_SEC: CardDef = CardDef {
    number: "N6SEC",
    name: "N6SEC",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

#[test]
fn n6_face_up_check_fires_both_self_and_board_reactors() {
    let reg = Registry::new(vec![&N6_CHECKER, &N6_BOARD, &N6_SEC]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0].battle.push(stack(1, &["N6CHK"], false)); // the checker (self reactor)
    g.players[0].battle.push(stack(2, &["N6BRD"], false)); // a SEPARATE own Digimon (board reactor)
    g.players[1].security = vec![SecCard::up("N6SEC".into())]; // a FACE-UP security card
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    // Two distinct mandatory reactors → the picker; "ask each" keeps order.
    if let Some(DecisionKind::ChoosePendingEffect { options }) =
        e.decision().map(|d| d.kind.selection_kind().clone())
    {
        r = e.answer_choice(Answer::Number(options.len() as i32));
    }
    assert_eq!(r, StepResult::Idle);
    assert_eq!(
        e.committed().memory,
        6,
        "the face-up check fired BOTH the checker's SecurityChecked self box (+1) AND the board \
         WhenYouCheckFaceUpSecurity observer on the other own Digimon (+5)"
    );
}

#[test]
fn n6_face_down_check_fires_neither_face_up_gated_reactor() {
    let reg = Registry::new(vec![&N6_CHECKER, &N6_BOARD, &N6_SEC]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0].battle.push(stack(1, &["N6CHK"], false));
    g.players[0].battle.push(stack(2, &["N6BRD"], false));
    g.players[1].security = vec![SecCard::down("N6SEC".into())]; // a FACE-DOWN security card
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().memory,
        0,
        "a face-DOWN check fires NEITHER face-up-gated reactor (self box gates on face_up; the board \
         sweep is not dispatched)"
    );
}

// ═══════════════ N7 — CardDef::dna_treat_as (scoped DNA-material "treated-as") ═══════════════

// The DNA result explicitly has the [Examon] alias, so the scoped material effects apply.
static N7_RESULT: CardDef = CardDef {
    name: "エグザモンACE",
    also_named: &["エグザモン"],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(6),
        },
        cost: 0,
    }],
    ..dgm("N7RES", &[Color::Green, Color::Red, Color::Blue], 7, 11000)
};
// Wingdramon: real Lv5 blue/red, "also treated as Lv.6 [Slayerdramon] for [Examon]'s DNA digivolution".
static N7_WING: CardDef = CardDef {
    dna_treat_as: &[DnaTreatAs {
        target_name: "エグザモン",
        turn: TurnScope::Always,
        target_origin: None,
        as_name: Some("スレイヤードラモン"),
        as_level: 6,
    }],
    ..dgm("N7WING", &[Color::Blue, Color::Red], 5, 9000)
};
// Groundramon: real Lv5 green/red, "also treated as Lv.6 [Breakdramon] for [Examon]'s DNA digivolution".
static N7_GROUND: CardDef = CardDef {
    dna_treat_as: &[DnaTreatAs {
        target_name: "エグザモン",
        turn: TurnScope::Always,
        target_origin: None,
        as_name: Some("ブレイクドラモン"),
        as_level: 6,
    }],
    ..dgm("N7GRND", &[Color::Green, Color::Red], 5, 9000)
};
static N7_PLAIN5: CardDef = dgm("N7P5", &[Color::Blue], 5, 9000); // real Lv5 blue, NO treat-as
static N7_REAL6: CardDef = dgm("N7R6", &[Color::Green], 6, 11000); // real Lv6 green, NO treat-as

#[test]
fn n7_treat_as_level_satisfies_examon_dna_source_line() {
    let reg = Registry::new(vec![
        &N7_RESULT, &N7_WING, &N7_GROUND, &N7_PLAIN5, &N7_REAL6,
    ]);
    let mut g = main_game();
    g.players[0].hand = vec!["N7RES".into()];
    g.players[0].battle.push(stack(1, &["N7WING"], false));
    g.players[0].battle.push(stack(2, &["N7GRND"], false));
    g.players[0].battle.push(stack(3, &["N7P5"], false));
    g.players[0].battle.push(stack(4, &["N7R6"], false));
    let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // Wingdramon (treat-as Lv6) fills "blue Lv.6"; Groundramon (treat-as Lv6) fills "green Lv.6".
    assert_eq!(
        sim.reader().dna_cost(0, 0, [1, 2]),
        Some(0),
        "two treat-as-Lv6 materials fill the Lv6+Lv6 DNA line"
    );
    // A real-Lv5 blue WITHOUT a treat-as can't reach "blue Lv.6" → no matching line.
    assert_eq!(
        sim.reader().dna_cost(0, 0, [3, 2]),
        None,
        "a plain real-Lv5 material does not satisfy the Lv6 source line"
    );
    // A real-Lv6 green material fills "green Lv.6" on its PRINTED level (the treat-as path leaves the
    // normal level path intact): green real-Lv6 + blue treat-as-Lv6 Wingdramon.
    assert_eq!(
        sim.reader().dna_cost(0, 0, [4, 1]),
        Some(0),
        "a real-Lv6 material still satisfies the line on its printed level"
    );
}

#[test]
fn n7_treat_as_name_satisfies_blast_dna_name_line_scoped() {
    let reg = Registry::new(vec![
        &N7_RESULT, &N7_WING, &N7_GROUND, &N7_REAL6, &N7_PLAIN5,
    ]);
    let mut g = main_game();
    for (iid, card) in [(1, "N7WING"), (2, "N7GRND"), (3, "N7R6")] {
        g.players[0].battle.push(stack(iid, &[card], false));
    }
    g.players[0].hand = vec!["N7WING".into()];
    let sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let reader = sim.reader();
    assert!(reader.dna_material_named(
        0,
        crate::DnaSourceData::Field(1),
        &N7_RESULT,
        "スレイヤードラモン"
    ));
    assert!(reader.dna_material_named(
        0,
        crate::DnaSourceData::Field(2),
        &N7_RESULT,
        "ブレイクドラモン"
    ));
    assert!(!reader.dna_material_named(
        0,
        crate::DnaSourceData::Field(3),
        &N7_RESULT,
        "スレイヤードラモン"
    ));
    assert!(!reader.dna_material_named(
        0,
        crate::DnaSourceData::Field(1),
        &N7_PLAIN5,
        "スレイヤードラモン"
    ));
    assert!(!reader.dna_material_named(
        0,
        crate::DnaSourceData::Hand(0),
        &N7_RESULT,
        "スレイヤードラモン"
    ));
}

// ═══════════════ N9 — source-play-cost digivolve line (BT20-101) ═══════════════
// §8-1-2-1: BT20-101 Zephagamon ACE prints "[Digivolve] Play cost 10 or higher Lv.6 w/[Vortex
// Warriors] trait: Cost 1". The `level`/`traits`/`cost` express "Lv.6 / [Vortex Warriors] /
// cost 1"; `source_play_cost` adds the ≥10 bound (replaced the `@vortex10name`-slot
// sentinel this line used to carry with the typed field). The card file writes this line:
static N9_VORTEX_LINE: DigivolveReq = DigivolveReq {
    level: Some(6),
    cost: 1,
    traits: &["ヴォルテクスウォリアー"],
    source_play_cost: Some(PlayCostBound::AtLeast(10)),
    ..DigivolveReq::EMPTY
};

// A Lv.6 [Vortex Warriors] source with PRINTED play cost 10 → satisfies the cost-1 line.
static N9_VORTEX_PC10: CardDef = CardDef {
    number: "N9V10",
    name: "Vortexmon10",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(10),
    traits: &[crate::TypeTrait::VORTEX_WARRIORS],
    ..CardDef::EMPTY
};
// SAME card but PRINTED play cost 9 → fails the source-play-cost gate.
static N9_VORTEX_PC9: CardDef = CardDef {
    number: "N9V9",
    name: "Vortexmon9",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(9),
    traits: &[crate::TypeTrait::VORTEX_WARRIORS],
    ..CardDef::EMPTY
};
// A Lv.6 source with play cost 10 but NO [Vortex Warriors] trait → fails the trait gate.
static N9_NONVORTEX_PC10: CardDef = CardDef {
    number: "N9NV10",
    name: "Plain6mon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(10),
    traits: &[crate::TypeTrait::MAGIC_KNIGHT], // some other type, NOT Vortex Warriors
    ..CardDef::EMPTY
};

#[test]
fn n9_play_cost_10_vortex_warriors_lv6_satisfies_the_cost1_line() {
    // A Lv.6 [Vortex Warriors] source with play cost 10 satisfies the line. Deleting the
    // `source_play_cost` clause from `digivolve_line_ok` makes the play-cost-9 case below pass
    // instead ⇒ revert-proof in the other direction.
    assert!(super::digivolve_line_ok(
        &N9_VORTEX_LINE,
        &crate::LiveCard::loose(&N9_VORTEX_PC10),
    ));
    // play cost 9 (< 10) does NOT satisfy the line — the source-play-cost gate rejects it.
    assert!(!super::digivolve_line_ok(
        &N9_VORTEX_LINE,
        &crate::LiveCard::loose(&N9_VORTEX_PC9),
    ));
    // a non-[Vortex Warriors] Lv.6 (even at play cost 10) does NOT satisfy the line — the `traits`
    // gate rejects it (this clause is the existing `base_traits` check, not the sentinel).
    assert!(!super::digivolve_line_ok(
        &N9_VORTEX_LINE,
        &crate::LiveCard::loose(&N9_NONVORTEX_PC10),
    ));
}

// ═══════════ in-text family predicates (common.rs helpers, BT20 enumeration) ═══════════
// `has_pulsemon_in_text` / `has_dracomon_examon_in_text` are pure `&CardDef` predicates that
// enumerate, by card NUMBER, the cards whose printed text references the named token (UNION the
// name-members). A by-number fixture suffices: only `def.number` (and the name) is read. (The real
// BT20 card defs aren't compiled into these tests' fixtures — the enumeration is verified against
// the official dump text in the implementation report; here we lock the predicate's number list.)
fn card_numbered(number: &'static str, name: &'static str) -> CardDef {
    CardDef {
        number,
        name,
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    }
}

#[test]
fn pulsemon_in_text_predicate_covers_bt20_text_members() {
    use crate::card_text::has_pulsemon_in_text;
    // Two of the newly-enumerated BT20 text-members (name does NOT contain "Pulsemon").
    assert!(has_pulsemon_in_text(&card_numbered(
        "BT20-032",
        "バルクモン"
    )));
    assert!(has_pulsemon_in_text(&card_numbered(
        "BT20-089",
        "クラッカー・ファング＆ハッカー・ジャッジ"
    )));
    // A name-member is caught by name-contains even with an unlisted number.
    assert!(has_pulsemon_in_text(&card_numbered(
        "BT20-029",
        "パルスモン"
    )));
    // BT20-080 Fenriloogamon prints only [SEEKERS]/[SoC], never [Pulsemon] → NOT a text-member.
    assert!(!has_pulsemon_in_text(&card_numbered(
        "BT20-080",
        "フェンリルガモン"
    )));
    // An unrelated card.
    assert!(!has_pulsemon_in_text(&card_numbered(
        "BT20-101",
        "ゼファーガモンACE"
    )));
}

#[test]
fn dracomon_examon_in_text_predicate_covers_bt20_dragon_line() {
    use crate::card_text::has_dracomon_examon_in_text;
    // Two of the enumerated text-members (name contains neither "Dracomon" nor "Examon").
    assert!(has_dracomon_examon_in_text(&card_numbered(
        "BT20-002",
        "ベビドモン"
    )));
    assert!(has_dracomon_examon_in_text(&card_numbered(
        "BT20-025",
        "ウイングドラモン"
    )));
    // Name-members are caught by name-contains regardless of number.
    assert!(has_dracomon_examon_in_text(&card_numbered(
        "BT20-007",
        "ドラコモン"
    )));
    assert!(has_dracomon_examon_in_text(&card_numbered(
        "BT20-045",
        "エグザモンACE"
    )));
    // An unrelated Pulsemon-line card does NOT reference [Dracomon]/[Examon] in text.
    assert!(!has_dracomon_examon_in_text(&card_numbered(
        "BT20-032",
        "バルクモン"
    )));
}

// ═════ N8 robustness — a leaver consumed as DNA material is not double-processed (Q4299/4400) ═════
// BT20-093's board ＜Delay＞ reactor can run "2 of your Digimon may DNA digivolve into [Examon]" on a
// friendly would-leave; one of those 2 sources may be the STILL-ON-BOARD leaving Digimon itself. The
// DNA digivolve REMOVES the leaving instance (`take_instance_stack`), so when `delete` resumes after
// the observer poll it must NO-OP on the now-gone iid — never panic, never double-process (e.g. trash
// the leaver a second time). The delete path re-finds via `find_instance` (`None` ⇒ `Ok(false)`); this
// test locks that in. Reverting that re-find guard (indexing the captured `(p, ix)` after the observer
// mutated the vec) would panic / mis-remove → this test fails.

// The DNA RESULT in hand: green Lv.5 + blue Lv.5 → cost 0.
static N8_RESULT: CardDef = CardDef {
    name: "Fusionエグザモン",
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(5),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(5),
        },
        cost: 0,
    }],
    ..dgm("N8RES", &[Color::Green, Color::Blue], 6, 12000)
};
// The LEAVER: a green Lv.5 whose OWN `When::WouldLeaveSelf` runs the DNA digivolve, consuming ITSELF
// (`ctx.self_iid.clone()`) as the left source and the partner (iid 2) as the right source.
static N8_LEAVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLeaveSelf,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // DNA digivolve into the hand card at index 0, fusing THIS leaving Digimon with the partner.
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DnaDigivolve {
                        hand_idx: 0,
                        sources: [me.clone(), ctx.game.test_reference(2)],
                        then: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("N8LV", &[Color::Green], 5, 9000)
};
// The PARTNER: a plain blue Lv.5 (the DNA right source).
static N8_PARTNER: CardDef = dgm("N8PT", &[Color::Blue], 5, 9000);

#[test]
fn n8_leaver_consumed_as_dna_material_is_a_clean_noop_not_double_processed() {
    let reg = Registry::new(vec![&N8_RESULT, &N8_LEAVER, &N8_PARTNER]);
    let mut g = main_game();
    g.turn = 0; // turn player (DNA digivolve is legal in their Main phase)
    g.phase = Phase::Main;
    g.players[0].hand = vec!["N8RES".into()];
    g.players[0].battle.push(stack(1, &["N8LV"], false)); // the leaver (iid 1)
    g.players[0].battle.push(stack(2, &["N8PT"], false)); // the partner (iid 2)
    g.players[0].deck = vec!["N8PT".into()]; // feeds the §8-2-3 DNA draw-1
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    // Delete iid 1 by the OPPONENT's effect (non-battle, non-own ⇒ the would-leave window fires the
    // observer). The observer's DNA digivolve removes iid 1 (and iid 2) before the delete's removal.
    let deleted = sim
        .delete(1, Cause::Effect, Some(1), None, 0)
        .expect("delete must not panic when the leaver was consumed as DNA material");
    assert!(
        !deleted,
        "the leaver was consumed into the DNA digivolution before its own removal → the delete \
         degenerates to a clean no-op (returns false)"
    );
    // The leaving Digimon (iid 1) and the partner (iid 2) are GONE from the battle area …
    assert!(
        crate::find_instance(&g, 1).is_none(),
        "the leaver iid 1 is gone"
    );
    assert!(
        crate::find_instance(&g, 2).is_none(),
        "the partner iid 2 is gone"
    );
    // … fused into exactly ONE new DNA Digimon (the [Examon] result on top, the two sources beneath).
    let battle = &g.players[0].battle;
    assert_eq!(
        battle.len(),
        1,
        "exactly one DNA result remains (no phantom extra instance from double-processing)"
    );
    let result = &battle[0];
    assert_eq!(
        result.stack_top().map(|c| c.as_str()),
        Some("N8RES"),
        "the DNA result [エグザモン] sits on top"
    );
    // The leaver was consumed as a digivolution card, NOT trashed by the (no-op) deletion: it is NOT
    // in the trash, and the merged stack carries it as an under-card (no double-process).
    assert!(
        !g.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"N8LV".to_string()),
        "the leaver was fused (a digivolution card), not trashed by the no-op deletion"
    );
    assert!(
        result.stack().contains(&"N8LV".to_string())
            && result.stack().contains(&"N8PT".to_string()),
        "both sources are under-cards of the single DNA result, got {:?}",
        result.stack()
    );
}
