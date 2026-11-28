//! `legal_actions` enumeration + `PlayerView` hidden-information filtering.
//! Builds throwaway `CardDef` statics and drives them through the public surface.

use crate::*;

const fn dgm(number: &'static str, colors: &'static [Color], level: u8, cost: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors,
        level: CardNumber::new(level),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(cost),
        ..CardDef::EMPTY
    }
}

static D3: CardDef = dgm("D3", &[Color::Red], 3, 3);
static D5: CardDef = dgm("D5", &[Color::Red], 5, 5);
static BLUE3: CardDef = dgm("B3", &[Color::Blue], 3, 3);

// A Lv4 red Digimon that digivolves from a Lv3 red.
static D4: CardDef = CardDef {
    number: "D4",
    name: "D4",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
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
    ..CardDef::EMPTY
};

// A blue Option (its §4-22 color requirement = a blue field Digimon/Tamer).
static OPT_BLUE: CardDef = CardDef {
    number: "OPTB",
    name: "OptBlue",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

// A Digimon with a [Main] [Once Per Turn] effect (gain 1 memory for player 0).
static MAIN_OPT: CardDef = CardDef {
    number: "MOPT",
    name: "MainOpt",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g
}

// ───────────────────────────── legal_actions ─────────────────────────────

#[test]
fn winner_set_yields_no_actions() {
    let reg = Registry::new(vec![&D3]);
    let mut g = main_game();
    g.players[0].hand = vec!["D3".into()];
    g.result = Some(crate::GameResult::Win { player: 1 });
    assert!(
        legal_actions(&g, &reg)
            .expect("board query settles")
            .is_empty()
    );
}

#[test]
fn non_main_phase_lists_only_advance() {
    let reg = Registry::new(vec![&D3]);
    let mut g = main_game();
    g.players[0].hand = vec!["D3".into()];
    g.players[0].battle.push(on_field(1, "D3"));
    for ph in [Phase::Unsuspend, Phase::Draw, Phase::Breeding] {
        g.phase = ph;
        assert_eq!(
            legal_actions(&g, &reg).expect("board query settles"),
            vec![Action::AdvancePhase]
        );
    }
}

#[test]
fn main_phase_lists_play_and_pass_without_advance() {
    // `Pass` is the sole turn-ending control in Main. `AdvancePhase` there was a
    // pure no-op while memory had not crossed (§6-6-4 postpone) and otherwise identical to
    // `Pass` — offering it only baited bots into empty turns. Reverting the legal.rs change
    // (re-adding AdvancePhase to the Main branch) fails the assert below.
    let reg = Registry::new(vec![&D3]);
    let mut g = main_game();
    g.players[0].hand = vec!["D3".into()];
    let acts = legal_actions(&g, &reg).expect("board query settles");
    assert!(
        !acts.contains(&Action::AdvancePhase),
        "AdvancePhase is not offered in Main"
    );
    assert!(acts.contains(&Action::Pass));
    assert!(acts.contains(&Action::PlayFromHand { player: 0, idx: 0 }));
}

#[test]
fn deep_negative_memory_requires_full_payment_capacity() {
    let reg = Registry::new(vec![&D3]);
    let mut g = main_game();
    g.memory = -8;
    g.players[0].hand = vec!["D3".into()];
    let action = Action::PlayFromHand { player: 0, idx: 0 };
    assert!(
        !legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&action)
    );
    let mut engine = Engine::new(g, &reg);
    assert_eq!(engine.act(action.clone()), StepResult::Idle);
    let after = engine.committed();
    assert_eq!(after.memory, -8);
    assert_eq!(after.players[0].hand, vec!["D3".to_string()]);
    assert!(after.players[0].battle.is_empty());
    assert!(after.players[0].trash.is_empty());
    // The refused play still settles the already-negative turn.
    assert_eq!(after.turn, 1);
    let mut enough = main_game();
    enough.memory = -7;
    enough.players[0].hand = vec!["D3".into()];
    assert!(
        legal_actions(&enough, &reg)
            .expect("board query settles")
            .contains(&action)
    );
}

#[test]
fn non_turn_player_actions_not_listed() {
    // legal_actions only enumerates the turn player's top-level actions.
    let reg = Registry::new(vec![&D3]);
    let mut g = main_game(); // turn = 0
    g.players[1].hand = vec!["D3".into()];
    let acts = legal_actions(&g, &reg).expect("board query settles");
    assert!(
        !acts
            .iter()
            .any(|a| matches!(a, Action::PlayFromHand { player: 1, .. }))
    );
}

