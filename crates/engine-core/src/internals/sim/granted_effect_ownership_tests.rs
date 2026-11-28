//! The cause-SIDE stamp: `prompt.cause_owner` says WHICH player's card the
//! stamped `cause` is. An ordinary foreign frame stamps its controller; a GRANTED box runs
//! with the RECIPIENT as controller, so it must use the granter recorded on the installed
//! record instead — EX12-016's cross-side curse is caused by the CURSING player's card, and
//! stamping the run's controller would attribute it to the cursed side (the exact bug).
//! Also pins the block-window premise: a caused block decision still carries its attack
//! context (who attacks what), so the UI can show BOTH the ⚔ line and the cause note.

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

/// A ready ＜Blocker＞ on the defending side, so the forced attack pauses on the block window.
static BLOCKER: CardDef = CardDef {
    properties: &[Property::Blocker],
    ..dgm("BLK3", 3, 4000)
};
/// ≤6000 DP: the delete pick's single candidate.
static PREY: CardDef = dgm("PRY3", 3, 3000);
/// >6000 DP: never deletable — the curse recipient.
static TOUGH: CardDef = dgm("TGH4", 4, 7000);

// The user scenario: P0's MetalGreymon deletes one P1 Digimon and curses the other with the
// granted "[Start of Your Main Phase] This Digimon attacks." — at P1's Main start the forced
// attack pauses on P0's block window. That decision must (1) still carry the attack context
// (who attacks what — the ⚔ premise), and (2) stamp the cause card EX12-016 as P0's OWN
// ("your MetalGreymon", not "the opponent's"): the granted run's controller is P1, so the
// stamp must come from the recorded granter, not the frame controller.
#[test]
fn cross_side_curse_block_window_names_the_granter_side() {
    let reg = Registry::new(vec![
        &crate::cards::card_ex12_016::CARD,
        &BLOCKER,
        &PREY,
        &TOUGH,
    ]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 0; // cost 7 → -7: the turn passes, reaching P1's Main start within this act
    g.next_iid = 100;
    g.players[0].hand = vec!["EX12-016".into()];
    g.players[0].battle.push(on_field(1, "BLK3"));
    g.players[0].security = vec![SecCard::down("PRY3".into())];
    g.players[1].battle.push(on_field(10, "PRY3")); // the delete pick's target
    g.players[1].battle.push(on_field(11, "TGH4")); // the curse recipient
    g.players[1].deck = vec!["PRY3".into(); 4]; // their turn-start draw
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "the delete pick pauses");
    r = e.answer_choice(Answer::Iids(vec![10]));
    assert_eq!(r, StepResult::AwaitDecision, "the curse pick pauses");
    r = e.answer_choice(Answer::Iids(vec![11]));
    // Turn passes (memory -7) → P1's Main start → the granted box forces TGH4's attack →
    // P0 has a ready ＜Blocker＞, so the attack pauses on P0's block window.
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "the forced attack must pause on P0's block window"
    );
    let d = e.decision().expect("block window");
    assert_eq!(d.prompt.intent, PickIntent::Block, "got {:?}", d.kind);
    assert_eq!(d.chooser, 0, "the defender (P0) chooses");
    assert!(
        d.prompt.attack.is_some(),
        "a caused block decision still carries its attack context (the ⚔ line premise)"
    );
    assert_eq!(
        d.prompt.cause.as_deref(),
        Some("EX12-016"),
        "the curse donor is the cause"
    );
    assert!(d.prompt.cause_granted);
    assert_eq!(
        d.prompt.cause_owner,
        Some(0),
        "the cause card is the GRANTER's (P0's own MetalGreymon) — stamping the granted \
         run's controller would misattribute it to the cursed side (P1)"
    );
}

