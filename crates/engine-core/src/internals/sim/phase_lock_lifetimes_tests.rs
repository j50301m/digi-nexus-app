use crate::*;

fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| (*c).into()).collect())
}

fn activate(card: &str, player: Pid, reg: &Registry) -> Game {
    let mut g = Game::new();
    g.turn = player;
    g.turn_count = 2;
    g.phase = Phase::Main;
    g.memory = if player == 0 { 20 } else { -20 };
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec!["ST1-02".into(); 10];
    }
    g.players[player].hand.push(card.into());
    let action = match card {
        "EX7-049" => {
            g.players[player].battle.push(inst(1, &["ST5-10"]));
            Action::Digivolve {
                player,
                hand_idx: 0,
                target: 1,
            }
        }
        "ST24-11" => {
            g.players[player].battle.push(inst(1, &["ST1-09"]));
            g.players[player]
                .battle
                .push(inst(2, &["ST1-12"]).with_stored_facedown(vec!["ST1-02".into()]));
            Action::Digivolve {
                player,
                hand_idx: 0,
                target: 1,
            }
        }
        "EX3-067" | "EX7-067" => {
            g.players[player].battle.push(inst(1, &["ST2-12"]));
            Action::UseOption {
                player,
                hand_idx: 0,
            }
        }
        _ => Action::PlayFromHand { player, idx: 0 },
    };
    let mut e = Engine::new(g, reg);
    crate::cards::common::act_scripted(
        &mut e,
        action,
        &if card == "ST24-11" {
            vec![Answer::Iids(vec![2])]
        } else {
            Vec::new()
        },
    );
    assert_eq!(
        e.committed().timed_auras.len(),
        1,
        "{card} on an empty opposing field"
    );
    let saved = serde_json::to_string(&e.snapshot()).unwrap();
    let restored = Engine::restore(serde_json::from_str(&saved).unwrap(), reg);
    assert_eq!(
        serde_json::to_value(e.game()).unwrap(),
        serde_json::to_value(restored.game()).unwrap()
    );
    restored.committed().clone()
}

fn check_later_recipients(card: &str, restriction: Restriction) {
    let reg = card_registry();
    for player in [0, 1] {
        let mut g = activate(card, player, &reg);
        for viewer in [0, 1] {
            let view = player_view(&g, viewer, &reg).expect("board query settles");
            let effect = &view.field_effects[0];
            assert_eq!(effect.affected, vec![1 - player]);
            assert_eq!(effect.origin.as_ref().unwrap().card, card);
            assert!(effect.origin.as_ref().unwrap().effect_ref.is_some());
            assert!(
                matches!(effect.expiry, FieldEffectExpiry::TurnEnd { turn_count: 3, player: p } if p == 1 - player)
            );
        }
        // The activating card has gone; the side-wide window survives it.
        g.players[player].battle.clear();
        g.players[1 - player].battle.push(inst(20, &["ST1-02"]));
        g.players[1 - player].breeding.push(inst(21, &["ST1-02"]));
        assert!(
            crate::state::restriction_active(&g, &reg, 20, restriction),
            "{card}"
        );
        assert!(
            !crate::state::restriction_active(&g, &reg, 21, restriction),
            "breeding: {card}"
        );
        let promoted = g.players[1 - player].breeding.pop().unwrap();
        g.players[1 - player].battle.push(promoted);
        assert!(
            crate::state::restriction_active(&g, &reg, 21, restriction),
            "promoted: {card}"
        );
        // A real Digimon's immunity turns the hostile period effect dormant immediately.
        g.players[1 - player].battle[0]
            .buffs
            .push(Buff::from_effect(
                BuffKind::Immune(Immunity::OpponentAllEffects),
                crate::DurationData::ThisTurn,
                None,
            ));
        assert!(
            !crate::state::restriction_active(&g, &reg, 20, restriction),
            "immune: {card}"
        );
        g.players[1 - player].battle[0].buffs.clear();
        assert!(crate::state::restriction_active(&g, &reg, 20, restriction));
        let mut e = Engine::new(g, &reg);
        crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
        assert_eq!(e.game().turn, 1 - player);
        assert_eq!(
            player_view(e.game(), player, &reg)
                .expect("board query settles")
                .field_effects
                .len(),
            1
        );
        crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
        assert!(
            player_view(e.game(), player, &reg)
                .expect("board query settles")
                .field_effects
                .is_empty(),
            "expired: {card}"
        );
        assert!(!crate::state::restriction_active(
            e.game(),
            &reg,
            20,
            restriction
        ));
    }
}

