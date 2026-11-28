//! (BT5) — engine-level mechanism tests for M1–M11. Each builds throwaway `CardDef`
//! statics with the new declarative fields / ops and drives them through the public `Engine` surface
//! (or, where it tests a pure board read, the shared helpers directly). Mirrors `spirit_evolution_and_attacks_tests.rs`.

use super::Reader;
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

fn breeding(iid: Iid, card: &str) -> Instance {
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g
}

// ═══════════════════════════ M1: Scope::YourOtherMatching ═══════════════════════════

fn is_gaossmon(d: &FieldCard<'_>) -> bool {
    d.matches_name(&crate::NameRef::test_contains("ガオスモン"))
}

// BT5-008 shape: "[Your Turn] your OTHER [Gaossmon] all get +3000 DP" — must EXCLUDE self.
static GAOSSMON: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourOtherMatching(is_gaossmon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(3000)]),
    }],
    ..dgm("ガオスモン", &[Color::Red], 3, 2000)
};

#[test]
fn m1_your_other_matching_grants_to_others_not_self() {
    // Two Gaossmon + a non-Gaossmon. Each Gaossmon grants the OTHER Gaossmon +3000, never itself,
    // and never the non-Gaossmon.
    let reg = Registry::new(vec![&GAOSSMON, &dgm_static_other()]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "ガオスモン"));
    g.players[0].battle.push(on_field(2, "ガオスモン"));
    g.players[0].battle.push(on_field(3, "OTHER1"));
    // iid 1 gets +3000 from iid 2 (and NOT from itself) → 2000 + 3000 = 5000.
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        5000,
        "a ガオスモン gains +3000 from the OTHER ガオスモン only (not itself)"
    );
    assert_eq!(crate::effective_dp(&g, &reg, 2), 5000);
    // The non-Gaossmon is unaffected (predicate filter).
    assert_eq!(crate::effective_dp(&g, &reg, 3), 2000);
}

#[test]
fn m1_lone_matching_digimon_gets_no_self_buff() {
    // A SINGLE Gaossmon: YourOtherMatching excludes self, so it gets NOTHING (contrast
    // Scope::YourMatching, which would grant +3000 to itself — the rule error BT5-008 must avoid).
    let reg = Registry::new(vec![&GAOSSMON]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "ガオスモン"));
    assert_eq!(
        crate::effective_dp(&g, &reg, 1),
        2000,
        "a lone ガオスモン does NOT buff itself (YourOther excludes the source)"
    );
}

fn dgm_static_other() -> &'static CardDef {
    static OTHER1: CardDef = dgm("OTHER1", &[Color::Red], 3, 2000);
    &OTHER1
}

// ═══════════════════════════ M2: breeding→battle move broadcast ═══════════════════════════
//
// Driven via `Op::MoveBreedingToBattle` (BT1-089 Mimi's effect), which shares the EXACT
// `move_breeding_to_battle` choke the §6-4 breeding phase uses — so this exercises the same emit
// path (the self-trigger + the M2 broadcast) without the phase/mode-pick dance.

// BT5-044 shape: "[Opponent's Turn] when an OPPONENT's Digimon moves from breeding to battle, it
// gains ＜Security Attack -3＞ for the turn." A separate instance reacts to ANOTHER's move.
static M2_OBSERVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenDigimonMovesToBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::MovedToBattle { ref iid, owner } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // Scope "your opponent's Digimon moved" (owner != me).
                if owner == ctx.controller {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantKeyword {
                        targets: vec![iid.clone()],
                        keyword: Kw::SecurityAttack(-3),
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..dgm("M2OBS", &[Color::Yellow], 4, 5000)
};

// A `[Main]` card whose effect performs the breeding→battle move (the BT1-089 `Op` choke).
static M2_MOVE_TRIGGER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::MoveBreedingToBattle {
                        player: ctx.controller,
                    },
                ]))
            },
        },
    )],
    ..dgm("M2TRIG", &[Color::Red], 4, 4000)
};

// A plain Lv.3 that moves from breeding.
static M2_MOVER: CardDef = dgm("M2MOV", &[Color::Red], 3, 3000);