#[test]
fn digivolve_listed_only_when_requirement_matches() {
    let reg = Registry::new(vec![&D3, &D4]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(10, "D3")); // Lv3 red source
    g.players[0].hand = vec!["D4".into()];
    assert!(
        legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 10,
            })
    );

    // Wrong source (Lv5) — no matching line → not listed.
    let reg2 = Registry::new(vec![&D5, &D4]);
    let mut g2 = main_game();
    g2.players[0].battle.push(on_field(20, "D5"));
    g2.players[0].hand = vec!["D4".into()];
    assert!(
        !legal_actions(&g2, &reg2)
            .expect("board query settles")
            .contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 20,
            })
    );
}

#[test]
fn use_option_listed_only_when_color_requirement_met() {
    // Blue Option, but only a RED Digimon on field → §4-22 unmet → not listed.
    let reg = Registry::new(vec![&OPT_BLUE, &D3, &BLUE3]);
    let mut g = main_game();
    g.players[0].hand = vec!["OPTB".into()];
    g.players[0].battle.push(on_field(10, "D3"));
    assert!(
        !legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&Action::UseOption {
                player: 0,
                hand_idx: 0,
            })
    );

    // Add a blue field Digimon → requirement met → now listed.
    g.players[0].battle.push(on_field(11, "B3"));
    assert!(
        legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&Action::UseOption {
                player: 0,
                hand_idx: 0,
            })
    );
}

#[test]
fn attack_target_must_be_a_suspended_opponent() {
    let reg = Registry::new(vec![&D3]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "D3")); // ready attacker
    g.players[1].battle.push(on_field(2, "D3")); // opponent, UNSUSPENDED

    let acts = legal_actions(&g, &reg).expect("board query settles");
    assert!(acts.contains(&Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    }));
    // §11-2-7-1: an unsuspended opponent Digimon is NOT a legal target.
    assert!(!acts.contains(&Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Digimon(2),
    }));

    // Suspend it → now a legal target.
    g.players[1].battle[0].suspended = true;
    assert!(
        legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            })
    );
}

#[test]
fn suspended_or_summoning_sick_attacker_cannot_attack() {
    let reg = Registry::new(vec![&D3]);

    let mut g = main_game();
    let mut atk = on_field(1, "D3");
    atk.suspended = true;
    g.players[0].battle.push(atk);
    assert!(
        !legal_actions(&g, &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::Attack { attacker: 1, .. }))
    );

    let mut g = main_game();
    let mut atk = on_field(2, "D3");
    atk.played_this_turn = true; // summoning sickness, no <Rush>
    g.players[0].battle.push(atk);
    assert!(
        !legal_actions(&g, &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::Attack { attacker: 2, .. }))
    );
}

#[test]
fn listed_actions_are_never_noops() {
    // Property: applying any listed action (except the deliberately-incomplete DigiXros
    // initiator stub) changes committed state or pauses on a decision.
    let reg = Registry::new(vec![&D3, &D4]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(10, "D3"));
    g.players[0].hand = vec!["D4".into(), "D3".into()];
    g.players[0].deck = vec!["D3".into(); 5];

    for act in legal_actions(&g, &reg).expect("board query settles") {
        if matches!(
            act,
            Action::AdvancePhase | Action::Pass | Action::DigiXros { .. }
        ) {
            continue;
        }
        let mut e = Engine::new(g.clone(), &reg);
        let before = serde_json::to_string(e.committed()).unwrap();
        let r = e.act(act.clone());
        let after = serde_json::to_string(e.committed()).unwrap();
        assert!(
            before != after || matches!(r, StepResult::AwaitDecision),
            "listed action was a no-op: {act:?}"
        );
    }
}

#[test]
fn activate_main_not_listed_after_once_per_turn_used() {
    // §15-14-1: a spent [Main] [Once Per Turn] would re-resolve as a no-op, so it must not
    // appear in `legal_actions` after its single use this turn.
    let reg = Registry::new(vec![&MAIN_OPT]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(7, "MOPT"));
    assert!(
        legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&Action::ActivateMain { iid: 7 })
    );

    let mut e = Engine::new(g.clone(), &reg);
    e.act(Action::ActivateMain { iid: 7 }); // spend the once-per-turn use
    let g2 = e.committed().clone();
    assert!(
        !legal_actions(&g2, &reg)
            .expect("board query settles")
            .contains(&Action::ActivateMain { iid: 7 })
    );
}

// ───────────────────────────── PlayerView ─────────────────────────────

#[test]
fn opponent_hand_and_secrets_are_counts_only() {
    let mut g = Game::new();
    g.players[0].hand = vec!["A".into(), "B".into()];
    g.players[1].hand = vec!["X".into(), "Y".into(), "Z".into()];
    g.players[1].deck = vec!["D".into(); 7];
    g.players[1].egg_deck = vec!["E".into(); 2];
    g.players[1].security = vec!["S".into(); 5];
    g.players[1].hidden = vec!["H".into()];

    let view = player_view(&g, 0, &Registry::new(vec![])).expect("board query settles");
    assert!(matches!(&view.players[0].hand, HandView::Owned(h) if h.len() == 2));
    assert!(matches!(&view.players[1].hand, HandView::Hidden { count } if *count == 3));
    assert_eq!(view.players[1].deck_count, 7);
    assert_eq!(view.players[1].egg_deck_count, 2);
    assert_eq!(view.players[1].hidden_count, 1);
    // §13: security contents hidden from BOTH players — count only on either side.
    assert_eq!(view.players[1].security_count, 5);
    assert!(!view.players[1].is_viewer && view.players[0].is_viewer);
}