#[test]
fn later_ex4_021() {
    check_later_recipients("EX4-021", Restriction::Attack);
}

#[test]
fn later_ex7_049() {
    check_later_recipients("EX7-049", Restriction::Digivolve);
}

#[test]
fn later_ex3_053() {
    check_later_recipients("EX3-053", Restriction::Digivolve);
}

#[test]
fn later_ex3_067() {
    check_later_recipients("EX3-067", Restriction::Attack);
}

#[test]
fn later_bt18_028() {
    check_later_recipients("BT18-028", Restriction::Suspend);
}

#[test]
fn later_bt18_054() {
    check_later_recipients("BT18-054", Restriction::Unsuspend);
}

#[test]
fn later_bt18_056() {
    check_later_recipients("BT18-056", Restriction::Unsuspend);
}

#[test]
fn later_ex7_067() {
    check_later_recipients("EX7-067", Restriction::Attack);
}

#[test]
fn later_st24_11() {
    check_later_recipients("ST24-11", Restriction::Unsuspend);
}

#[test]
fn level_sources_and_orientation_are_live_in_both_directions() {
    let reg = card_registry();
    for (card, restriction) in [
        ("EX4-021", Restriction::Attack),
        ("EX7-049", Restriction::Digivolve),
        ("EX3-067", Restriction::Attack),
        ("BT18-028", Restriction::Suspend),
        ("EX7-067", Restriction::Attack),
        ("EX3-053", Restriction::Digivolve),
    ] {
        let mut g = activate(card, 0, &reg);
        g.players[1].battle.push(inst(20, &["ST1-02"]));
        assert!(crate::state::restriction_active(&g, &reg, 20, restriction));
        match card {
            "EX4-021" | "EX7-049" => g.players[1].battle[0]
                .stack
                .push(StackCard::up("ST1-09".into())),
            "EX3-053" => g.players[1].battle[0].suspended = true,
            _ => g.players[1].battle[0]
                .stack
                .insert(0, StackCard::up("ST1-01".into())),
        }
        assert!(
            !crate::state::restriction_active(&g, &reg, 20, restriction),
            "left filter: {card}"
        );
        g.players[1].battle[0] = inst(20, &["ST1-02"]);
        assert!(
            crate::state::restriction_active(&g, &reg, 20, restriction),
            "re-entered: {card}"
        );
    }
}