#[test]
fn m2_breeding_move_broadcasts_to_opponent_observer() {
    // Player 1 (turn player) moves their breeding Lv.3 to battle (via the BT1-089 op). Player 0's
    // observer — the OPPONENT of the mover — grants the moved Digimon ＜Sec A. -3＞ (Q1328 fires the
    // broadcast on the move; the observer is on the other side).
    let reg = Registry::new(vec![&M2_OBSERVER, &M2_MOVE_TRIGGER, &M2_MOVER]);
    let mut g = Game::new();
    g.turn = 1; // player 1's turn
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 0;
    g.players[0].battle.push(on_field(1, "M2OBS")); // the observer (opponent of the mover)
    g.players[1].battle.push(on_field(2, "M2TRIG")); // player 1's mover-trigger
    g.players[1].breeding.push(breeding(50, "M2MOV")); // player 1's breeding Lv.3
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let c = e.committed();
    // The moved Digimon (iid 50) now has ＜Security Attack -3＞ from the opponent's observer.
    assert!(
        crate::has_keyword(c, &reg, 50, Property::SecurityAttack(-3)),
        "the moved Digimon gained ＜Sec A. -3＞ from the opponent's WhenDigimonMovesToBattle observer"
    );
}

// A self-keyed [When Moving] must STILL fire (don't break ST22-02/03).
static M2_SELF_MOVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenMoving,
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
    ..dgm("M2SELF", &[Color::Red], 3, 3000)
};

#[test]
fn m2_self_keyed_when_moving_still_fires() {
    // Regression guard for ST22-02/03: the moved Digimon's OWN [When Moving] still fires (the M2
    // owner field + broadcast must not break the self-trigger). The mover IS the one with [When
    // Moving]; the broadcast sweep SKIPS it, so only the self-trigger gains memory (once).
    let reg = Registry::new(vec![&M2_MOVE_TRIGGER, &M2_SELF_MOVER]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 0;
    g.players[0].battle.push(on_field(2, "M2TRIG"));
    g.players[0].breeding.push(breeding(50, "M2SELF"));
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0) - before,
        1,
        "the moved Digimon's own [When Moving] still fired exactly once (ST22-02/03 unbroken)"
    );
}

// ═══════════════════════════ M3: Event::DigiBurstActivated broadcast ═══════════════════════════

// BT5-056 shape: "when your Digimon activate ＜Digi-Burst＞ → gain 1 memory" (stand-in effect).
static M3_OBSERVER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenDigiBurstActivated,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::DigiBurstActivated { owner } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // Scope "YOUR Digimon activated it".
                if owner != ctx.controller {
                    return Ok(crate::OutcomeData::Nothing);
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
    ..dgm("M3OBS", &[Color::Green], 4, 5000)
};

// A ＜Digi-Burst 1＞ Digimon: [Main] trash 1 bottom digivolution card as the burst cost.
static M3_BURST: CardDef = CardDef {
    properties: &[Property::DigiBurst(1)],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid.clone().is_some_and(|me| {
                    crate::cards::common::digivolution_card_count(ctx.game, me) >= 1
                })
            })),
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashChosenDigivolution {
                        iid: me.clone(),
                        count: Declared::Fixed(1),
                        digiburst: true,
                        selected: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("M3B", &[Color::Green], 4, 5000)
};

static M3_UNDER: CardDef = dgm("M3U", &[Color::Green], 3, 2000);

#[test]
fn m3_digiburst_activation_broadcasts_once() {
    let reg = Registry::new(vec![&M3_OBSERVER, &M3_BURST, &M3_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M3OBS")); // the observer
    g.players[0].battle.push(stack(2, &["M3U", "M3B"])); // the ＜Digi-Burst＞ Digimon over 1 under-card
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    let after = crate::memory_from(e.committed(), 0);
    assert_eq!(
        after - before,
        1,
        "the ＜Digi-Burst＞ activation broadcast fired the observer exactly once (gain 1)"
    );
}

#[test]
fn m3_non_digiburst_trash_does_not_broadcast() {
    // A plain `digiburst: false` trash of the same shape must NOT broadcast DigiBurstActivated.
    static PLAIN: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let me = ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0));
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashBottomDigivolution {
                            iid: me,
                            count: Declared::Fixed(1),
                        },
                    ]))
                },
            },
        )],
        ..dgm("M3PLN", &[Color::Green], 4, 5000)
    };
    let reg = Registry::new(vec![&M3_OBSERVER, &PLAIN, &M3_UNDER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M3OBS"));
    g.players[0].battle.push(stack(2, &["M3U", "M3PLN"]));
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0) - before,
        0,
        "a non-Digi-Burst digivolution-trash does NOT broadcast DigiBurstActivated"
    );
}

// ═══════════════════════════ M4: Property::Digisorption detection ═══════════════════════════

static M4_DIGISORP: CardDef = CardDef {
    properties: &[Property::Digisorption(-3)],
    ..dgm("M4DS", &[Color::Green], 5, 7000)
};

