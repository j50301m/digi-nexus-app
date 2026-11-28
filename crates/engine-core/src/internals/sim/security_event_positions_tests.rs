use crate::*;

fn stack(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| (*c).to_string()).collect())
}

fn base() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 4;
    game.next_iid = 100;
    game.memory = 10;
    for player in &mut game.players {
        player.deck = vec!["ST1-02".into(); 20];
        player.security = vec!["ST1-02".into(); 3];
    }
    game
}

#[test]
fn boutmon_does_not_evolve_after_a_security_check() {
    let reg = Registry::new(cards::all_cards());
    let mut game = base();
    game.turn = 1;
    game.memory = -10;
    game.players[0].battle = vec![stack(1, &["BT17-086", "BT17-036"])];
    game.players[0].battle[0].suspended = true;
    game.players[0].hand = vec!["BT17-040".into()];
    game.players[1].battle = vec![stack(2, &["ST1-03"])];
    let mut engine = Engine::new(game, &reg);
    assert_eq!(
        engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert!(engine.decision().is_none(), "a check is not effect trash");
    assert_eq!(engine.committed().players[0].security.len(), 2);
    assert_eq!(engine.committed().players[0].hand.len(), 1);
}

#[test]
fn bulkmon_does_not_recover_after_a_security_check() {
    let reg = Registry::new(cards::all_cards());
    let mut game = base();
    game.turn = 1;
    game.memory = -10;
    game.players[0].battle = vec![stack(1, &["BT17-086", "BT17-034"])];
    game.players[0].battle[0].suspended = true;
    game.players[1].battle = vec![stack(2, &["ST1-03"])];
    let mut engine = Engine::new(game, &reg);
    assert_eq!(
        engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(
        engine.committed().players[0].security.len(),
        2,
        "the checked card leaves security before it is trashed"
    );
}

#[test]
fn kari_does_not_offer_suspend_after_a_security_check() {
    let reg = Registry::new(cards::all_cards());
    let mut game = base();
    game.turn = 1;
    game.memory = -10;
    game.players[0].battle = vec![stack(1, &["BT15-084"])];
    game.players[1].battle = vec![stack(2, &["ST1-03"])];
    let mut engine = Engine::new(game, &reg);
    assert_eq!(
        engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert!(engine.decision().is_none());
}

#[test]
fn dorugreymon_observes_another_digimons_blocked_attack() {
    let reg = Registry::new(cards::all_cards());
    let mut game = base();
    game.players[0].battle = vec![stack(1, &["BT16-087", "BT16-061"]), stack(2, &["ST1-03"])];
    game.players[0].hand = vec!["BT16-064".into()];
    game.players[1].battle = vec![stack(3, &["ST5-08"])];
    let mut engine = Engine::new(game, &reg);
    assert_eq!(
        engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.answer_choice(Answer::Iids(vec![3])),
        StepResult::AwaitDecision,
        "another Digimon's target switch must offer Dorugreymon's evolution"
    );
    assert_eq!(
        engine.decision().unwrap().prompt.source.as_deref(),
        Some("BT16-061")
    );
}

#[test]
fn sheepmon_can_end_another_digimons_blocked_attack() {
    let reg = Registry::new(cards::all_cards());
    let mut game = base();
    game.players[0].battle = vec![stack(1, &["BT16-032"]), stack(2, &["ST1-03"])];
    game.players[1].battle = vec![stack(3, &["ST5-08"])];
    let mut engine = Engine::new(game, &reg);
    assert_eq!(
        engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.answer_choice(Answer::Iids(vec![3])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.decision().unwrap().prompt.source.as_deref(),
        Some("BT16-032")
    );
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(
        engine.committed().players[0]
            .battle
            .iter()
            .any(|i| i.iid == 2),
        "the attack ends before battle"
    );
}

#[test]
fn direct_security_play_notifies_the_new_kari() {
    let registry = Registry::new(cards::all_cards());
    let mut game = base();
    game.players[0].security = vec!["BT15-084".into()];
    let mut sim = super::Sim::new(&mut game, &registry, &[]);
    assert!(sim.op_play_security_card_self(0, 0, 0).unwrap().took());
    assert!(
        sim.game
            .pending
            .iter()
            .any(|pending| pending.source == "BT15-084"
                && matches!(pending.event, crate::LiveEvent::SecurityRemoved { .. })),
        "Q6240: the entering Kari observes its simultaneous security removal"
    );
}

#[test]
fn barrier_trashing_kari_activates_its_effect_trash_box() {
    let registry = Registry::new(cards::all_cards());
    let mut game = base();
    game.players[0].battle = vec![stack(1, &["BT14-035"])];
    game.players[0].battle[0].suspended = true;
    game.players[0].security = vec!["BT15-084".into()];
    game.players[1].battle = vec![stack(2, &["ST1-11"])];
    game.turn = 1;
    game.memory = -10;
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1)
        }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision,
        "Barrier directly trashes Kari by effect, so its head box must ask for an opponent target"
    );
    assert_eq!(
        engine.decision().unwrap().prompt.source.as_deref(),
        Some("BT15-084")
    );
}

#[test]
fn revealed_security_trash_is_removal_not_direct_trash() {
    let registry = Registry::new(cards::all_cards());
    let mut game = base();
    game.players[0].security = vec!["BT15-084".into()];
    game.players[0].battle = vec![stack(1, &["BT15-084"])];
    let mut sim = super::Sim::new(&mut game, &registry, &[]);
    assert!(
        sim.reveal_all_security_choose(0, RevealedSecurityDestination::Trash, 1, 0)
            .unwrap()
    );
    assert!(!sim.game.pending.is_empty());
    for pending in &sim.game.pending {
        assert!(matches!(
            pending.event,
            crate::LiveEvent::SecurityRemoved {
                cause: SecurityRemovalCause::EffectOtherRemoval,
                ..
            }
        ));
        assert_eq!(
            pending.iid,
            Some(1),
            "Q2583: the revealed card's own effect-trash box does not trigger"
        );
    }
}
