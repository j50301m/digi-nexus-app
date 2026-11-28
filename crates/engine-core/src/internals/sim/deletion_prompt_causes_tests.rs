//! A paid prevent gate says what it is preventing.
//!
//! ＜Evade＞/＜Barrier＞/＜Armor Purge＞/＜Scapegoat＞/＜Fragment＞ have no printed text, so the
//! window asking a player to spend a real resource used to carry no statement of what was
//! about to happen. The deletion's cause is authoritative inside `delete()`, so it is stamped
//! onto the prompt as the pause unwinds — the rules channel (`by_player` / `source`, which
//! drive ＜Decoy＞ and §15-1-3) is deliberately NOT reused to carry it.

use crate::*;

const fn dgm(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

/// Deletes the opponent's first Digimon on play — the "what is killing me" the gate must name.
fn delete_first_opposing(ctx: &Ctx) -> RunResult {
    let foe = 1 - ctx.controller;
    match ctx.game.battle(foe).next() {
        Some(inst) => Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: inst.iid(),
        }])),
        None => Ok(crate::OutcomeData::Nothing),
    }
}

static KILLER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_first_opposing(ctx),
        },
    )],
    ..dgm("KILL", 4, 5000)
};

/// The victim: ＜Evade＞ (§16-22) — "by suspending this Digimon, prevent the deletion".
static EVADER: CardDef = CardDef {
    properties: &[Property::Evade],
    ..dgm("EVDR", 4, 3000)
};

/// Deletes the controller's OWN ＜Evade＞ Digimon — the case `apply_sequence` deliberately stays quiet
/// about, because its stamp only speaks when the causing effect belongs to someone else.
fn delete_own_evader(ctx: &Ctx) -> RunResult {
    match ctx.game.battle(ctx.controller).find(|i| {
        ctx.game
            .live_top(ctx.registry.raw(), &i.iid())
            .is_some_and(|d| crate::test_printed_number_is_any(&d, &["EVDR"]))
    }) {
        Some(inst) => Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: inst.iid(),
        }])),
        None => Ok(crate::OutcomeData::Nothing),
    }
}

static SELF_KILLER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_own_evader(ctx),
        },
    )],
    ..dgm("SLFK", 4, 5000)
};

/// The attacker. ＜Barrier＞ (§16-25), not ＜Evade＞: declaring an attack suspends the attacker,
/// and ＜Evade＞'s cost IS suspending — so an attacker can never pay it. ＜Barrier＞ is the
/// battle-loss gate that a checker can actually be asked.
static ATTACKER: CardDef = CardDef {
    properties: &[Property::Barrier],
    ..dgm("ATKR", 4, 3000)
};

/// The Security Digimon that out-DPs the attacker, so the checker loses the §13-1-8-3 battle.
static GUARD: CardDef = dgm("GRD6", 6, 12000);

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

/// The reported case: an opponent's effect is about to delete me and the ＜Evade＞ window
/// must say so — both that it is an EFFECT deletion and which card's.
#[test]
fn an_effect_deletion_gate_names_the_effect_that_is_deleting_you() {
    let reg = Registry::new(vec![&KILLER, &EVADER]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].hand = vec!["KILL".into()];
    g.players[1].battle.push(on_field(10, "EVDR"));
    let mut e = Engine::new(g, &reg);

    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "the ＜Evade＞ gate pauses");
    let d = e.decision().expect("a decision is open");
    assert_eq!(d.chooser, 1, "the victim's controller answers");
    assert_eq!(
        d.prompt.cause_deletion,
        Some(Cause::Effect),
        "the window says an EFFECT is deleting, not a battle"
    );
    assert_eq!(
        d.prompt.cause.as_deref(),
        Some("KILL"),
        "and names the card whose effect it is"
    );
    assert_eq!(
        d.prompt.cause_owner,
        Some(0),
        "attributed to the opponent, so the UI can say whose card it is"
    );
}

/// Regression (caught by `keyword_activation_logging_tests` when this stamp first landed): naming the cause here
/// makes the richer `apply_sequence` stamp skip itself, because it only fills an EMPTY `cause`. So
/// this site must carry the whole `cause_*` payload — a card name with no box is a downgrade,
/// not an improvement: the UI quotes the causing effect by its timing.
#[test]
fn naming_the_cause_here_does_not_cost_the_ui_the_causing_box() {
    let reg = Registry::new(vec![&KILLER, &EVADER]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].hand = vec!["KILL".into()];
    g.players[1].battle.push(on_field(10, "EVDR"));
    let mut e = Engine::new(g, &reg);

    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let d = e.decision().expect("the ＜Evade＞ gate is open");
    assert_eq!(
        d.prompt.cause_timing,
        Some(EffectTiming::OnPlay),
        "the window can still quote WHICH box of the causing card is acting"
    );
    assert!(!d.prompt.cause_granted);
    assert!(!d.prompt.cause_inherited);
}