#[test]
fn m4_digisorption_detectable_bare_and_via_has_keyword() {
    // Bare-def detection (BT5-049/100 reveal-add predicates).
    assert!(crate::has_digisorption(&M4_DIGISORP));
    let plain = dgm("M4PLAIN", &[Color::Green], 5, 7000);
    assert!(!crate::has_digisorption(&plain));
    // Field-instance detection via the single `has_keyword` read (presence-only, value-agnostic
    // contains).
    let reg = Registry::new(vec![&M4_DIGISORP]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M4DS"));
    assert!(crate::has_keyword(&g, &reg, 1, Property::Digisorption(-3)));
    // Detection only — a different value is a distinct property (it grants no behaviour anyway).
    assert!(!crate::has_keyword(&g, &reg, 1, Property::Digisorption(-2)));
}

#[test]
fn m4_retrofit_cards_carry_the_icon() {
    // The five real ＜Digisorption＞ cards across already-merged sets must now carry the detection
    // icon with the printed −N value (so cross-set decks see them). A revert of any retrofit fails.
    let reg = crate::card_registry();
    let expect = [
        ("BT2-045", -2),
        ("BT2-047", -3),
        ("BT2-050", -3),
        ("BT3-054", -3),
        ("BT3-056", -3),
    ];
    for (num, n) in expect {
        let def = reg.get(num).unwrap_or_else(|| panic!("{num} missing"));
        assert!(
            crate::has_digisorption(def),
            "{num} must carry ＜Digisorption＞"
        );
        assert!(
            def.properties.contains(&Property::Digisorption(n)),
            "{num} must print ＜Digisorption {n}＞"
        );
    }
    // A name-gated reducer (BT3-031) and a Digi-Burst REFERENCE Tamer (BT4-095) must NOT be tagged.
    assert!(
        !crate::has_digisorption(reg.get("BT3-031").expect("BT3-031")),
        "BT3-031 is a name-gated reducer, not ＜Digisorption＞"
    );
    assert!(
        !crate::has_digisorption(reg.get("BT4-095").expect("BT4-095")),
        "BT4-095 references ＜Digi-Burst＞, not ＜Digisorption＞"
    );
}

// ═══════════════════════════ M5: Op::EndTheAttack ═══════════════════════════

static M5_END_PROMPT: PromptRef = PromptRef::new("end?", "end?", "end?", "end?");

// BT5-111 box3 shape: "[Opponent's Turn] when an opponent's Digimon attacks, you may trash 2 of
// this card's digivolution cards to end the attack." (Cost simplified to a yes/no for the test.)
static M5_ENDER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // The DEFENDER (this card's controller) may end the attack.
                let yes = ctx.pick_yesno_prompt(&M5_END_PROMPT)?;
                if !yes {
                    return Ok(crate::OutcomeData::Nothing);
                }
                // Pay the cost (trash 2 digivolution cards), then end the attack.
                let me = ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0));
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashTopDigivolution { iid: me, count: 2 },
                    crate::OpData::EndTheAttack,
                ]))
            },
        },
    )],
    ..dgm("M5END", &[Color::White], 7, 14000)
};

static M5_BASE: CardDef = dgm("M5BASE", &[Color::White], 3, 2000);

#[test]
fn m5_end_the_attack_skips_battle_and_security() {
    // Player 1 (turn player) attacks the PLAYER with a 5000 attacker. Player 0's M5 ender (with 2
    // digivolution cards to pay) ends the attack → NO security check happens.
    let reg = Registry::new(vec![&M5_ENDER, &M5_BASE, &dgm_static_attacker()]);
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 0;
    // The ender over 2 digivolution cards (so the cost is payable).
    g.players[0]
        .battle
        .push(stack(1, &["M5BASE", "M5BASE", "M5END"]));
    g.players[0].security = vec!["M5BASE".into(), "M5BASE".into()];
    // Player 1's attacker.
    g.players[1].battle.push(on_field(10, "M5ATK"));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 10,
        target: crate::AttackTargetData::Player,
    });
    // The [When Opponent Attacks] reactor pauses for the defender's yes/no.
    assert_eq!(r, StepResult::AwaitDecision);
    let r = e.answer_choice(Answer::Bool(true)); // end the attack
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // Security was NOT checked — the attack was ended before the player-attack resolution.
    assert_eq!(
        c.players[0].security.len(),
        2,
        "ending the attack skips the player's security check"
    );
    // The cost was paid: 2 digivolution cards trashed (the ender is now a lone top card).
    let ender = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        ender.stack(),
        vec!["M5END".to_string()],
        "2 under-cards trashed"
    );
}

#[test]
fn m5_decline_lets_attack_resolve() {
    // Declining the end lets the attack proceed → the player's security IS checked.
    let reg = Registry::new(vec![&M5_ENDER, &M5_BASE, &dgm_static_attacker()]);
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 0;
    g.players[0]
        .battle
        .push(stack(1, &["M5BASE", "M5BASE", "M5END"]));
    g.players[0].security = vec!["M5BASE".into(), "M5BASE".into()];
    g.players[1].battle.push(on_field(10, "M5ATK"));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 10,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(r, StepResult::AwaitDecision);
    let r = e.answer_choice(Answer::Bool(false)); // decline
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        1,
        "declining lets the player-attack check 1 security"
    );
}

