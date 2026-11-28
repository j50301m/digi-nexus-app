//! Who pushed a Digimon to 0 DP.
//!
//! A §17-1-3-1 rule deletion is not "deleted by an effect": `delete()` threads `by_player` and
//! `source` as `None` on purpose, because those two drive ＜Decoy＞ and §15-1-3 narrow immunity.
//! So the card the player wants named — whoever applied the DP reduction — cannot ride that
//! channel. It rides a display-only side table instead, and these tests pin both halves: the
//! naming works, and the rules channel stays empty.

use crate::sim::Sim;
use crate::*;

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

/// The Lv.5 Yellow that BT1-062 digivolves from (Lv.5 Yellow: cost 3).
static BASE5: CardDef = dgm("BSE5", 5, 6000);
/// The victim: 8000 DP exactly, so BT1-062's -8000 lands it on 0.
static PREY: CardDef = dgm("PRY4", 4, 8000);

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

fn deleted_events(events: &[ClientEvent]) -> Vec<&ClientEvent> {
    events
        .iter()
        .filter(|e| matches!(e, ClientEvent::Deleted { .. }))
        .collect()
}

/// The reported case, minimised: an opponent's effect reduces DP to 0, the rule check deletes,
/// and the player is told whose effect did it.
#[test]
fn a_zero_dp_deletion_names_the_effect_that_caused_it() {
    let reg = Registry::new(vec![&crate::cards::card_bt1_062::CARD, &BASE5, &PREY]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].hand = vec!["BT1-062".into()];
    g.players[0].battle.push(on_field(1, "BSE5"));
    g.players[1].battle.push(on_field(10, "PRY4"));
    let mut e = Engine::new(g, &reg);

    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    assert_eq!(r, StepResult::AwaitDecision, "the -8000 pick pauses");
    e.answer_choice(Answer::Iids(vec![10]));

    let deleted = deleted_events(e.events());
    assert_eq!(deleted.len(), 1, "the 0-DP Digimon is deleted");
    let ClientEvent::Deleted {
        cause,
        by,
        by_cards,
        ..
    } = deleted[0]
    else {
        unreachable!("filtered above")
    };
    assert_eq!(
        *cause,
        Cause::DpZero,
        "§17-1-3-1, not a battle or effect deletion"
    );
    assert_eq!(
        by_cards.as_slice(),
        ["BT1-062"],
        "the card whose effect pushed it to 0 is named"
    );
    assert!(
        by.is_none(),
        "`by` is the RULES channel (＜Decoy＞ / §15-1-3) and must stay empty for a rule deletion"
    );
}