/// §13-1-8-3: losing to a revealed Security Digimon. The gate must carry BOTH DP values —
/// the comparison IS the decision, and the security side folds in `security_buffs` that no
/// frontend can see.
#[test]
fn a_security_battle_gate_carries_both_dp_numbers() {
    let reg = Registry::new(vec![&ATTACKER, &GUARD]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].battle.push(on_field(1, "ATKR"));
    g.players[0].security = vec!["GRD6".into()]; // ＜Barrier＞'s cost
    g.players[1].security = vec!["GRD6".into()];
    let mut e = Engine::new(g, &reg);

    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the checker loses the security battle and ＜Evade＞ asks"
    );
    let d = e.decision().expect("a decision is open");
    assert_eq!(d.prompt.cause_deletion, Some(Cause::Battle));
    let atk = d.prompt.attack.as_ref().expect("an attack is in flight");
    assert_eq!(
        atk.security_battle.as_deref(),
        Some("GRD6"),
        "the revealed Security Digimon is named"
    );
    let dp = atk
        .security_battle_dp
        .expect("the DP comparison rides with it");
    assert_eq!(dp.attacker, 3000, "the checker's battle DP");
    assert_eq!(dp.security, 12000, "the Security Digimon's DP");
    assert!(
        dp.attacker < dp.security,
        "and the numbers show why the checker is about to die"
    );
}

/// The DP pair describes ONE battle. When that battle is over the pair must be gone, or a
/// later pause would show a stale comparison as if it were current.
#[test]
fn the_dp_pair_does_not_outlive_its_battle() {
    let reg = Registry::new(vec![&ATTACKER, &GUARD]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].battle.push(on_field(1, "ATKR"));
    g.players[0].security = vec!["GRD6".into()]; // ＜Barrier＞'s cost
    g.players[1].security = vec!["GRD6".into()];
    let mut e = Engine::new(g, &reg);
    e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    e.answer_choice(Answer::Bool(false)); // decline ＜Evade＞ — the checker is deleted, battle over

    assert!(
        e.decision().is_none(),
        "the attack resolves once the gate is declined"
    );
    assert!(
        e.committed().current_security_battle_dp.is_none(),
        "the comparison is cleared with the battle it described"
    );
    assert!(e.committed().current_security_battle.is_none());
}

/// A §17-1-3-1 rule deletion has no effect source by design (that channel drives ＜Decoy＞ and
/// §15-1-3). The gate still says WHY — `DpZero` — and the naming stays with side
/// table, which is the only thing that knows who applied the reductions.
#[test]
fn a_dp_zero_gate_says_dp_zero_and_leaves_the_rules_channel_empty() {
    let reg = Registry::new(vec![
        &crate::cards::card_bt1_062::CARD,
        &BASE5_FOR_DPZERO,
        &EVADER_8000,
    ]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].hand = vec!["BT1-062".into()];
    g.players[0].battle.push(on_field(1, "BSE5"));
    g.players[1].battle.push(on_field(10, "EVD8"));
    let mut e = Engine::new(g, &reg);

    e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    e.answer_choice(Answer::Iids(vec![10])); // aim the -8000 at the ＜Evade＞ Digimon

    let d = e
        .decision()
        .expect("＜Evade＞ asks before the rule deletion");
    assert_eq!(d.chooser, 1);
    assert_eq!(
        d.prompt.cause_deletion,
        Some(Cause::DpZero),
        "not an effect deletion — the rule check is deleting it"
    );
    assert_eq!(
        d.prompt.cause.as_deref(),
        Some("BT1-062"),
        "named from the deletion attribution, not from `source`"
    );
}

/// The Lv.5 Red base BT1-062 digivolves from.
static BASE5_FOR_DPZERO: CardDef = CardDef {
    colors: &[Color::Yellow],
    ..dgm("BSE5", 5, 6000)
};
/// 8000 DP exactly, with ＜Evade＞ — BT1-062's -8000 lands it on 0 and the gate fires.
static EVADER_8000: CardDef = CardDef {
    colors: &[Color::Yellow],
    properties: &[Property::Evade],
    ..dgm("EVD8", 4, 8000)
};