fn dgm_static_attacker() -> &'static CardDef {
    static M5ATK: CardDef = dgm("M5ATK", &[Color::Red], 4, 5000);
    &M5ATK
}

// ═══════════════════════════ M6: board-wide granted triggered effect ═══════════════════════════

fn is_level_3(d: &crate::FieldCard<'_>) -> bool {
    d.is_level(3)
}

// BT5-091 box2 shape: "[All Turns] all level 3 Digimon (BOTH sides) get '[When Attacking] the
// attacking Digimon's controller loses 1 memory'." The granted run is effects[0] (ActiveAt::Granted).
static M6_GRANTER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Granted,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // The attacking instance is `ctx.self_iid.clone()`; its controller loses 1 memory.
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: -1,
                    },
                ]))
            },
        },
    )],
    granted_board_effects: &[BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        side: GrantSide::Both,
        recipient: is_level_3,
        grant_effect_idx: 0,
    }],
    ..dgm("M6GRANT", &[Color::Blue], 4, 5000)
};

static M6_L3: CardDef = dgm("M6L3", &[Color::Red], 3, 3000);
static M6_L5: CardDef = dgm("M6L5", &[Color::Red], 5, 7000);

#[test]
fn m6_board_grant_fires_for_attacking_lv3_either_side() {
    // The granter is on player 1's board. A player-0 Lv.3 attacks → its controller (p0) loses 1
    // memory (the grant covers BOTH sides). A player-0 Lv.5 attacker is NOT covered.
    let reg = Registry::new(vec![&M6_GRANTER, &M6_L3, &M6_L5, &dgm_static_attacker()]);
    let mut g = main_game();
    g.memory = 5; // 5 on p0's side
    g.players[1].battle.push(on_field(1, "M6GRANT")); // the granter (opponent of the attacker)
    g.players[0].battle.push(on_field(2, "M6L3")); // p0's Lv.3 attacker
    g.players[1].security = vec!["M6L3".into()];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 2,
        target: crate::AttackTargetData::Player,
    });
    // No decision expected from the grant (the run takes no pick); a security check may resolve.
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0) - before,
        -1,
        "the attacking Lv.3 lost 1 memory via the both-sides board grant"
    );
}

#[test]
fn m6_board_grant_skips_non_matching_attacker() {
    let reg = Registry::new(vec![&M6_GRANTER, &M6_L3, &M6_L5, &dgm_static_attacker()]);
    let mut g = main_game();
    g.memory = 5;
    g.players[1].battle.push(on_field(1, "M6GRANT"));
    g.players[0].battle.push(on_field(2, "M6L5")); // a Lv.5 — NOT covered by the "all Lv.3" grant
    g.players[1].security = vec!["M6L3".into()];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 2,
        target: crate::AttackTargetData::Player,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0) - before,
        0,
        "a non-Lv.3 attacker is not granted the [When Attacking] memory loss"
    );
}

#[test]
fn m6_two_copies_stack() {
    // Q1370: two copies of the granting card each add a responder → the attacking Lv.3 loses 2.
    let reg = Registry::new(vec![&M6_GRANTER, &M6_L3, &dgm_static_attacker()]);
    let mut g = main_game();
    g.memory = 5;
    g.players[1].battle.push(on_field(1, "M6GRANT"));
    g.players[1].battle.push(on_field(3, "M6GRANT")); // a second copy
    g.players[0].battle.push(on_field(2, "M6L3"));
    g.players[1].security = vec!["M6L3".into()];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 2,
        target: crate::AttackTargetData::Player,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0) - before,
        -2,
        "two grant copies stack (Q1370) — the attacker loses 2 memory"
    );
}

// `GrantSide::YourOther` — the §1 "other" of "your OTHER Digimon", honoured by the
// engine's broadcast loop rather than spelled as a name check in the card file. Same granted body
// as `M6_GRANTER`, but the recipient set is the granter's OWN side MINUS the granting instance.
fn any_digimon(_: &crate::FieldCard<'_>) -> bool {
    true
}

static M6_OTHER_GRANTER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Granted,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: -1,
                    },
                ]))
            },
        },
    )],
    granted_board_effects: &[BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        side: GrantSide::YourOther,
        recipient: any_digimon,
        grant_effect_idx: 0,
    }],
    ..dgm("M6OTHER", &[Color::Green], 4, 5000)
};