#[test]
fn q3422_unsuspended_tamer_cannot_take_a_treated_as_digimon_line() {
    let reg = card_registry();
    for card in ["EX3-053", "EX7-049"] {
        let mut g = activate(card, 0, &reg);
        g.turn = 1;
        g.memory = -10;
        g.players[1].battle.push(inst(20, &["ST1-12"]));
        g.players[1].hand.push("BT4-011".into());
        let action = Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 20,
        };
        let e = Engine::new(g.clone(), &reg);
        assert!(
            !legal_actions(e.game(), &reg)
                .expect("board query settles")
                .contains(&action),
            "{card}"
        );
        if card == "EX3-053" {
            g.players[1].battle[0].suspended = true;
            let mut e = Engine::new(g, &reg);
            assert!(
                legal_actions(e.game(), &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            crate::cards::common::act_scripted(&mut e, action, &[]);
            assert_eq!(
                e.game().players[1].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some("BT4-011")
            );
        }
    }
}

#[test]
fn phase_locks_include_later_digimon_exempt_tamers_and_end_at_the_phase() {
    let reg = card_registry();
    for card in ["BT2-049", "BT1-113"] {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 20;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec!["ST1-02".into(); 10];
        }
        let locked = if card == "BT2-049" { 1 } else { 0 };
        let action = if card == "BT2-049" {
            g.players[0].hand.push(card.into());
            Action::PlayFromHand { player: 0, idx: 0 }
        } else {
            g.players[0].battle.push(inst(1, &["ST1-02"]));
            g.players[1].security.push(SecCard::down(card.into()));
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }
        };
        let mut e = Engine::new(g, &reg);
        crate::cards::common::act_scripted(&mut e, action, &[]);
        let mut g = e.committed().clone();
        let row = &player_view(&g, 0, &reg)
            .expect("board query settles")
            .field_effects[0];
        assert!(
            matches!(row.expiry, FieldEffectExpiry::NextUnsuspend { player } if player == locked)
        );
        g.players[locked]
            .battle
            .push(inst(20, &["ST1-02"]).with_suspended(true));
        g.players[locked]
            .battle
            .push(inst(21, &["ST1-12"]).with_suspended(true));
        g.players[locked]
            .battle
            .push(
                inst(22, &["ST1-02"])
                    .with_suspended(true)
                    .with_buffs(vec![Buff::from_effect(
                        BuffKind::Immune(Immunity::OpponentAllEffects),
                        crate::DurationData::Permanent,
                        None,
                    )]),
            );
        assert!(!crate::state::restriction_active(
            &g,
            &reg,
            20,
            Restriction::Unsuspend
        ));
        g.turn_count += if g.turn == locked { 2 } else { 1 };
        g.turn = locked;
        g.memory = if locked == 0 { 3 } else { -3 };
        g.phase = Phase::Unsuspend;
        let mut e = Engine::new(g, &reg);
        crate::cards::common::act_scripted(&mut e, Action::AdvancePhase, &[]);
        let board = &e.game().players[locked].battle;
        assert!(
            board.iter().find(|i| i.iid == 20).unwrap().suspended,
            "{card}"
        );
        assert!(
            !board.iter().find(|i| i.iid == 21).unwrap().suspended,
            "Tamer: {card}"
        );
        assert!(
            !board.iter().find(|i| i.iid == 22).unwrap().suspended,
            "immune: {card}"
        );
        assert!(e.game().next_unsuspend_phase_locks.is_empty());
        assert!(
            player_view(e.game(), 0, &reg)
                .expect("board query settles")
                .field_effects
                .is_empty()
        );
    }
}

#[test]
fn chaosmon_locks_later_digimon_and_tamers() {
    let reg = card_registry();
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g.players[0].battle.push(inst(1, &["ST3-11"]));
    g.players[0].hand.push("BT20-037".into());
    g.players[0].deck.push("ST1-02".into());
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        },
        &[],
    );
    let mut g = e.committed().clone();
    assert_eq!(
        player_view(&g, 0, &reg)
            .expect("board query settles")
            .field_effects
            .len(),
        2
    );
    for (iid, card) in [(20, "ST1-02"), (21, "ST1-12")] {
        g.players[1].battle.push(inst(iid, &[card]));
        assert!(crate::state::restriction_active(
            &g,
            &reg,
            iid,
            Restriction::Unsuspend
        ));
        assert!(crate::state::restriction_active(
            &g,
            &reg,
            iid,
            Restriction::OnPlayEffects
        ));
    }
}

#[test]
fn field_effects_cover_dp_granted_effects_and_player_locks_without_a_log() {
    let reg = card_registry();
    for (card, kind, subject) in [
        ("ST1-14", "aura", "security"),
        ("EX1-068", "aura", "digimon"),
        ("EX1-072", "optionLock", "player"),
        ("BT8-097", "cant_play_digimon_by_effect", "player"),
    ] {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 20;
        g.next_iid = 20;
        for (iid, support) in [(1, "ST1-12"), (2, "ST2-12"), (3, "BT5-091")] {
            g.players[0].battle.push(inst(iid, &[support]));
        }
        g.players[0].hand.push(card.into());
        let mut e = Engine::new(g, &reg);
        crate::cards::common::act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        let saved = serde_json::to_string(e.committed()).unwrap();
        let mut g: Game = serde_json::from_str(&saved).unwrap();
        g.players[0].battle.clear();
        let view = player_view(&g, 1, &reg).expect("board query settles");
        assert_eq!(view.field_effects.len(), 1, "{card}");
        let row = &view.field_effects[0];
        assert_eq!(row.kind, kind);
        assert_eq!(row.subject, subject);
        assert_eq!(row.origin.as_ref().unwrap().card, card);
        if card == "EX1-068" {
            assert!(row.granted_effect.is_some());
        }
        if card == "ST1-14" {
            assert!(matches!(row.modifiers[0], ModifierView::Dp(7000)));
        }
    }
    let old: crate::state::TimedOptionLock = serde_json::from_str(r#"[1,"ThisTurn"]"#).unwrap();
    assert!(old.2.is_none());
}

#[test]
fn restored_invalid_field_effect_seats_are_ignored() {
    let reg = card_registry();
    let mut saved = serde_json::to_value(Game::new()).unwrap();
    saved["timed_field_restrictions"] = serde_json::json!([{
        "controller": 2, "side": "Opponent", "restriction": "Attack", "until": "ThisTurn", "provenance": null
    }]);
    saved["security_effects_suppressed_by"] = serde_json::json!(2);
    saved["timed_option_locks"] = serde_json::json!([[2, "ThisTurn"]]);
    saved["cant_play_digimon_by_effect"] = serde_json::json!(2);
    let g: Game = serde_json::from_value(saved).unwrap();
    assert!(
        player_view(&g, 0, &reg)
            .expect("board query settles")
            .field_effects
            .is_empty()
    );
}

fn period_board() -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 20;
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec!["ST1-02".into(); 10];
    }
    g
}

