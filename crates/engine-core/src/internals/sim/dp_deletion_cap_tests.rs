//! Synthetic extreme modifier providers with real cards and public Engine actions.
use crate::*;

// These values exercise numeric representation; they are not formal card-pool claims.
macro_rules! provider {
    ($name:ident, $number:literal, $amount:expr) => {
        static $name: CardDef = CardDef {
            number: $number,
            name: $number,
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::DpDeletionCapBonus {
                        amount: $amount,
                        scope: DpDeletionCapScope::YourEffects,
                    }],
                },
            }],
            ..CardDef::EMPTY
        };
    };
}
provider!(MAXIMUM, "T-CAP-MAX", i32::MAX);
provider!(MINIMUM, "T-CAP-MIN", i32::MIN);
provider!(NEGATIVE_MAXIMUM, "T-CAP-NEG-MAX", -i32::MAX);
provider!(THOUSAND, "T-CAP-1000", 1000);

static NO_DP: CardDef = CardDef {
    number: "T-CAP-ABSENT-DP",
    name: "Synthetic absent DP",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    ..CardDef::EMPTY
};

fn registry() -> Registry {
    let mut cards = cards::all_cards();
    cards.extend([&MAXIMUM, &MINIMUM, &NEGATIVE_MAXIMUM, &THOUSAND, &NO_DP]);
    Registry::new(cards)
}

fn game(providers: &[&CardDef], enemy: &str) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 2;
    game.memory = 10;
    game.ensure_next_iid(100);
    for (index, provider) in providers.iter().enumerate() {
        game.players[0].battle.push(Instance::new(
            index as u32 + 1,
            vec![provider.number.into()],
        ));
    }
    game.players[1].battle = vec![
        Instance::new(50, vec![enemy.into()]),
        Instance::new(51, vec![NO_DP.number.into()]),
    ];
    for player in &mut game.players {
        player.deck = vec!["ST1-03".into(); 8];
        player.security = vec!["ST1-03".into(); 5];
    }
    game
}

fn same(left: &Engine<'_>, right: &Engine<'_>, registry: &Registry) {
    assert_eq!(
        serde_json::to_value(left.snapshot()).unwrap(),
        serde_json::to_value(right.snapshot()).unwrap()
    );
    assert_eq!(left.events(), right.events());
    for seat in 0..2 {
        assert_eq!(
            serde_json::to_value(player_view(left.committed(), seat, registry).unwrap()).unwrap(),
            serde_json::to_value(player_view(right.committed(), seat, registry).unwrap()).unwrap()
        );
    }
}

fn run<'a>(engine: &mut Engine<'a>, registry: &'a Registry, action: Action) {
    assert!(
        legal_actions(engine.committed(), registry)
            .expect("fixture action is legal")
            .contains(&action)
    );
    let mut result = engine.act(action);
    for _ in 0..12 {
        if result != StepResult::AwaitDecision {
            assert_eq!(result, StepResult::Idle);
            return;
        }
        let decision = engine.decision().unwrap();
        let raw = match decision.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![50], "absent DP is never numeric zero");
                Answer::Iids(vec![50])
            }
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::Confirm => Answer::Bool(true),
            other => panic!("unexpected decision {other:?}"),
        };
        let answer = decision.kind.selected_answer(raw);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        result = engine.resume(answer.clone());
        assert_eq!(restored.resume(answer), result);
        same(engine, &restored, registry);
        *engine = restored;
    }
    panic!("unfinished extreme-cap action: {:?}", engine.decision());
}

fn assert_absent_dp_was_rule_trashed(engine: &Engine<'_>) {
    // §17-1-3-2: no DP is a rule trash, not a numeric DP-0 or effect deletion.
    assert!(engine.events().iter().any(|event| matches!(event,
        ClientEvent::LeftField { card, reason: Some(LeaveReason::DigimonWithoutDp), to: Zone::Trash, .. }
        if card.iid == Some(51) && card.card.as_deref() == Some(NO_DP.number)
    )), "the missing-DP fixture must leave through its own rule: {:?}", engine.events());
    assert!(
        !engine.events().iter().any(|event| matches!(event,
            ClientEvent::Deleted { card, .. } if card.iid == Some(51)
        )),
        "missing DP must not become effect or DP-zero deletion: {:?}",
        engine.events()
    );
    assert!(
        engine.committed().players[1]
            .trash
            .iter()
            .any(|card| card.as_str() == NO_DP.number)
    );
}

fn play(providers: &[&CardDef], enemy: &str, deleted: bool) {
    let registry = registry();
    let mut game = game(providers, enemy);
    game.players[0].hand = vec!["P-001".into()];
    let mut engine = Engine::new(game, &registry);
    run(
        &mut engine,
        &registry,
        Action::PlayFromHand { player: 0, idx: 0 },
    );
    assert_eq!(
        engine.committed().players[1]
            .battle
            .iter()
            .all(|instance| instance.iid != 50),
        deleted
    );
    assert_absent_dp_was_rule_trashed(&engine);
    if deleted {
        assert!(engine.events().iter().any(
            |event| matches!(event, ClientEvent::Deleted { card, .. } if card.iid == Some(50))
        ));
    }
}

#[test]
fn single_maximum_provider_keeps_formal_agumon_play_representable() {
    play(&[&MAXIMUM], "ST1-05", true);
}

#[test]
fn single_maximum_provider_keeps_formal_wargreymon_attack_representable() {
    let registry = registry();
    let mut game = game(&[&MAXIMUM], "ST1-05");
    game.players[0]
        .battle
        .push(Instance::new(20, vec!["P-050".into()]));
    let mut engine = Engine::new(game, &registry);
    run(
        &mut engine,
        &registry,
        Action::Attack {
            attacker: 20,
            target: AttackTargetData::Player,
        },
    );
    assert!(
        engine.committed().players[1]
            .battle
            .iter()
            .all(|instance| instance.iid != 50)
    );
    assert_absent_dp_was_rule_trashed(&engine);
}

#[test]
fn two_maximum_providers_share_a_representable_bonus() {
    play(&[&MAXIMUM, &MAXIMUM], "ST1-05", true);
}

#[test]
fn two_minimum_providers_cannot_wrap_into_a_positive_deletion_cap() {
    play(&[&MINIMUM, &MINIMUM], "ST1-05", false);
}

#[test]
fn mixed_sign_cancellation_is_exact_before_clamping_in_every_provider_order() {
    for providers in [
        [&MAXIMUM, &THOUSAND, &NEGATIVE_MAXIMUM],
        [&MAXIMUM, &NEGATIVE_MAXIMUM, &THOUSAND],
        [&THOUSAND, &MAXIMUM, &NEGATIVE_MAXIMUM],
        [&THOUSAND, &NEGATIVE_MAXIMUM, &MAXIMUM],
        [&NEGATIVE_MAXIMUM, &MAXIMUM, &THOUSAND],
        [&NEGATIVE_MAXIMUM, &THOUSAND, &MAXIMUM],
    ] {
        play(&providers, "ST1-04", true);
    }
}

#[test]
fn conditional_printed_option_cap_uses_the_same_safe_boundary() {
    let registry = registry();
    let mut game = game(&[&MAXIMUM], "ST1-05");
    game.players[0].hand = vec!["BT2-093".into()];
    let mut engine = Engine::new(game, &registry);
    run(
        &mut engine,
        &registry,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
    );
    assert!(
        engine.committed().players[1]
            .battle
            .iter()
            .all(|instance| instance.iid != 50)
    );
    assert_absent_dp_was_rule_trashed(&engine);
}