/// The granting INSTANCE is not in its own recipient set, but a second copy of the same CARD is:
/// each is "other" from where the other one stands. That per-instance shape is exactly what a name
/// check cannot express, which is why BT10-056 stopped using one.
///
/// Revert proof: make `GrantSide::YourOther` behave like `Yours` by deleting the exclusion in
/// `Sim::collect_board_granted_responders` (`sim/triggers.rs`) —
///   `if grant.side == GrantSide::YourOther && rec.iid == src.iid {`
///   `    continue;`
///   `}`
/// — and the first assertion goes red (the lone granter grants itself, −1 instead of 0).
#[test]
fn m6_your_other_skips_the_granting_instance_but_not_a_second_copy() {
    let reg = Registry::new(vec![&M6_OTHER_GRANTER, &M6_L3, &dgm_static_attacker()]);
    // A lone granter attacking: it is not "your OTHER Digimon" to itself.
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, "M6OTHER"));
    g.players[1].security = vec!["M6L3".into()];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0) - before,
        0,
        "the granter is not its own 'other Digimon'"
    );

    // Two copies: each is the other's "other", so the attacker IS granted — once, by the copy that
    // is not itself.
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, "M6OTHER"));
    g.players[0].battle.push(on_field(2, "M6OTHER"));
    g.players[1].security = vec!["M6L3".into()];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    assert_eq!(
        crate::memory_from(e.committed(), 0) - before,
        -1,
        "the SECOND copy grants the first one (each is 'other' to the other)"
    );
}

// ═══════════════════════════ M7: WouldBePlayed self-card pool ═══════════════════════════

static M7_DELETE_PROMPT: PromptRef = PromptRef::new("sac?", "sac?", "sac?", "sac?");

// BT5-085 box1 shape: "When this card would be played from your hand, you may delete 1 of your
// [Diaboromon] to reduce its play cost by 12." Printed ON THE CARD BEING PLAYED (off-field pool).
static M7_BIG: CardDef = CardDef {
    effects: &[Effect::hand(
        HandTiming::WouldBePlayed,
        EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // Offer to delete one of your Diaboromon-named Digimon.
                let opts: Vec<crate::InstanceRef> = ctx.all_digimons(
                    crate::FilterData::your_digimon()
                        .matches_name(const { &crate::NameRef::test_contains("ディアボロモン") }),
                );
                let chosen =
                    ctx.pick_from_iids_for_prompt(ctx.controller, opts, 0, 1, &M7_DELETE_PROMPT)?;
                match chosen.first() {
                    Some(iid) => Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Delete { iid: iid.clone() }],
                        replace: crate::ReplaceData::ReducePlayCost(12),
                    })),
                    None => Ok(crate::OutcomeData::Nothing),
                }
            },
        },
    )],
    // play_cost MUST be listed explicitly (the `dgm` spread would otherwise force `Some(level)` = 7).
    play_cost: CardNumber::new(15),
    ..dgm("アーマゲモン", &[Color::Purple], 7, 15000)
};

static DIABOROMON: CardDef = dgm("ディアボロモン", &[Color::Purple], 5, 9000);

#[test]
fn m7_self_card_would_be_played_reduces_own_cost() {
    let reg = Registry::new(vec![&M7_BIG, &DIABOROMON]);
    let mut g = main_game();
    g.memory = 0; // play cost 15; after −12 the player pays 3 (memory → −3)
    g.next_iid = 50; // so the played Armageddemon gets a fresh iid (≠ the sacrificed iid 1)
    g.players[0].battle.push(on_field(1, "ディアボロモン")); // the sacrifice
    g.players[0].hand = vec!["アーマゲモン".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    // The card's own WouldBePlayed pauses for the optional delete pick.
    assert_eq!(r, StepResult::AwaitDecision);
    let r = e.answer_choice(Answer::Iids(vec![1])); // delete the Diaboromon
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // The Diaboromon (iid 1) was deleted (the cost); only the newly-played Armageddemon remains.
    assert!(
        c.players[0]
            .battle
            .iter()
            .all(|i| i.stack_top().map(|s| s.as_str()) != Some("ディアボロモン")),
        "the sacrificed ディアボロモン was deleted (the WouldBePlayed cost)"
    );
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(|s| s.as_str()) == Some("アーマゲモン")),
        "アーマゲモン entered the field"
    );
    assert_eq!(
        crate::memory_from(c, 0),
        -3,
        "play cost 15 − 12 reduction = 3 paid (memory → −3)"
    );
}

#[test]
fn m7_decline_pays_full_cost() {
    let reg = Registry::new(vec![&M7_BIG, &DIABOROMON]);
    let mut g = main_game();
    g.memory = 10;
    g.players[0].battle.push(on_field(1, "ディアボロモン"));
    g.players[0].hand = vec!["アーマゲモン".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision);
    let r = e.answer_choice(Answer::Iids(vec![])); // decline the sacrifice
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 1),
        "declining keeps the ディアボロモン"
    );
    assert_eq!(
        crate::memory_from(c, 0),
        10 - 15,
        "no reduction → full 15 cost paid (memory 10 → −5)"
    );
}