#[test]
fn rafflesimon_buff_survives_source_and_reaches_later_digimon() {
    let reg = card_registry();
    let mut g = period_board();
    g.players[0]
        .battle
        .push(inst(1, &["ST1-02", "ST1-02", "BT5-056"]));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::ActivateMain { iid: 1 },
        &[Answer::Indices(vec![0, 1])],
    );
    let mut g: Game = serde_json::from_str(&serde_json::to_string(e.committed()).unwrap()).unwrap();
    g.players[0].battle.clear();
    assert_eq!(
        player_view(&g, 1, &reg)
            .expect("board query settles")
            .field_effects[0]
            .origin
            .as_ref()
            .unwrap()
            .card,
        "BT5-056"
    );
    g.players[0].battle.push(inst(20, &["ST1-02"]));
    assert_eq!(effective_dp(&g, &reg, 20), 5000);
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
    assert_eq!(effective_dp(e.game(), &reg, 20), 3000);
    assert!(
        player_view(e.game(), 0, &reg)
            .expect("board query settles")
            .field_effects
            .is_empty()
    );
}

#[test]
fn keyword_or_is_live_and_does_not_double_count() {
    let reg = card_registry();
    let mut g = period_board();
    g.players[0].battle.push(inst(1, &["ST5-14"]));
    g.players[0].hand.push("BT3-106".into());
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        &[],
    );
    let mut g = e.committed().clone();
    assert_eq!(
        player_view(&g, 0, &reg)
            .expect("board query settles")
            .field_effects
            .len(),
        1
    );
    g.players[0]
        .battle
        .push(inst(20, &["ST1-02"]).with_buffs(vec![
            Buff::from_effect(
                BuffKind::Keyword(Kw::Blocker),
                crate::DurationData::ThisTurn,
                None,
            ),
            Buff::from_effect(
                BuffKind::Keyword(Kw::Reboot),
                crate::DurationData::ThisTurn,
                None,
            ),
        ]));
    let bonus = |g: &Game| {
        collect_modifiers(g, &reg, 20)
            .iter()
            .filter(|m| **m == Modifier::Keyword(Property::SecurityAttack(1)))
            .count()
    };
    assert_eq!(bonus(&g), 1);
    g.players[0].battle[1].buffs.clear();
    assert_eq!(bonus(&g), 0);
}

#[test]
fn digiburst_recipient_accepts_other_counts_and_loses_it_on_evolution() {
    let reg = card_registry();
    let mut g = period_board();
    g.players[0]
        .battle
        .push(inst(1, &["ST1-02", "ST1-02", "ST1-02", "BT5-057"]));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::ActivateMain { iid: 1 },
        &[Answer::Indices(vec![0, 1, 2])],
    );
    let mut g = e.committed().clone();
    g.players[0].battle.clear();
    g.players[0].battle.push(inst(20, &["BT5-056"]));
    assert!(has_keyword(&g, &reg, 20, Property::SecurityAttack(1)));
    g.players[0].battle[0]
        .stack
        .push(StackCard::up("ST1-09".into()));
    assert!(!has_keyword(&g, &reg, 20, Property::SecurityAttack(1)));
}