#[test]
fn no_opponent_secret_leaks_in_serialized_view() {
    let mut g = Game::new();
    g.players[1].hand = vec!["SECRET_HAND".into()];
    g.players[1].deck = vec!["SECRET_DECK".into()];
    g.players[1].security = vec!["SECRET_SEC".into()];
    g.players[1].hidden = vec!["SECRET_HIDDEN".into()];

    let json = serde_json::to_string(
        &player_view(&g, 0, &Registry::new(vec![])).expect("board query settles"),
    )
    .unwrap();
    for secret in ["SECRET_HAND", "SECRET_DECK", "SECRET_SEC", "SECRET_HIDDEN"] {
        assert!(!json.contains(secret), "leaked {secret}");
    }
}

// (`facedown_instance_masked_faceup_visible` was deleted with `Instance::facedown` —
// round 5, user ruling U3: a field instance cannot be face down, so there is nothing to mask.)

#[test]
fn player_view_serde_roundtrips() {
    let mut g = Game::new();
    g.turn = 1;
    g.phase = Phase::Main;
    g.memory = -2;
    g.turn_count = 3;
    g.players[0].hand = vec!["A".into()];
    g.players[1].battle.push(on_field(5, "X"));

    let json = serde_json::to_string(
        &player_view(&g, 1, &Registry::new(vec![])).expect("board query settles"),
    )
    .unwrap();
    let back: PlayerView = serde_json::from_str(&json).unwrap();
    assert_eq!(serde_json::to_string(&back).unwrap(), json);
}

// A face-up battle Digimon projects live DP (printed + active modifiers, §2-5)
// and surfaces its active modifiers for the inspector.
#[test]
fn instance_view_projects_effective_dp_and_modifiers() {
    let reg = Registry::new(vec![&D3]); // D3: printed DP 3000
    let mut g = Game::new();
    let mut inst = on_field(5, "D3");
    *inst.buffs_mut() = vec![
        Buff::rule(BuffKind::Dp(2000), crate::DurationData::Permanent),
        Buff::rule(
            BuffKind::Keyword(Kw::Blocker),
            crate::DurationData::Permanent,
        ),
    ];
    g.players[0].battle.push(inst);

    let iv = &player_view(&g, 0, &reg)
        .expect("board query settles")
        .players[0]
        .battle[0];
    assert_eq!(iv.effective_dp, Some(5000)); // 3000 printed + 2000 buff
    assert!(
        iv.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::Dp(2000)))
    );
    assert!(
        iv.modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::Keyword { name, .. } if name == "Blocker"))
    );
}

// Live DP/modifiers are battle-only — a breeding instance (effects dormant, §3-4-7)
// reports `None`/empty so the UI shows the printed value. (The face-down-instance half of this
// test went with `Instance::facedown`, U3.)
#[test]
fn instance_view_reports_live_dp_in_both_field_zones() {
    let reg = Registry::new(vec![&D3]);
    let mut g = Game::new();
    g.players[0].breeding.push(on_field(1, "D3"));
    g.players[0].battle.push(on_field(2, "D3"));

    let view = player_view(&g, 0, &reg).expect("board query settles");
    assert_eq!(view.players[0].breeding[0].effective_dp, Some(3000));
    assert!(view.players[0].breeding[0].modifiers.is_empty());
    assert_eq!(
        view.players[0].battle[0].effective_dp,
        Some(3000),
        "the battle instance reports its live DP"
    );
}

#[test]
fn option_card_offers_use_not_play() {
    // §7-1 vs §9-1: an Option card in hand is USED (UseOption), never PLAYED — listing
    // PlayFromHand for it dropped a junk, effect-less instance onto the field (the
    // reported "打出選項卡 → 沒有效果觸發" bug).
    let reg = Registry::new(vec![&OPT_BLUE, &BLUE3]);
    let mut g = main_game();
    g.players[0].hand = vec!["OPTB".into()];
    g.players[0].battle.push(on_field(11, "B3")); // blue field Digimon → §4-22 met
    let acts = legal_actions(&g, &reg).expect("board query settles");
    assert!(
        !acts.contains(&Action::PlayFromHand { player: 0, idx: 0 }),
        "an Option card must NOT offer PlayFromHand; got {acts:?}"
    );
    assert!(
        acts.contains(&Action::UseOption {
            player: 0,
            hand_idx: 0,
        }),
        "an Option card must offer UseOption; got {acts:?}"
    );
}