// ═══════════════════════════ M8: Op::AddTimedAura (DP + keyword + gate) ═══════════════════════════

// BT5-103 box1 shape: "[Main] until the end of your next turn, all of your Digimon WITH ＜Reboot＞
// get +1000 DP and gain ＜Blocker＞."
static M8_GRANTER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::AddTimedAura {
                        suspended: None,
                        recipient: None,
                        controller: ctx.controller,
                        dp: 1000,
                        keyword: Some(Kw::Blocker),
                        requires_keyword: Some(Kw::Reboot),
                        attack_unsuspended_scope: None,
                        restriction: None,
                        max_digivolution_cards: None,
                        min_level: None,
                        max_level: None,
                        required_trait: None,
                        effect: None,
                        side: AuraSide::Own,
                        duration: crate::DurationData::UntilEndOfYourNextTurn,
                        immunity: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("M8G", &[Color::Red], 4, 4000)
};

static M8_REBOOT: CardDef = CardDef {
    properties: &[Property::Reboot],
    ..dgm("M8RBT", &[Color::Red], 4, 4000)
};
static M8_PLAIN: CardDef = dgm("M8PLN", &[Color::Red], 4, 4000);

#[test]
fn m8_gated_aura_lands_only_on_keyword_holders() {
    let reg = Registry::new(vec![&M8_GRANTER, &M8_REBOOT, &M8_PLAIN]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M8G"));
    g.players[0].battle.push(on_field(2, "M8RBT")); // has ＜Reboot＞ → gated aura lands
    g.players[0].battle.push(on_field(3, "M8PLN")); // no ＜Reboot＞ → excluded
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // The ＜Reboot＞ Digimon gains +1000 DP AND ＜Blocker＞.
    assert_eq!(
        crate::effective_dp(c, &reg, 2),
        5000,
        "the ＜Reboot＞ holder got +1000 DP from the gated aura"
    );
    assert!(
        crate::has_keyword(c, &reg, 2, Property::Blocker),
        "the ＜Reboot＞ holder gained ＜Blocker＞ from the gated aura"
    );
    // The non-Reboot Digimon gets NEITHER.
    assert_eq!(
        crate::effective_dp(c, &reg, 3),
        4000,
        "a non-＜Reboot＞ Digimon is excluded from the gated aura (no DP)"
    );
    assert!(
        !crate::has_keyword(c, &reg, 3, Property::Blocker),
        "a non-＜Reboot＞ Digimon does not gain ＜Blocker＞"
    );
}

#[test]
fn m8_gated_aura_covers_later_entering_holder() {
    // Q1255: a ＜Reboot＞ Digimon entering AFTER the aura is applied still gets it.
    let reg = Registry::new(vec![&M8_GRANTER, &M8_REBOOT]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M8G"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    // Inject a later ＜Reboot＞ instance and re-read.
    let mut g2 = e.committed().clone();
    g2.players[0].battle.push(on_field(9, "M8RBT"));
    assert_eq!(
        crate::effective_dp(&g2, &reg, 9),
        5000,
        "a later-entering ＜Reboot＞ Digimon also gets the gated aura DP"
    );
    assert!(crate::has_keyword(&g2, &reg, 9, Property::Blocker));
}

#[test]
fn m8_ungated_aura_still_works() {
    // BT4-098-shape backward-compat: a keyword-only UNGATED aura lands on everyone (no DP).
    static UNGATED: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::AddTimedAura {
                            suspended: None,
                            recipient: None,
                            controller: ctx.controller,
                            dp: 0,
                            keyword: Some(Kw::SecurityAttack(1)),
                            requires_keyword: None,
                            attack_unsuspended_scope: None,
                            restriction: None,
                            max_digivolution_cards: None,
                            min_level: None,
                            max_level: None,
                            required_trait: None,
                            effect: None,
                            side: AuraSide::Own,
                            duration: crate::DurationData::UntilEndOfYourNextTurn,
                            immunity: None,
                        },
                    ]))
                },
            },
        )],
        ..dgm("M8UG", &[Color::Red], 4, 4000)
    };
    let reg = Registry::new(vec![&UNGATED, &M8_PLAIN]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M8UG"));
    g.players[0].battle.push(on_field(2, "M8PLN"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        crate::has_keyword(c, &reg, 2, Property::SecurityAttack(1)),
        "an UNGATED aura grants to every Digimon (BT4-098 unbroken)"
    );
}

// ═══════════════════════════ M9: deferred-EOT return bound to the consumer ═══════════════════════════

// BT5-109 shape: "[Main] the next time you would digivolve a white Digimon from Lv.6 to Lv.7 this
// turn, reduce the cost by 6; at end of turn, return that Digimon to the deck bottom."
static M9_FUSION: CardDef = CardDef {
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::SetNextDigivolveDiscountConditional {
                    player: ctx.controller,
                    cond: DigivolveDiscountCond {
                        color: Some(Color::White),
                        from_level: Some(6),
                        to_level: Some(7),
                        to_traits: Vec::new(),
                        delta: 6,
                        return_at_eot: true,
                    },
                },
            ]))
        },
    })],
    ..CardDef {
        number: "M9FUSION",
        name: "M9FUSION",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    }
};