#[test]
fn leopardmon_color_or_trait_is_live_after_source_leaves() {
    let reg = card_registry();
    let mut g = period_board();
    g.players[0].battle.push(inst(1, &["BT13-056"]));
    g.players[0].hand.push("ST1-02".into());
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
    let mut g = e.committed().clone();
    g.players[0].battle.clear();
    assert_eq!(
        player_view(&g, 0, &reg)
            .expect("board query settles")
            .field_effects
            .len(),
        1
    );
    for card in ["ST4-02", "BT13-112"] {
        g.players[0].battle = vec![inst(20, &[card])];
        assert!(has_keyword(&g, &reg, 20, Property::Blocker), "{card}");
    }
    g.players[0].battle = vec![inst(20, &["ST1-02"])];
    assert!(!has_keyword(&g, &reg, 20, Property::Blocker));
    g.players[0].battle[0].buffs.push(Buff::from_effect(
        BuffKind::AddColor(Color::Green),
        crate::DurationData::ThisTurn,
        None,
    ));
    assert!(has_keyword(&g, &reg, 20, Property::Blocker));
}

#[test]
fn suspended_trait_immunity_is_live_in_both_directions() {
    let reg = card_registry();
    let mut g = period_board();
    g.players[0].hand.push("BT25-059".into());
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::PlayFromHand { player: 0, idx: 0 },
        &[Answer::Iids(vec![])],
    );
    let mut g = e.committed().clone();
    g.players[0].battle.clear();
    assert_eq!(
        player_view(&g, 0, &reg)
            .expect("board query settles")
            .field_effects
            .len(),
        1
    );
    for card in ["BT25-059", "BT25-018"] {
        g.players[0].battle = vec![inst(20, &[card]).with_suspended(true)];
        assert!(
            collect_modifiers(&g, &reg, 20)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "{card}"
        );
        g.players[0].battle[0].suspended = false;
        assert!(
            !collect_modifiers(&g, &reg, 20)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        );
    }
}

#[test]
fn golden_ripper_granted_attack_reaches_later_digimon() {
    let reg = card_registry();
    let mut g = period_board();
    g.players[0].battle.push(inst(1, &["ST3-12"]));
    g.players[0].hand.push("BT1-104".into());
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        &[],
    );
    let mut g = e.committed().clone();
    g.players[0].battle.clear();
    g.players[0].battle.push(inst(20, &["ST1-02"]));
    g.players[1].battle.push(inst(21, &["ST1-09"]));
    g.players[1].security.push(SecCard::down("ST1-13".into()));
    let mut e = Engine::new(g, &reg);
    crate::cards::common::act_scripted(
        &mut e,
        Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        },
        &[Answer::Iids(vec![21])],
    );
    assert_eq!(effective_dp(e.game(), &reg, 21), 5000);
}

#[test]
fn security_period_ends_with_the_current_opponent_turn_q1776() {
    let reg = card_registry();
    for player in [0, 1] {
        for card in ["BT11-103", "BT13-106"] {
            let mut g = period_board();
            g.turn = 1 - player;
            g.memory = if g.turn == 0 { 5 } else { -5 };
            let fixture_turn = g.turn;
            g.players[fixture_turn].battle.push(inst(1, &["ST1-09"]));
            g.players[player].security.push(card.into());
            let mut e = Engine::new(g, &reg);
            let answers = if card == "BT13-106" {
                vec![Answer::Iids(vec![1])]
            } else {
                vec![]
            };
            crate::cards::common::act_scripted(
                &mut e,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                &answers,
            );
            let view = player_view(e.game(), player, &reg).expect("board query settles");
            assert_eq!(view.field_effects.len(), 1, "{card}");
            assert!(
                matches!(view.field_effects[0].expiry,
                FieldEffectExpiry::TurnEnd { turn_count: 2, player: p } if p == 1 - player),
                "{card}"
            );
            if card == "BT13-106" {
                assert_eq!(effective_dp(e.game(), &reg, 1), 4000);
            }
            crate::cards::common::act_scripted(&mut e, Action::Pass, &[]);
            assert_eq!(e.game().turn, player);
            assert!(
                player_view(e.game(), player, &reg)
                    .expect("board query settles")
                    .field_effects
                    .is_empty(),
                "{card}"
            );
            assert_eq!(effective_dp(e.game(), &reg, 1), 7000);
        }
    }
}
