//! Synthetic boundary controls; whole-card acceptance is in LM-020.
use super::{BoxIdx, EffectSource, Sim};
use crate::*;
static TOKEN: CardDef = CardDef {
    number: "T553-TOKEN",
    name: "Placement token",
    token: true,
    card_type: CardType::Digimon,
    level: CardNumber::new(3),
    dp: CardNumber::new(6000),
    ..CardDef::EMPTY
};
#[test]
fn blocked_deck_destination_keeps_the_card_and_still_shuffles_the_remainder() {
    let registry = Registry::new(cards::all_cards());
    let mut game = Game::new();
    game.players[1].deck = vec!["BT1-027".into()];
    game.players[1].security = vec![SecCard::up("ST1-16".into())];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let held = sim
        .apply_sequence(
            vec![crate::OpData::BeginReveal { player: 1, n: 1 }],
            None,
            0,
            0,
        )
        .unwrap()
        .reveal_batch(0)
        .unwrap();
    assert!(
        !sim.reveal_all_security_choose(1, RevealedSecurityDestination::DeckTop, 0, 0)
            .unwrap()
    );
    assert_eq!(sim.game.players[1].security.len(), 1);
    assert!(!sim.game.players[1].security[0].faceup);
    assert!(sim.game.players[1].deck.is_empty());
    assert!(sim.game.players[1].trash.is_empty());
    assert_eq!(
        sim.game
            .owned_deck_reveal(held.0)
            .unwrap()
            .slots
            .iter()
            .flatten()
            .count(),
        1
    );
    assert!(
        !sim.events
            .iter()
            .any(|e| matches!(e, ClientEvent::Moved { .. }))
    );
    assert!(
        sim.events
            .iter()
            .any(|e| matches!(e, ClientEvent::SecurityShuffled { player: 1 }))
    );
}
#[test]
fn malformed_and_empty_security_are_noops() {
    let registry = Registry::new(cards::all_cards());
    let mut game = Game::new();
    let mut sim = Sim::new(&mut game, &registry, &[]);
    for player in [0, 2, usize::MAX] {
        assert!(
            !sim.reveal_all_security_choose(player, RevealedSecurityDestination::DeckTop, 0, 0)
                .unwrap()
        );
    }
    assert!(!sim.events.iter().any(|e| matches!(
        e,
        ClientEvent::SecurityRevealedAll { .. } | ClientEvent::Moved { .. }
    )));
}
fn natural_match() -> (Game, Registry) {
    let registry = Registry::new(cards::all_cards());
    let mut game = Game::new();
    game.turn = 1;
    game.phase = Phase::Unsuspend;
    game.memory = -3;
    game.players[0].battle = vec![
        Instance::new(1, vec!["BT1-007".into(), "BT1-057".into(), "LM-020".into()]),
        Instance::new(2, vec!["LM-020".into()]),
    ];
    game.players[1].battle = vec![Instance::new(3, vec!["BT1-063".into()])];
    game.players[1].deck = vec!["BT1-027".into(); 3];
    let mut e = Engine::new(game, &registry);
    e.act(Action::AdvancePhase);
    for _ in 0..16 {
        let Some(d) = e.decision() else {
            return (e.committed().clone(), registry);
        };
        let a = match d.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::ChooseMode { .. } => Answer::Number(0),
            DecisionKind::Confirm | DecisionKind::YesNo => Answer::Bool(true),
            kind => panic!("{kind:?}"),
        };
        e.resume(d.kind.selected_answer(a));
    }
    panic!("Unfinished match")
}
#[test]
fn natural_declared_immunity_preserves_self_and_inherited_but_bars_both_other_sides() {
    let (mut game, registry) = natural_match();
    let mut sim = Sim::new(&mut game, &registry, &[]);
    for (number, iid, box_, controller, allowed) in [
        ("LM-020", 1, BoxIdx::Effect(1), 0, true),
        ("BT1-007", 1, BoxIdx::Effect(0), 0, true),
        ("LM-020", 2, BoxIdx::Effect(1), 0, false),
        ("BT1-063", 3, BoxIdx::Effect(0), 1, false),
    ] {
        let before = effective_dp(sim.game, &registry, 1);
        let source = EffectSource::effect(number, box_).on_instance(Some(iid));
        sim.apply_sequence(
            vec![crate::OpData::ModifyDp {
                iid: 1,
                delta: 1000,
                duration: crate::DurationData::ThisTurn,
            }],
            Some(source),
            controller,
            0,
        )
        .unwrap();
        assert_eq!(
            effective_dp(sim.game, &registry, 1),
            before + if allowed { 1000 } else { 0 },
            "{number} {iid}"
        );
    }
}
#[test]
fn token_cost_is_deemed_paid_without_security_increase() {
    let mut defs = cards::all_cards();
    defs.push(&TOKEN);
    let registry = Registry::new(defs);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 10;
    game.players[0].battle = vec![
        Instance::new(1, vec!["BT1-057".into()]),
        Instance::new(2, vec![TOKEN.number.into()]),
    ];
    game.players[0].hand = vec!["LM-020".into()];
    game.players[0].deck = vec!["BT1-027".into(); 5];
    game.players[1].security = vec!["ST1-16".into()];
    let mut e = Engine::new(game, &registry);
    e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    for _ in 0..20 {
        let Some(d) = e.decision() else { break };
        let a = match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![2]),
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseMode { .. } | DecisionKind::ChooseNumber { .. } => {
                Answer::Number(0)
            }
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            kind => panic!("{kind:?}"),
        };
        e.resume(d.kind.selected_answer(a));
    }
    assert!(e.decision().is_none());
    assert_eq!(e.committed().players[0].battle.len(), 1);
    assert!(e.committed().players[0].security.is_empty());
    assert!(e.committed().players[0].trash.is_empty());
    assert_eq!(
        e.committed().players[1].deck.last().unwrap().as_str(),
        "ST1-16"
    );
    assert!(e.committed().players[1].security.is_empty());
}