static M9_L6: CardDef = dgm("M9L6", &[Color::White], 6, 11000);
static M9_L7: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::White],
        level: Some(6),
        cost: 8,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    ..dgm("M9L7", &[Color::White], 7, 15000)
};

#[test]
fn m9_consumed_return_at_eot_returns_the_digivolved_instance() {
    let reg = Registry::new(vec![&M9_FUSION, &M9_L6, &M9_L7]);
    let mut g = main_game();
    g.memory = 10;
    g.players[0].battle.push(on_field(1, "M9L6")); // the Lv.6 source
    g.players[0].hand = vec!["M9L7".into()];
    // Register the conditional return-at-eot discount directly (the Option's body).
    g.next_digivolve_discount_cond = Some(DigivolveDiscountCond {
        color: Some(Color::White),
        from_level: Some(6),
        to_level: Some(7),
        to_traits: Vec::new(),
        delta: 6,
        return_at_eot: true,
    });
    g.players[0].deck = vec!["M9L6".into(); 3]; // deck cards for the bonus/handover draws
    g.players[1].deck = vec!["M9L6".into(); 3];
    let mut e = Engine::new(g, &reg);
    // Digivolve L6 → L7: matches the cond → discount applied + the instance queued for EOT return.
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    {
        let c = e.committed();
        // It's on the field as the Lv.7 now, and queued for return.
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(
            c.pending_eot_returns
                .iter()
                .map(|pending| pending.iid)
                .collect::<Vec<_>>(),
            vec![1],
            "the digivolved instance is queued for end-of-turn return"
        );
    }
    // Pass to the genuine handover → the instance returns to the deck bottom.
    let r = e.act(Action::Pass);
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 1),
        "at end of turn the digivolved Digimon returned to the deck (off the field)"
    );
    assert!(
        c.pending_eot_returns.is_empty(),
        "the return queue is drained at the handover"
    );
}

#[test]
fn m9_plain_discount_does_not_queue_a_return() {
    // A `return_at_eot: false` discount (BT1-109 shape) consumes WITHOUT queueing a return.
    let reg = Registry::new(vec![&M9_L6, &M9_L7]);
    let mut g = main_game();
    g.memory = 10;
    g.players[0].battle.push(on_field(1, "M9L6"));
    g.players[0].hand = vec!["M9L7".into()];
    g.next_digivolve_discount_cond = Some(DigivolveDiscountCond {
        color: Some(Color::White),
        from_level: Some(6),
        to_level: Some(7),
        to_traits: Vec::new(),
        delta: 6,
        return_at_eot: false,
    });
    g.players[0].deck = vec!["M9L6".into(); 2];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let r = drive(&mut e, r);
    assert_eq!(r, StepResult::Idle);
    assert!(
        e.committed().pending_eot_returns.is_empty(),
        "a return_at_eot=false discount queues no return"
    );
}

// ═══════════════════════════ M10: PlaceHandCardUnderAsDigivolution.bottom ═══════════════════════════

// BT5-094 shape: "[Main] place 1 red Lv.4-or-below Digimon from your hand under 1 of your Digimon as
// its BOTTOM digivolution card."
static M10_PLACER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let me = ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0));
                // Place hand card at idx 0 under self, at the BOTTOM.
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceHandCardUnderAsDigivolution {
                        host: me,
                        hand_index: 0,
                        bottom: true,
                    },
                ]))
            },
        },
    )],
    ..dgm("M10P", &[Color::Red], 4, 5000)
};

static M10_UNDER0: CardDef = dgm("M10U0", &[Color::Red], 3, 2000);
static M10_HAND: CardDef = dgm("M10H", &[Color::Red], 3, 2000);