/// M2: when several reductions add up to zero, all of them are named. Naming only the one that
/// happened to cross the line would be a guess presented as an explanation.
#[test]
fn every_source_that_contributed_is_named_when_several_add_up() {
    let reg = Registry::new(vec![&BASE5, &PREY]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.next_iid = 100;
    let mut victim = on_field(10, "PRY4"); // 8000 printed
    victim.buffs.push(Buff::rule(
        BuffKind::Dp(-5000),
        crate::DurationData::ThisTurn,
    ));
    victim.buffs.push(Buff::rule(
        BuffKind::Dp(-3000),
        crate::DurationData::ThisTurn,
    ));
    g.players[1].battle.push(victim);
    g.dp_attribution.push(DpAttribution {
        granted: false,
        effect_ref: None,
        iid: 10,
        source: "AAA-001".into(),
        invoked_from: None,
        source_owner: 0,
        delta: -5000,
        expires: crate::DurationData::ThisTurn,
        when: None,
        inherited: false,
        link: false,
        by_effect: None,
    });
    g.dp_attribution.push(DpAttribution {
        granted: false,
        effect_ref: None,
        iid: 10,
        source: "BBB-002".into(),
        invoked_from: None,
        source_owner: 0,
        delta: -3000,
        expires: crate::DurationData::ThisTurn,
        when: None,
        inherited: false,
        link: false,
        by_effect: None,
    });
    let mut e = Engine::new(g, &reg);
    e.act(Action::Pass);

    let deleted = deleted_events(e.events());
    assert_eq!(
        deleted.len(),
        1,
        "0 DP from two effects is still one deletion"
    );
    let ClientEvent::Deleted { by_cards, .. } = deleted[0] else {
        unreachable!("filtered above")
    };
    assert_eq!(
        by_cards.as_slice(),
        ["AAA-001", "BBB-002"],
        "both reductions are named, in the order they were applied"
    );
}

/// A positive modifier is not a cause of anything — only reductions are collected.
#[test]
fn a_buff_that_helped_is_not_blamed() {
    let reg = Registry::new(vec![&BASE5, &PREY]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.next_iid = 100;
    let mut victim = on_field(10, "PRY4");
    victim.buffs.push(Buff::rule(
        BuffKind::Dp(-8000),
        crate::DurationData::ThisTurn,
    ));
    g.players[1].battle.push(victim);
    g.dp_attribution.push(DpAttribution {
        granted: false,
        effect_ref: None,
        iid: 10,
        source: "HELP-01".into(),
        invoked_from: None,
        source_owner: 1,
        delta: 2000,
        expires: crate::DurationData::ThisTurn,
        when: None,
        inherited: false,
        link: false,
        by_effect: None,
    });
    g.dp_attribution.push(DpAttribution {
        granted: false,
        effect_ref: None,
        iid: 10,
        source: "HURT-01".into(),
        invoked_from: None,
        source_owner: 0,
        delta: -8000,
        expires: crate::DurationData::ThisTurn,
        when: None,
        inherited: false,
        link: false,
        by_effect: None,
    });
    let mut e = Engine::new(g, &reg);
    e.act(Action::Pass);

    let deleted = deleted_events(e.events());
    let ClientEvent::Deleted { by_cards, .. } = deleted[0] else {
        panic!("expected the 0-DP deletion")
    };
    assert_eq!(
        by_cards.as_slice(),
        ["HURT-01"],
        "the card that ADDED DP is not among the causes"
    );
}

/// Attribution belongs to the instance it was applied to. An entry left over for an iid that has
/// gone is display data at worst — never someone else's blame, since iids are never reused.
#[test]
fn attribution_for_another_instance_is_not_borrowed() {
    let reg = Registry::new(vec![&BASE5, &PREY]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.next_iid = 100;
    let mut victim = on_field(10, "PRY4");
    victim.buffs.push(Buff::rule(
        BuffKind::Dp(-8000),
        crate::DurationData::ThisTurn,
    ));
    g.players[1].battle.push(victim);
    g.dp_attribution.push(DpAttribution {
        granted: false,
        effect_ref: None,
        iid: 99, // a different (long gone) instance
        source: "ELSE-01".into(),
        invoked_from: None,
        source_owner: 0,
        delta: -9000,
        expires: crate::DurationData::ThisTurn,
        when: None,
        inherited: false,
        link: false,
        by_effect: None,
    });
    let mut e = Engine::new(g, &reg);
    e.act(Action::Pass);

    let deleted = deleted_events(e.events());
    let ClientEvent::Deleted { by_cards, .. } = deleted[0] else {
        panic!("expected the 0-DP deletion")
    };
    assert!(
        by_cards.is_empty(),
        "no entry for this instance means the sentence stays vague, never wrong: {by_cards:?}"
    );
}

/// The reported bug, end to end: an [All Turns] "when your Digimon would leave the battle area"
/// trigger fires from a rule deletion, and the dialog now says WHY it is asking. Before this, the
/// pause carried no cause at all — `apply_sequence` stamps the effect frame a pause unwound through,
/// and §17 rule processing has none.
#[test]
fn a_trigger_raised_by_the_rule_sweep_is_told_what_caused_it() {
    let reg = Registry::new(vec![
        &crate::cards::card_ex12_003::CARD,
        &crate::cards::card_ex12_010::CARD,
        &crate::cards::card_ex12_054::CARD,
        &crate::cards::card_ex12_055::CARD,
    ]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.next_iid = 100;
    // The DNA pair EX12-055 asks for (Black Lv.4 + Red Lv.4), one of them carrying Kapurimon's
    // inherited box, and both about to hit 0 DP from the opponent's reduction.
    let mut a = on_field(10, "EX12-054");
    a.buffs.push(Buff::rule(
        BuffKind::Dp(-9000),
        crate::DurationData::ThisTurn,
    ));
    let mut b = Instance {
        stack: vec!["EX12-003".into(), "EX12-010".into()],
        ..on_field(11, "EX12-010")
    };
    b.buffs.push(Buff::rule(
        BuffKind::Dp(-9000),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(a);
    g.players[0].battle.push(b);
    g.players[0].hand = vec!["EX12-055".into()];
    for iid in [10, 11] {
        g.dp_attribution.push(DpAttribution {
            granted: false,
            effect_ref: None,
            iid,
            source: "EX12-076".into(),
            invoked_from: None,
            source_owner: 1,
            delta: -9000,
            expires: crate::DurationData::ThisTurn,
            when: None,
            inherited: false,
            link: false,
            by_effect: None,
        });
    }
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);

    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the leaving [ME] Digimon offers its DNA"
    );
    let d = e.decision().expect("the DNA offer");
    assert_eq!(
        d.prompt.cause.as_deref(),
        Some("EX12-076"),
        "the dialog names the card that reduced the DP, not just the box that is asking"
    );
    assert_eq!(
        d.prompt.cause_cards.as_slice(),
        ["EX12-076"],
        "and carries the full list for the multi-source case"
    );
    assert_eq!(
        d.prompt.cause_owner,
        Some(1),
        "it was the OPPONENT's card — the note has to be able to say so"
    );
    assert_eq!(
        d.prompt.source.as_deref(),
        Some("EX12-010"),
        "the asking box is still the carrier's, unchanged"
    );
    assert_eq!(d.prompt.inherited_from.as_deref(), Some("EX12-003"));
}

/// The attribution lasts as long as its suppressed reduction.
#[test]
fn suppressing_a_reduction_retains_its_attribution() {
    let reg = Registry::new(vec![&BASE5, &PREY]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.next_iid = 100;
    let mut victim = on_field(10, "PRY4");
    victim.buffs.push(Buff::rule(
        BuffKind::Dp(-5000),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(victim);
    g.dp_attribution.push(DpAttribution {
        granted: false,
        effect_ref: None,
        iid: 10,
        source: "GONE-01".into(),
        invoked_from: None,
        source_owner: 1,
        delta: -5000,
        expires: crate::DurationData::ThisTurn,
        when: None,
        inherited: false,
        link: false,
        by_effect: None,
    });
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::GrantImmunity {
            targets: vec![10],
            immunity: Immunity::DpReduction,
            duration: crate::DurationData::ThisTurn,
        },
        None,
        0,
        0,
    )
    .expect("granting immunity does not pause");

    assert_eq!(g.dp_attribution.len(), 1);
    assert!(
        !crate::collect_modifiers(&g, &reg, 10)
            .iter()
            .any(|m| matches!(m, Modifier::Dp(d) if *d < 0))
    );
}

/// Reductions from BOTH sides leave the side unstated rather than picking one — a note reading
/// "the opponent's" over a list containing your own card would be worse than no note.
#[test]
fn a_mixed_side_blame_list_states_no_side() {
    let reg = Registry::new(vec![&BASE5, &PREY]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.next_iid = 100;
    let mut victim = on_field(10, "PRY4");
    victim.buffs.push(Buff::rule(
        BuffKind::Dp(-8000),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(victim);
    for (source, owner) in [("MINE-01", 0), ("THEIRS-01", 1)] {
        g.dp_attribution.push(DpAttribution {
            granted: false,
            effect_ref: None,
            iid: 10,
            source: source.into(),
            invoked_from: None,
            source_owner: owner,
            delta: -4000,
            expires: crate::DurationData::ThisTurn,
            when: None,
            inherited: false,
            link: false,
            by_effect: None,
        });
    }
    let sim = Sim::new(&mut g, &reg, &[]);
    assert_eq!(
        sim.reader().sole_reducer_owner(10),
        None,
        "no single side is responsible, so none is claimed"
    );
}

/// A save written before this field existed still loads: attribution is display data, and its
/// absence must read as "unknown", not as a broken game.
#[test]
fn a_game_saved_without_attribution_still_loads() {
    let mut g = Game::new();
    g.turn_count = 3;
    let json = serde_json::to_string(&g).expect("serialize");
    let stripped = json.replace(r#""dp_attribution":[],"#, "");
    assert!(
        !stripped.contains("dp_attribution"),
        "the field must be strippable for this test to mean anything"
    );
    let back: Game = serde_json::from_str(&stripped).expect("an older save still loads");
    assert!(back.dp_attribution.is_empty());
    assert_eq!(back.turn_count, 3);
}
