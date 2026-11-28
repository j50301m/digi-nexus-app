//! Official-glossary keyword timing corrections:
//! * §16-23 ＜Raid＞: with several opponent Digimon TIED for the highest DP, the retarget
//!   pick offers EVERY tied candidate — the attacking player chooses among them, the
//!   engine must not collapse the tie to a single Digimon;
//! * §16-19 ＜Armor Purge＞: the official glossary says "Digimon with no digivolution
//!   cards can't activate this effect" — a 1-card stack is never offered the gate and
//!   the deletion goes straight through.

use crate::*;

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(1),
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

/// The ＜Raid＞ attacker.
static RAIDER: CardDef = CardDef {
    properties: &[Property::Raid],
    ..dgm("T-RAIDER", 6, 6000)
};
/// Two field copies of this card tie for the opponent's highest DP.
static TIED: CardDef = dgm("T-TIED", 4, 4000);
/// Strictly below the tie — must NOT appear among the retarget candidates.
static SMALL: CardDef = dgm("T-SMALL", 3, 3000);

/// A plain ＜Armor Purge＞ carrier.
static AP: CardDef = CardDef {
    properties: &[Property::ArmorPurge],
    ..dgm("T-AP", 4, 3000)
};
/// A vanilla under-card.
static UND: CardDef = dgm("T-UND", 3, 2000);
/// The opponent's removal: `[On Play]` delete the fixed instance 20.
static KILL: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(20),
                }]))
            },
        },
    )],
    ..dgm("T-KIL", 3, 2000)
};

// §16-23: two opponent Digimon tied for the highest DP → the ＜Raid＞ retarget pick
// offers BOTH (and not the lower one); the attacker may choose either. Collapse the
// candidate set to one Digimon (the old fixed-pick shape) and this fails.
#[test]
fn raid_tie_offers_all_tied_candidates() {
    let r = Registry::new(vec![&RAIDER, &TIED, &SMALL]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.next_iid = 100;
    g.players[0].battle.push(inst(1, &["T-RAIDER"]));
    g.players[1].battle.push(inst(10, &["T-TIED"]));
    g.players[1].battle.push(inst(11, &["T-TIED"]));
    g.players[1].battle.push(inst(12, &["T-SMALL"]));
    g.players[1].security = vec!["T-UND".into()];
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the §16-23 retarget pick");
    assert_eq!(d.chooser, 0, "the ATTACKER chooses the Raid target");
    assert_eq!(
        d.kind,
        DecisionKind::ChooseDigimon {
            options: vec![10, 11], // exactly the tied-highest pair — 12 (3000) excluded
            min: 0,
            max: 1,
            allow_none: false,
        }
    );
    // Pick the FIRST tied candidate — the end-position bias a single-survivor scan
    // (e.g. max_by_key) would make unreachable.
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the chosen tied Digimon fought the 6000 attacker and was deleted"
    );
    assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    assert!(c.players[1].battle.iter().any(|i| i.iid == 12));
}

// §16-19 glossary: "Digimon with no digivolution cards can't activate this effect" —
// an effect deletion of a 1-card ＜Armor Purge＞ stack pauses for NO gate and just
// resolves. Revert the `keyword_payable` stack-size condition and this fails
// (the yes/no gate re-appears).
#[test]
fn single_card_armor_purge_gate_not_offered() {
    let r = Registry::new(vec![&AP, &KILL, &UND]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].hand = vec!["T-KIL".into()];
    g.players[1].battle.push(inst(20, &["T-AP"]));
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle,
        "no §16-19 gate on a stack with no digivolution cards"
    );
    let c = e.committed();
    assert!(
        c.players[1].battle.is_empty(),
        "the 1-card stack was deleted outright"
    );
    assert_eq!(c.players[1].trash, vec!["T-AP".to_string()]);
    assert!(
        e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::Deleted { .. })),
        "the deletion resolved (not a prevented leave)"
    );
}

// The control: WITH a digivolution card beneath, the same effect deletion still offers
// the §16-19 gate, and paying it trashes the top while the Digimon survives lowered.
#[test]
fn two_card_armor_purge_gate_still_offered() {
    let r = Registry::new(vec![&AP, &KILL, &UND]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].hand = vec!["T-KIL".into()];
    g.players[1].battle.push(inst(20, &["T-UND", "T-AP"]));
    let mut e = Engine::new(g, &r);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the §16-19 Armor Purge yes/no");
    assert_eq!(d.chooser, 1, "the carrier's controller answers the gate");
    assert!(
        matches!(d.kind, DecisionKind::YesNo),
        "expected the serial gate, got {:?}",
        d.kind
    );
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[1]
            .battle
            .iter()
            .any(|i| i.iid == 20 && i.stack() == vec!["T-UND".to_string()]),
        "the Digimon survives as the lowered top"
    );
    assert_eq!(
        c.players[1].trash,
        vec!["T-AP".to_string()],
        "the former top paid the §16-19 cost"
    );
}