#[test]
fn m10_bottom_places_at_stack_index_zero() {
    let reg = Registry::new(vec![&M10_PLACER, &M10_UNDER0, &M10_HAND]);
    let mut g = main_game();
    // A stack [under0, placer] — placing at the BOTTOM (true) inserts BELOW under0 at index 0.
    g.players[0].battle.push(stack(1, &["M10U0", "M10P"]));
    g.players[0].hand = vec!["M10H".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    let inst = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        inst.stack(),
        vec!["M10H".to_string(), "M10U0".to_string(), "M10P".to_string()],
        "bottom=true inserts the hand card at the BOTTOM of the stack (index 0)"
    );
}

#[test]
fn m10_below_top_default_unchanged() {
    // bottom=false (NEW-3, BT3-019) places directly BELOW the active top — regression guard.
    static PLACER_BELOW: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let me = ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0));
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceHandCardUnderAsDigivolution {
                            host: me,
                            hand_index: 0,
                            bottom: false,
                        },
                    ]))
                },
            },
        )],
        ..dgm("M10PB", &[Color::Red], 4, 5000)
    };
    let reg = Registry::new(vec![&PLACER_BELOW, &M10_UNDER0, &M10_HAND]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M10U0", "M10PB"]));
    g.players[0].hand = vec!["M10H".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    let inst = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(
        inst.stack(),
        vec!["M10U0".to_string(), "M10H".to_string(), "M10PB".to_string()],
        "bottom=false inserts directly below the active top (NEW-3 unbroken)"
    );
}

// ═══════════════════════════ M11: ConditionalDigivolveFrom.from_name_contains ═══════════════════════════

fn always_true(_: &crate::card_def::PersistentCtx) -> bool {
    true
}

// BT5-111 box1 shape: "your [Omnimon] (in its name) can digivolve into this card for cost 4." Uses
// `from_name_contains` so "Omnimon Zwart"/"Omnimon (X Antibody)" qualify.
static M11_TARGET: CardDef = CardDef {
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: None,
        from_name_contains: Some("オメガモン"),
        from_pred: None,
        cost: 4,
        condition: always_true,
    }],
    ..dgm("M11TGT", &[Color::White], 7, 15000)
};

static OMNIMON_ZWART: CardDef = dgm("オメガモン ズワルト", &[Color::White], 6, 13000);
static OTHER_L6: CardDef = dgm("OtherL6", &[Color::White], 6, 12000);

#[test]
fn m11_from_name_contains_accepts_substring_match() {
    let reg = Registry::new(vec![&M11_TARGET, &OMNIMON_ZWART, &OTHER_L6]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, "オメガモン ズワルト")); // name CONTAINS "Omnimon"
    g.players[0].battle.push(on_field(2, "OtherL6")); // no "Omnimon" in name
    g.players[0].hand = vec!["M11TGT".into()];
    let sim = Reader::new(&g, &reg);
    assert!(
        sim.can_digivolve(0, 0, 1),
        "from_name_contains: an 'Omnimon …'-named source can digivolve into the target"
    );
    assert!(
        !sim.can_digivolve(0, 0, 2),
        "a non-オメガモン source does NOT satisfy the from_name_contains line"
    );
}

#[test]
fn m11_from_name_exact_still_works() {
    // Regression guard for BT2-111: a bare-bracket `from_name` (exact) line still matches.
    static EXACT_TARGET: CardDef = CardDef {
        conditional_digivolve_from: &[ConditionalDigivolveFrom {
            kind: DigivolveLineKind::EffectBox,
            from_name: Some("インプモン"),
            from_name_contains: None,
            from_pred: None,
            cost: 4,
            condition: always_true,
        }],
        ..dgm("M11EX", &[Color::Purple], 6, 11000)
    };
    static IMPMON: CardDef = dgm("インプモン", &[Color::Purple], 3, 2000);
    static IMPMON_X: CardDef = dgm("インプモン X", &[Color::Purple], 3, 2000);
    let reg = Registry::new(vec![&EXACT_TARGET, &IMPMON, &IMPMON_X]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, "インプモン")); // exact name
    g.players[0].battle.push(on_field(2, "インプモン X")); // contains but not exact
    g.players[0].hand = vec!["M11EX".into()];
    let sim = Reader::new(&g, &reg);
    assert!(
        sim.can_digivolve(0, 0, 1),
        "exact from_name still matches the bare-bracket [インプモン] line"
    );
    assert!(
        !sim.can_digivolve(0, 0, 2),
        "exact from_name does NOT loosen to a contains match (BT2-111 behaviour preserved)"
    );
}

// ───────────────────────────── shared test driver ─────────────────────────────

/// Drive the engine to `Idle`, answering any engine decision pessimistically (decline blocks /
/// mode 0 / empty pick). Used by tests whose action triggers incidental decisions (blocks,
/// security-related prompts) the test does not care about.
fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
    while r == StepResult::AwaitDecision {
        let kind = e.decision().map(|d| d.kind.selection_kind().clone());
        r = match kind {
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