// The granter side must survive being read on the RECIPIENT's own pick too: the cursed
// player's forced-attack target offer names the donor as cause with the donor's side —
// from P1's seat that reads "the opponent's 〈MetalGreymon〉" (cause_owner = 0 ≠ chooser).
#[test]
fn cursed_players_own_pick_reads_the_donor_side() {
    let reg = Registry::new(vec![
        &crate::cards::card_ex12_016::CARD,
        &BLOCKER,
        &PREY,
        &TOUGH,
    ]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 0;
    g.next_iid = 100;
    g.players[0].hand = vec!["EX12-016".into()];
    // A SUSPENDED P0 Digimon: the forced attack has TWO legal targets (player + Digimon),
    // so the target offer pauses on P1's side (the recipient's own pick).
    let mut mine = on_field(1, "BLK3");
    mine.suspended = true;
    g.players[0].battle.push(mine);
    g.players[0].security = vec![SecCard::down("PRY3".into())];
    g.players[1].battle.push(on_field(11, "TGH4")); // cursed (no delete candidate at all)
    g.players[1].deck = vec!["PRY3".into(); 4];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(r, StepResult::AwaitDecision, "the curse pick pauses");
    r = e.answer_choice(Answer::Iids(vec![11]));
    assert_eq!(r, StepResult::AwaitDecision, "the target offer pauses");
    let d = e.decision().expect("forced-attack target offer");
    assert_eq!(d.chooser, 1, "the cursed player picks the attack target");
    assert_eq!(d.prompt.cause.as_deref(), Some("EX12-016"));
    assert_eq!(
        d.prompt.cause_owner,
        Some(0),
        "from the cursed seat the donor card is the OPPONENT's (owner 0 ≠ chooser 1)"
    );
}

// Identical granted programs retain the side of the selected installation.
#[test]
fn identical_granted_boxes_keep_their_selected_granter() {
    let reg = Registry::new(vec![&crate::cards::card_ex12_016::CARD, &BLOCKER, &TOUGH]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 0;
    g.next_iid = 100;
    g.players[0].battle.push(on_field(1, "BLK3"));
    g.players[0].security = vec![SecCard::down("BLK3".into())];
    // The cursed carrier holds TWO records of the SAME granted box — one from each side.
    let mut cursed = on_field(11, "TGH4");
    for granter in [Some(0), Some(1)] {
        cursed.installed.push(Installed {
            display_origin: None,
            id: 0,
            source: "EX12-016".into(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
            granter,
            granted_source: None,
        });
    }
    g.players[1].battle.push(cursed);
    g.players[1].deck = vec!["TGH4".into(); 4];
    for chosen in 0..2 {
        let mut e = Engine::new(g.clone(), &reg);
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } = &e.decision().unwrap().kind else {
            panic!("choose between the independent grants");
        };
        assert_eq!(
            options.iter().map(|p| p.granter).collect::<Vec<_>>(),
            vec![Some(0), Some(1)]
        );
        assert_eq!(
            e.answer_choice(Answer::Number(chosen)),
            StepResult::AwaitDecision
        );
        let d = e.decision().unwrap();
        assert_eq!(d.prompt.intent, PickIntent::Block, "got {:?}", d.kind);
        assert_eq!(d.prompt.cause.as_deref(), Some("EX12-016"));
        assert_eq!(d.prompt.cause_owner, Some(chosen as usize));
    }
}

// An ordinary (non-granted) foreign frame: the frame controller IS the causing effect's
// controller, so the stamp uses it directly. Digivolve-cost shape (controller == chooser):
// the enabling card must come out as the chooser's OWN side.
static DV_ENABLER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::EffectDigivolveFromHand {
                        controller: 0,
                        target: ctx.game.test_reference(1),
                        hand_index: 0,
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::StandardActionRoutes,
                        line_cost_cap: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("DVE4", 4, 5000)
};
static BASE: CardDef = CardDef {
    traits: &[crate::TypeTrait::TEST_XX],
    ..dgm("XXB3", 3, 3000)
};
// TWO applicable cost lines, so the digivolve-cost pick actually pauses.
static INTO: CardDef = CardDef {
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 1,
            traits: &["XX"],
            ..DigivolveReq::EMPTY
        },
    ],
    ..dgm("TLI4", 4, 5000)
};

#[test]
fn ordinary_frame_stamps_its_controller_as_the_side() {
    let reg = Registry::new(vec![&INTO, &BASE, &DV_ENABLER]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 3;
    g.players[0].battle.push(on_field(1, "XXB3"));
    g.players[0].battle.push(on_field(2, "DVE4"));
    g.players[0].hand = vec!["TLI4".into()];
    g.players[0].deck = vec!["XXB3".into(); 3];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 2 });
    assert_eq!(r, StepResult::AwaitDecision, "the cost pick pauses");
    let d = e.decision().expect("cost pick");
    assert_eq!(d.prompt.intent, PickIntent::DigivolveCost);
    assert_eq!(d.prompt.cause.as_deref(), Some("DVE4"));
    assert_eq!(
        d.prompt.cause_owner,
        Some(0),
        "a non-granted frame's side is its controller (here the chooser's own card)"
    );
}