/// Display metadata is additive: saved decisions without it still
/// loads, and the prompt simply says less rather than failing.
#[test]
fn a_prompt_without_the_new_fields_still_loads() {
    let json = r#"{"source":null,"timing":null,"intent":"MayActivate"}"#;
    let p: DecisionPrompt = serde_json::from_str(json).expect("old prompt data still loads");
    assert_eq!(p.cause_deletion, None);
    assert!(p.attack.is_none());

    let old_attack = r#"{"attacker":1,"target":"Player"}"#;
    let a: AttackContext = serde_json::from_str(old_attack).expect("old attack data still loads");
    assert_eq!(a.security_battle_dp, None);
}

/// The reported case: Dokugumon reveals 3 and asks for a level 5, but the pick used to carry only
/// the cards that qualified — so a player looking at one option could not tell whether the effect
/// had revealed one card or three, nor what they were passing over.
#[test]
fn a_reveal_pick_carries_every_card_it_turned_up() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].hand = vec!["BT3-051".into()];
    // Deck tail = top: the reveal turns up ST1-07 (Lv.4), ST1-11, ST1-06 — one Lv.5 among them.
    g.players[0].deck = vec!["ST1-07".into(), "ST1-06".into(), "ST1-11".into()];
    let mut e = Engine::new(g, &reg);

    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "the level-5 pick pauses");
    let d = e.decision().expect("a decision is open");
    assert_eq!(
        d.prompt
            .revealed
            .iter()
            .map(|r| r.card.clone())
            .collect::<Vec<_>>(),
        vec![
            "ST1-11".to_string(),
            "ST1-06".to_string(),
            "ST1-07".to_string()
        ],
        "all three revealed cards ride the prompt, deck-top first"
    );
    // Merged BT3-051's two adds into one roles window: every revealed card is a tile,
    // and the qualification split lives in the roles' eligible lists — fewer cards qualify than
    // were revealed, so the rest are context, not choices.
    let DecisionKind::ChooseRevealedRoles { options, roles, .. } = &d.kind else {
        panic!("the merged roles window, got {:?}", d.kind);
    };
    assert_eq!(
        options.len(),
        d.prompt.revealed.len(),
        "every revealed card is a tile of the merged window"
    );
    let qualifying: std::collections::BTreeSet<usize> = roles
        .iter()
        .flat_map(|role| role.groups.iter())
        .flat_map(|g| g.eligible.iter().copied())
        .collect();
    assert!(
        qualifying.len() < d.prompt.revealed.len(),
        "and the roles' eligible lists still mark only the ones that qualify — the rest are \
         context, not choices"
    );
}

/// Revealed cards are public (§3-1-2), so carrying them is not a leak — but the list must be the
/// reveal, not the deck. A shorter deck reveals fewer cards, and the prompt must say so rather
/// than padding from cards the player never turned up.
#[test]
fn the_revealed_list_never_exceeds_what_was_turned_up() {
    let reg = Registry::new(crate::cards::all_cards());
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].hand = vec!["BT3-051".into()];
    g.players[0].deck = vec!["ST1-07".into(), "ST1-11".into()]; // only 2 left, "reveal 3"
    let mut e = Engine::new(g, &reg);

    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let d = e.decision().expect("a decision is open");
    assert_eq!(d.prompt.revealed.len(), 2, "two cards left, two revealed");
}

/// YOUR OWN effect is about to delete your Digimon — a cost, a downside, a mistake. `apply_sequence`
/// says nothing here on purpose (its stamp requires the causing effect to be someone ELSE's), so
/// this is the one case the older mechanism cannot cover: the ＜Evade＞ window used to ask you to
/// suspend without naming what it would be stopping. It is also what makes the sibling tests
/// meaningful — those pass either way, because the old mechanism produces the same values there.
#[test]
fn your_own_effect_deleting_your_digimon_is_still_named() {
    let reg = Registry::new(vec![&SELF_KILLER, &EVADER]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].hand = vec!["SLFK".into()];
    g.players[0].battle.push(on_field(10, "EVDR"));
    let mut e = Engine::new(g, &reg);

    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "the ＜Evade＞ gate pauses");
    let d = e.decision().expect("a decision is open");
    assert_eq!(d.chooser, 0, "you own the Digimon, so you answer");
    assert_eq!(d.prompt.cause_deletion, Some(Cause::Effect));
    assert_eq!(
        d.prompt.cause.as_deref(),
        Some("SLFK"),
        "your own card is named — you still need to know what is killing it"
    );
    assert_eq!(d.prompt.cause_owner, Some(0), "and named as YOURS");
}
