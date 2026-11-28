//! Integration tests for the A1–A7 / B1–B7 mechanism & economy completion.
//! Each builds throwaway `CardDef` statics and drives them through the public [`Engine`].

use crate::*;

/// A red vanilla Digimon static (a const fn so each fixture is a distinct `static`).
const fn red_dgm(number: &'static str, level: u8, dp: i32, cost: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(cost),
        ..CardDef::EMPTY
    }
}

// Reusable red-Digimon fixtures (statics so `Registry` can borrow `&'static`).
static L3: CardDef = red_dgm("S-L3", 3, 3000, 3);
static L4: CardDef = red_dgm("S-L4", 4, 4000, 4);
static CHEAP: CardDef = red_dgm("S-CH", 3, 3000, 3);
static PRICEY: CardDef = red_dgm("S-PR", 6, 9000, 9);
static PLAIN: CardDef = red_dgm("S-PL", 4, 4000, 4);
static SM: CardDef = red_dgm("S-SM", 3, 3000, 3);
static FOUR: CardDef = red_dgm("S-FR", 4, 4000, 4);
static RDG: CardDef = red_dgm("S-RDG", 3, 3000, 3);

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

// ───────────────────────── A1: mass / all-matching ─────────────────────────

// [On Play] Delete ALL of your opponent's Lv.3 Digimon. (no player choice)
static MASS_DELETE: CardDef = CardDef {
    number: "S-MASS",
    name: "Massmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let all = ctx.all_digimons(crate::FilterData::opponent_digimon().max_level(3));
                Ok(crate::OutcomeData::Sequence(
                    all.into_iter()
                        .map(|iid| crate::OpData::Delete { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn a1_mass_delete_hits_every_matching_no_choice() {
    let reg = Registry::new(vec![&MASS_DELETE, &L3, &L4]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-MASS".into()];
    g.players[1].battle.push(on_field(10, "S-L3"));
    g.players[1].battle.push(on_field(11, "S-L3"));
    g.players[1].battle.push(on_field(12, "S-L4")); // not Lv.3 → spared
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::Idle // no decision — mass applies to all matching
    );
    assert_eq!(e.committed().players[1].battle.len(), 1); // only the Lv.4 survived
    assert_eq!(e.committed().players[1].battle[0].iid, 12);
}

// ───────────────────── A2: play-cost / keyword / effective-DP filters ─────────────────────

// [On Play] Delete 1 opponent Digimon with a play cost of 4 or less.
static DELETE_CHEAP: CardDef = CardDef {
    number: "S-CHP",
    name: "Cheapdelmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon_prompt(
                    crate::FilterData::opponent_digimon().max_play_cost(4),
                    false,
                    &PromptRef::position(0),
                )?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::Delete { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn a2_play_cost_filter_only_targets_cheap() {
    let reg = Registry::new(vec![&DELETE_CHEAP, &CHEAP, &PRICEY]); // cost 3 vs 9
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-CHP".into()];
    g.players[1].battle.push(on_field(10, "S-CH"));
    g.players[1].battle.push(on_field(11, "S-PR"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Only the cheap one (iid 10) is a legal target → forced delete.
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 1);
    assert_eq!(e.committed().players[1].battle[0].iid, 11); // pricey survives
}

// [On Play] Delete 1 opponent Digimon with <Blocker>.
static DELETE_BLOCKER: CardDef = CardDef {
    number: "S-DBLK",
    name: "Blkdelmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon_prompt(
                    crate::FilterData::opponent_digimon().has_keyword(Property::Blocker),
                    false,
                    &PromptRef::position(0),
                )?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::Delete { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

static BLOCKER: CardDef = CardDef {
    number: "S-BLK",
    name: "Blockmon",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[test]
fn a2_keyword_filter_only_targets_blockers() {
    let reg = Registry::new(vec![&DELETE_BLOCKER, &BLOCKER, &PLAIN]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-DBLK".into()];
    g.players[1].battle.push(on_field(10, "S-PL")); // no <Blocker>
    g.players[1].battle.push(on_field(11, "S-BLK")); // <Blocker> → only legal target
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Only the <Blocker> (iid 11) is a legal target → forced delete.
    assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 1);
    assert_eq!(e.committed().players[1].battle[0].iid, 10); // plain one survives
}

// [On Play] Delete 1 opponent Digimon with 4000 DP or less (EFFECTIVE dp).
static DELETE_WEAK_EFF: CardDef = CardDef {
    number: "S-WKE",
    name: "Weakeffmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon_prompt(
                    crate::FilterData::opponent_digimon().max_dp(4000),
                    false,
                    &PromptRef::position(0),
                )?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::Delete { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn a2_max_dp_uses_effective_dp() {
    // A printed-3000 Digimon with a +2000 buff reads 5000 (effective) → it is NOT a
    // target of "≤4000 DP", while a printed-4000 one IS. (Printed-DP filtering would
    // wrongly include the buffed 3000.)
    let reg = Registry::new(vec![&DELETE_WEAK_EFF, &SM, &FOUR]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-WKE".into()];
    let mut buffed = on_field(10, "S-SM"); // 3000 + 2000 buff = 5000 effective
    buffed.buffs_mut().push(Buff::rule(
        BuffKind::Dp(2000),
        crate::DurationData::ThisTurn,
    ));
    g.players[1].battle.push(buffed);
    g.players[1].battle.push(on_field(11, "S-FR")); // 4000 → the only ≤4000 target
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Only the printed-4000 one (iid 11) qualifies (the 5000 buffed is excluded) → forced.
    assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
    assert_eq!(e.committed().players[1].battle.len(), 1);
    assert_eq!(e.committed().players[1].battle[0].iid, 10); // buffed 5000 survives
}

// ───────────────────── A3: until end of (your/opponent's) NEXT turn ─────────────────────

// [On Play] This Digimon gains +5000 DP until end of your NEXT turn.
static NEXT_TURN_BUFF: CardDef = CardDef {
    number: "S-NXT",
    name: "Nextmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(0),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ModifyDp {
                        iid: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                        delta: 5000,
                        duration: crate::DurationData::UntilEndOfYourNextTurn,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn a3_until_your_next_turn_survives_one_transition() {
    // The buff is applied on p0's turn; it must survive p0's own end-of-turn (the
    // opponent's turn intervenes) and only expire at the end of p0's NEXT turn.
    let reg = Registry::new(vec![&NEXT_TURN_BUFF]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[0].hand = vec!["S-NXT".into()];
    g.players[0].deck = vec!["S-NXT".into()]; // for opponent draws etc.
    g.players[1].deck = vec!["S-NXT".into()];
    g.memory = 0; // playing the free card keeps memory on p0's side
    let mut e = Engine::new(g, &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let iid = e.committed().players[0].battle[0].iid;
    assert_eq!(e.committed().players[0].battle[0].buffs().len(), 1);
    // p0 ends their turn (pass moves memory to p1's side).
    e.act(Action::Pass); // → p1's turn opens at Main
    // After p0's turn ended, the buff survived (downgraded), still present on p1's turn.
    let still = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.iid == iid)
        .map(|i| i.buffs().len())
        .unwrap_or(0);
    assert_eq!(still, 1, "buff should survive p0's own end-of-turn");
    // p1 passes back → p0's next turn opens.
    e.act(Action::Pass);
    // We are now in p0's NEXT turn; advancing past its Main expires the buff.
    // (Drive p0's turn to its end via Pass → memory to p1, ending p0's NEXT turn.)
    e.act(Action::Pass);
    let after = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.iid == iid)
        .map(|i| i.buffs().len());
    // The instance may have been §17-deleted (3000, buff gone → still 3000 > 0, survives);
    // so it stays, but with the buff expired.
    assert_eq!(after, Some(0), "buff expires at the end of p0's NEXT turn");
}

// ───────────────────── B1: digivolve player chooses requirement line ─────────────────────

static BASE_RED3: CardDef = CardDef {
    number: "S-BR3",
    name: "Base3",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::DRAGON],
    ..CardDef::EMPTY
};

// Two satisfied digivolve lines from a red Lv.3 [Dragon]: cost 4 (plain) or cost 2 ([Dragon]).
static EVO_TWO_LINES: CardDef = CardDef {
    number: "S-EVO2",
    name: "Evo2",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            traits: &["竜型"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    ..CardDef::EMPTY
};

#[test]
fn b1_player_chooses_digivolve_line() {
    let reg = Registry::new(vec![&BASE_RED3, &EVO_TWO_LINES]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].battle.push(on_field(1, "S-BR3")); // red Lv.3 [Dragon]
    g.players[0].hand = vec!["S-EVO2".into()];
    g.players[0].deck = vec!["S-BR3".into()];
    let mut e = Engine::new(g, &reg);
    // Two satisfied lines → a mode decision (which line / cost).
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1
        }),
        StepResult::AwaitDecision
    );
    match e.decision().unwrap().kind.selection_kind() {
        DecisionKind::ChooseMode { labels, .. } => assert_eq!(labels.len(), 2),
        other => panic!("expected a 2-mode cost choice, got {other:?}"),
    }
    let before = e.committed().memory;
    // M1: the mode labels are the DISTINCT line costs, sorted ascending —
    // index 0 is the cheap [Dragon] cost-2 line.
    assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
    assert_eq!(before - e.committed().memory, 2); // paid 2, not 4 — player chose
    assert_eq!(
        e.committed().players[0].battle[0].stack(),
        vec!["S-BR3".to_string(), "S-EVO2".to_string()]
    );
}

// ───────────────────── B2: color requirement blocks an unmatched Option ─────────────────────

static OPT_RED: CardDef = CardDef {
    number: "S-OPTR",
    name: "RedOpt",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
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
    })],
    ..CardDef::EMPTY
};

#[test]
fn b2_color_requirement_blocks_without_matching_field_card() {
    let reg = Registry::new(vec![&OPT_RED]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[0].hand = vec!["S-OPTR".into()];
    let mut e = Engine::new(g, &reg);
    // No Red field card → §4-22 unmet → the use is a no-op (memory unchanged, card stays).
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 0); // [Main] did NOT run
    assert_eq!(e.committed().players[0].hand.len(), 1); // returned to origin
}

#[test]
fn b2_color_requirement_met_with_matching_field_card() {
    let reg = Registry::new(vec![&OPT_RED, &RDG]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[0].hand = vec!["S-OPTR".into()];
    g.players[0].battle.push(on_field(1, "S-RDG")); // Red field card → §4-22 met
    g.memory = 1; // pre-fund the use cost (1) so the gain assertion is clean
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 1); // 1 paid, 1 gained → net 1
    assert!(e.committed().players[0].hand.is_empty());
}

#[test]
fn b2_color_requirement_met_by_breeding_area_digimon() {
    // §4-22 + §3-4-6: "on your field" includes the BREEDING area. A red Digimon sitting
    // only in the breeding area satisfies the Option's color requirement (the color check
    // is a use-cost gate, not an effect that references/chooses the breeding card).
    let reg = Registry::new(vec![&OPT_RED, &RDG]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[0].hand = vec!["S-OPTR".into()];
    g.players[0].breeding.push(on_field(1, "S-RDG")); // ONLY a breeding-area red Digimon
    g.memory = 1; // pre-fund the use cost
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 1); // [Main] ran: 1 paid + 1 gained → net 1
    assert!(e.committed().players[0].hand.is_empty()); // option used + trashed
}

// ───────────────────── B3: DigiXros / DNA / Burst / App Fusion / Link ─────────────────────

static SHOUTMON: CardDef = CardDef {
    number: "S-SHO",
    name: "シャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static BALLISTA: CardDef = CardDef {
    number: "S-BAL",
    name: "バリスタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
// [DigiXros -2: Shoutmon × Ballistamon], base cost 6 → 6 - 2*2 = 2 with both placed.
static OMNIMON_X: CardDef = CardDef {
    number: "S-XROS",
    name: "オメガモンX",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(6),
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バリスタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    ..CardDef::EMPTY
};

#[test]
fn b3_digixros_places_materials_and_reduces_cost() {
    let reg = Registry::new(vec![&SHOUTMON, &BALLISTA, &OMNIMON_X]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    // OmnimonX in hand idx 0, Shoutmon in hand idx 1, Ballistamon on the field.
    g.players[0].hand = vec!["S-XROS".into(), "S-SHO".into()];
    g.players[0].battle.push(on_field(1, "S-BAL")); // a battle-area material
    let before = g.memory;
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Battle(1)
            ],
        }),
        StepResult::Idle
    );
    // OmnimonX is on the field with Shoutmon + Ballistamon underneath it.
    assert_eq!(e.committed().players[0].battle.len(), 1);
    let inst = &e.committed().players[0].battle[0];
    assert_eq!(inst.stack_top().map(|s| s.as_str()), Some("S-XROS"));
    assert_eq!(inst.stack().len(), 3); // 2 materials + the Xros card
    assert!(e.committed().players[0].hand.is_empty()); // both hand cards consumed
    // cost = 6 - 2*2 = 2 paid (memory toward p1 = -2 from p0's view).
    assert_eq!(before - e.committed().memory, 2);
}

static DNA_BLUE4: CardDef = CardDef {
    number: "S-DB4",
    name: "DnaBlue",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};
static DNA_GREEN4: CardDef = CardDef {
    number: "S-DG4",
    name: "DnaGreen",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};
// [DNA Digivolution] Blue Lv.4 + green Lv.4: Cost 0.
static DNA_RESULT: CardDef = CardDef {
    number: "S-DNAR",
    name: "DnaResult",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        cost: 0,
    }],
    ..CardDef::EMPTY
};

#[test]
fn b3_dna_digivolve_merges_sources_and_clears_sickness() {
    let reg = Registry::new(vec![&DNA_BLUE4, &DNA_GREEN4, &DNA_RESULT]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-DNAR".into()];
    g.players[0].deck = vec!["S-DNAR".into()]; // for the §8-2-3 draw
    // both sources played THIS turn (summoning sick) — DNA clears that (§8-2-2-1-7).
    let mut b = on_field(1, "S-DB4");
    b.played_this_turn = true;
    let mut gr = on_field(2, "S-DG4");
    gr.played_this_turn = true;
    g.players[0].battle.push(b);
    g.players[0].battle.push(gr);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[0].battle.len(), 1); // merged into one
    let inst = &e.committed().players[0].battle[0];
    assert_eq!(inst.stack_top().map(|s| s.as_str()), Some("S-DNAR"));
    assert_eq!(inst.stack().len(), 3); // green (bottom) + blue + DNA card
    assert!(!inst.played_this_turn); // §8-2-2-1-7: may attack this turn
    // §8-2-3 draw-1 bonus drew the deck card into hand; the DNA card left the hand.
    assert_eq!(e.committed().players[0].hand, vec!["S-DNAR".to_string()]);
}

static MARCUS: CardDef = CardDef {
    number: "S-MAR",
    name: "Marcus",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static SHINE_BASE: CardDef = CardDef {
    number: "S-SHB",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    ..CardDef::EMPTY
};
// Burst Digivolve: return 1 [Marcus] from the battle area, cost 0 from [ShineGreymon].
static BURST_RESULT: CardDef = CardDef {
    number: "S-BST",
    name: "ShineBurst",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    burst: Some(BurstReq {
        return_tamer: "Marcus",
        from_name: "シャイングレイモン",
        cost: 0,
    }),
    ..CardDef::EMPTY
};

#[test]
fn b3_burst_digivolve_returns_tamer_and_stacks() {
    let reg = Registry::new(vec![&MARCUS, &SHINE_BASE, &BURST_RESULT]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-BST".into()];
    g.players[0].deck = vec!["S-SHB".into()];
    g.players[0].battle.push(on_field(1, "S-SHB")); // the ShineGreymon target
    g.players[0].battle.push(on_field(2, "S-MAR")); // the Marcus Tamer (cost)
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        }),
        StepResult::Idle
    );
    // Marcus returned to hand; ShineBurst stacked on the ShineGreymon.
    assert!(
        e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"S-MAR".to_string())
    );
    let shine = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.stack_top().map(|s| s.as_str()) == Some("S-BST"))
        .expect("burst result present");
    assert_eq!(
        shine.stack(),
        vec!["S-SHB".to_string(), "S-BST".to_string()]
    );
    // the Marcus instance is gone from the field.
    assert_eq!(e.committed().players[0].battle.len(), 1);
}

static GATCHMON: CardDef = CardDef {
    number: "S-GAT",
    name: "ガッチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};
static NAVIMON: CardDef = CardDef {
    number: "S-NAV",
    name: "ナビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
// App Fusion: place [Navimon] link card on top of [Gatchmon], cost 0.
static APP_RESULT: CardDef = CardDef {
    number: "S-APP",
    name: "AppResult",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    app_fusion: &[AppFusionReq {
        link_card: "ナビモン",
        from_name: "ガッチモン",
        cost: 0,
    }],
    ..CardDef::EMPTY
};

#[test]
fn b3_app_fusion_consumes_link_and_stacks() {
    let reg = Registry::new(vec![&GATCHMON, &NAVIMON, &APP_RESULT]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-APP".into()];
    g.players[0].deck = vec!["S-GAT".into()];
    let mut gat = on_field(1, "S-GAT");
    gat.links_mut().push("S-NAV".into()); // Gatchmon has a Navimon link card
    g.players[0].battle.push(gat);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::AppFusion {
            player: 0,
            hand_idx: 0,
            target: 1,
            link_from: 1,
        }),
        StepResult::Idle
    );
    let inst = &e.committed().players[0].battle[0];
    // Navimon (link) placed on top, then the app-fusion card above it.
    assert_eq!(
        inst.stack(),
        vec![
            "S-GAT".to_string(),
            "S-NAV".to_string(),
            "S-APP".to_string()
        ]
    );
    assert!(inst.links().is_empty()); // the link card was consumed
}

// [Link] onto your [Gatchmon], cost 1, limit 1. (L1 mechanical migration: the old
// `source_name` exact match is the `name` contains condition now — same target here.)
static LINK_CARD: CardDef = CardDef {
    number: "S-LNK",
    name: "Linkmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    link: Some(LinkReq {
        min_level: None,
        traits: &[],
        name: Some("ガッチモン"),
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    ..CardDef::EMPTY
};

#[test]
fn b3_link_pays_cost_and_plugs_in() {
    let reg = Registry::new(vec![&GATCHMON, &LINK_CARD]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-LNK".into()];
    g.players[0].battle.push(on_field(1, "S-GAT")); // the Gatchmon to link onto
    let before = g.memory;
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().players[0].battle[0].links(),
        vec!["S-LNK".to_string()]
    );
    assert_eq!(before - e.committed().memory, 1); // §10-1-3 link cost paid
    // The link attachment is a logged public fact. (Revert the LinkAdded
    // emission in xros_link.rs → fails.)
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::LinkAdded { host, card }
                if host.iid == Some(1) && card.card.as_deref() == Some("S-LNK")
        )),
        "link attach must be a logged fact; got {:?}",
        e.events()
    );
}

#[test]
fn b3_new_link_discards_the_only_existing_link() {
    // §4-9-5: only the old Link is eligible, so no choice is needed.
    let reg = Registry::new(vec![&GATCHMON, &LINK_CARD]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-LNK".into()];
    let mut gat = on_field(1, "S-GAT");
    gat.links_mut().push("S-NAV-OLD".into());
    g.players[0].battle.push(gat);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Link {
        player: 0,
        source: LinkSource::Hand(0),
        target: 1,
    });
    assert_eq!(r, StepResult::Idle);
    assert_eq!(
        e.committed().players[0].trash,
        vec!["S-NAV-OLD".to_string()]
    );
    assert_eq!(e.committed().players[0].battle[0].links().len(), 1);
    assert_eq!(
        e.committed().players[0].battle[0].links()[0],
        "S-LNK".to_string()
    );
}

// ───────────────────── B4: §6-6-4 end-of-turn postpone ─────────────────────

// [End of Your Turn] Gain 5 memory.
static EOT_GAIN: CardDef = CardDef {
    number: "S-EOT",
    name: "Eotmon",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 5,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn b4_end_of_turn_gain_postpones_the_turn_end() {
    // §6-6-4: p0's turn is ending (memory on p1's side); [End of Your Turn] gains 5
    // memory, pulling it back to p0's side → the turn end is POSTPONED, p0 keeps the turn.
    let reg = Registry::new(vec![&EOT_GAIN]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = -1; // on p1's side → turn-end condition met
    g.players[0].battle.push(on_field(1, "S-EOT"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
    // The [End of Your Turn] +5 moved memory to +4 (p0's side) → postponed.
    assert_eq!(e.committed().turn, 0); // STILL p0's turn
    assert_eq!(e.committed().phase, Phase::Main);
    assert_eq!(e.committed().memory, 4); // -1 + 5 = 4 on p0's side
}

// ───────────────────── B5: play-from-zone-free ─────────────────────

// [On Deletion] Play this Digimon from the trash without paying the cost (<Fortitude>-like).
static FORTITUDE: CardDef = CardDef {
    number: "S-FORT",
    name: "Fortmon",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // find this card in the controller's trash (it was just trashed on deletion).
                let pos = ctx
                    .game
                    .trash(ctx.controller)
                    .iter()
                    .position(|c| c == "S-FORT");
                match pos {
                    Some(index) => Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            payment: Payment::WithoutPaying,
                            player: ctx.controller,
                            zone: Zone::Trash,
                            index,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ])),
                    None => Ok(crate::OutcomeData::Nothing),
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

// [On Play] Delete 1 opponent Digimon (test deleter for B5).
static DELETER_B5: CardDef = CardDef {
    number: "S-DEL",
    name: "Delmon",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon_prompt(
                    crate::FilterData::opponent_digimon(),
                    false,
                    &PromptRef::position(0),
                )?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::Delete { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn b5_fortitude_replays_self_from_trash_for_free() {
    // Deleting the Fortitude Digimon trashes it; its [On Deletion] plays it back from the
    // trash for free → it returns to the battle area (a fresh instance), trash emptied.
    let reg = Registry::new(vec![&FORTITUDE, &DELETER_B5]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-DEL".into()];
    g.players[1].battle.push(on_field(10, "S-FORT")); // p1's Fortitude Digimon (only target)
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    // Sole opponent Digimon (iid 10) is the forced delete target → deletes p1's Fortitude.
    assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
    // The Fortitude Digimon was deleted then replayed from p1's trash → back on the field,
    // and the trash is empty again.
    assert!(
        e.committed().players[1]
            .battle
            .iter()
            .any(|i| { i.stack_top().map(|s| s.as_str()) == Some("S-FORT") })
    );
    assert!(e.committed().players[1].trash.is_empty());
}

// ───────────────────── B6: under-Tamer placement ─────────────────────

// A Tamer; an effect places a card under it.
static TAMER_B6: CardDef = CardDef {
    number: "S-TMR6",
    name: "Tamer6",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

// Placer Digimon: [On Play] place a Shoutmon card under Tamer iid 1 (test fixture).
static PLACER: CardDef = CardDef {
    number: "S-PLC",
    name: "Placermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(0),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceTrashCardUnderTamer {
                        player: 0,
                        trash_index: 0,
                        tamer: ctx.game.test_reference(50),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn b6_place_under_tamer_inserts_at_bottom() {
    // §4-4-2: PlaceUnderTamer puts the card at the BOTTOM of the under-Tamer stack,
    // keeping the Tamer itself on top.
    let reg = Registry::new(vec![&TAMER_B6, &SHOUTMON, &PLACER]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    // A high fixture iid so the played Placermon's minted iid can't collide with it.
    g.players[0].battle.push(on_field(50, "S-TMR6")); // the Tamer
    g.players[0].hand = vec!["S-PLC".into()];
    g.players[0].trash = vec!["S-SHO".into()];
    g.memory = 0;
    let mut e = Engine::new(g, &reg);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let tamer = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.iid == 50)
        .unwrap();
    // Tamer stays on top; the placed card is below it (bottom).
    assert_eq!(
        tamer.stack(),
        vec!["S-SHO".to_string(), "S-TMR6".to_string()]
    );
}

// ───────────────────── B7: mulligan Method B (pre-game decision flow) ─────────────────────

#[test]
fn b7_mulligan_flow_first_player_then_opponent() {
    let reg = Registry::new(vec![&L3]); // setup() only shuffles ids — registry contents irrelevant
    let mk = || (0..20).map(|i| format!("S-DK{i}")).collect::<Vec<_>>();
    let d0 = Deck {
        main: mk(),
        eggs: vec![],
    };
    let d1 = Deck {
        main: mk(),
        eggs: vec![],
    };
    let (mut e, step) = Engine::begin(d0, d1, 0, 42, &reg);
    // Pauses on the FIRST player's mulligan decision (a YesNo for p0).
    assert_eq!(step, StepResult::AwaitDecision);
    let d = e.decision().unwrap();
    assert_eq!(d.chooser, 0);
    assert_eq!(d.kind, DecisionKind::YesNo);
    // p0 says no mulligan → next pauses on the opponent's (p1's) decision.
    assert_eq!(
        e.answer_choice(Answer::Bool(false)),
        StepResult::AwaitDecision
    );
    assert_eq!(e.decision().unwrap().chooser, 1);
    // p1 says yes → both answered → the first turn auto-advances to p0's Main phase. (These
    // decks have no Digi-Eggs, so the Breeding phase offers no hatch choice and doesn't
    // pause — the open runs straight through Unsuspend/Draw to Main.)
    assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let g = e.committed();
    assert_eq!(g.turn, 0); // §5-2-1-8 first player's turn
    assert_eq!(g.phase, Phase::Main);
    assert_eq!(g.players[0].hand.len(), 5); // §6-3-1-1 first player draws 0 on turn one
    assert_eq!(g.players[0].security.len(), 5);
}

#[test]
fn b7_mulligan_preview_shows_decider_opening_hand() {
    // Regression (mulligan UX): while paused on a mulligan decision, `engine.game()` — the
    // board the server projects to the chooser — must show the just-dealt opening hand, and
    // that hand must EQUAL the one committed if the player declines (so they judge the real
    // hand). Without the pre-game preview, `game()` is an empty placeholder so the prompt
    // shows no hand. (Revert the `pregame_preview` wiring → these fail.)
    let reg = Registry::new(vec![&L3]);
    let mk = || (0..20).map(|i| format!("S-DK{i}")).collect::<Vec<_>>();
    let d0 = Deck {
        main: mk(),
        eggs: vec![],
    };
    let d1 = Deck {
        main: mk(),
        eggs: vec![],
    };
    let (mut e, _) = Engine::begin(d0, d1, 0, 42, &reg);
    // p0 decides first: its 5-card opening hand is visible in the previewed board, and the
    // phase reads the one the first turn opens at — not the placeholder default.
    assert_eq!(e.decision().unwrap().chooser, 0);
    let p0_preview = e.game().players[0].hand.clone();
    assert_eq!(p0_preview.len(), 5);
    assert_eq!(e.game().phase, Phase::Unsuspend);
    // p0 declines → p1 now decides; p1's previewed hand is its own freshly-dealt 5.
    e.answer_choice(Answer::Bool(false));
    assert_eq!(e.decision().unwrap().chooser, 1);
    let p1_preview = e.game().players[1].hand.clone();
    assert_eq!(p1_preview.len(), 5);
    // p1 declines → both committed. The hand each judged is the hand each keeps.
    e.answer_choice(Answer::Bool(false));
    let g = e.committed();
    assert_eq!(g.players[0].hand, p0_preview);
    assert_eq!(g.players[1].hand, p1_preview);
}

#[test]
fn b7_mulligan_flow_survives_serde_roundtrip_at_decision() {
    let reg = Registry::new(vec![&L3]);
    let mk = || (0..20).map(|i| format!("S-DK{i}")).collect::<Vec<_>>();
    let (e, _) = Engine::begin(
        Deck {
            main: mk(),
            eggs: vec![],
        },
        Deck {
            main: mk(),
            eggs: vec![],
        },
        1,
        7,
        &reg,
    );
    // first player is p1; it decides first.
    assert_eq!(e.decision().unwrap().chooser, 1);
    let json = serde_json::to_string(&e.snapshot()).unwrap();
    let cont: Continuation = serde_json::from_str(&json).unwrap();
    let mut e2 = Engine::restore(cont, &reg);
    assert_eq!(e2.decision().unwrap().chooser, 1); // re-derived the same pending decision
    e2.answer_choice(Answer::Bool(false)); // p1 no mulligan
    assert_eq!(e2.answer_choice(Answer::Bool(false)), StepResult::Idle); // p0 no mulligan → start
    assert_eq!(e2.committed().turn, 1);
    // The first turn opened across the roundtrip: no Digi-Eggs ⇒ no Breeding choice ⇒ the
    // open runs straight to Main (pins that `open_first_turn` ran after restore, not just turn).
    assert_eq!(e2.committed().phase, Phase::Main);
}

#[test]
fn b7_mulligan_preview_reflects_an_accepted_redraw() {
    // When a player ACCEPTS the mulligan, the preview shown at the next decision must reflect
    // the redrawn hand — i.e. `pregame_preview` applies the already-answered mulligan with the
    // SAME reshuffle RNG as `setup`. So the hand committed equals the redrawn hand previewed,
    // not the discarded initial one. (Revert the `apply_mulligan` step in `pregame_preview` →
    // preview keeps the initial hand and this mismatch assertion fails.)
    let reg = Registry::new(vec![&L3]);
    let mk = || (0..20).map(|i| format!("S-DK{i}")).collect::<Vec<_>>();
    let (mut e, _) = Engine::begin(
        Deck {
            main: mk(),
            eggs: vec![],
        },
        Deck {
            main: mk(),
            eggs: vec![],
        },
        0,
        99,
        &reg,
    );
    // p0 ACCEPTS its mulligan (whole hand back, reshuffle, redraw 5).
    assert_eq!(e.decision().unwrap().chooser, 0);
    e.answer_choice(Answer::Bool(true));
    // Now p1 decides; the previewed board has p0's redraw applied. Capture it.
    assert_eq!(e.decision().unwrap().chooser, 1);
    let p0_redrawn_preview = e.game().players[0].hand.clone();
    assert_eq!(p0_redrawn_preview.len(), 5);
    // p1 declines → commit. p0's committed hand must equal the redrawn hand it was shown.
    e.answer_choice(Answer::Bool(false));
    assert_eq!(e.committed().players[0].hand, p0_redrawn_preview);
}

#[test]
fn b7_opening_survives_serde_roundtrip_at_breeding_choice() {
    // The pre-game COMMITS once both mulligans resolve; the first-turn opening
    // then runs as the chained system `OpenTurn` step, so a save/load AT the opening
    // Breeding hatch choice carries `in_flight = OpenTurn` (no `pregame`) and must
    // re-derive the same pending decision and resume cleanly to Main. (Decks carry
    // Digi-Eggs so turn one offers a hatch choice that pauses.)
    let reg = Registry::new(vec![&L3]);
    let mk = || (0..20).map(|i| format!("S-DK{i}")).collect::<Vec<_>>();
    let eggs = || (0..5).map(|i| format!("S-EGG{i}")).collect::<Vec<_>>();
    let (mut e, _) = Engine::begin(
        Deck {
            main: mk(),
            eggs: eggs(),
        },
        Deck {
            main: mk(),
            eggs: eggs(),
        },
        0,
        42,
        &reg,
    );
    // Both decline mulligan → the first turn auto-advances and pauses at p0's Breeding choice.
    e.answer_choice(Answer::Bool(false)); // p0 mulligan
    assert_eq!(
        e.answer_choice(Answer::Bool(false)),
        StepResult::AwaitDecision
    ); // p1 → opening pauses
    let d = e.decision().expect("a Breeding-phase choice");
    assert_eq!(d.chooser, 0);
    assert!(matches!(d.kind, DecisionKind::ChooseMode { .. }));
    // Save/load AT the opening decision — `pregame` is still in flight here.
    let cont: Continuation =
        serde_json::from_str(&serde_json::to_string(&e.snapshot()).unwrap()).unwrap();
    assert!(cont.pregame.is_none()); // the set-up game committed at the mulligans' end
    assert_eq!(cont.in_flight, Some(Action::OpenTurn)); // the opening is the system step
    let mut e2 = Engine::restore(cont, &reg);
    assert!(matches!(
        e2.decision().map(|d| &d.kind),
        Some(DecisionKind::ChooseMode { .. })
    )); // same pending decision re-derived
    // Resume "nothing" (mode 0) → reach p0's Main phase.
    assert_eq!(e2.answer_choice(Answer::Number(0)), StepResult::Idle);
    assert_eq!(e2.committed().phase, Phase::Main);
    assert_eq!(e2.committed().turn, 0);
}

// ───────────────────── A6: a field Digi-Egg is treated as a Digimon ─────────────────────

// A Digi-Egg with a printed DP (an ACE/effect-placed egg that can sit in the battle
// area). §4-3-1: on the field it is a Digimon — attackable, can attack, blocks battle.
static FIELD_EGG: CardDef = CardDef {
    number: "S-EGG",
    name: "Fieldegg",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    dp: CardNumber::new(2000), // printed DP so it is a real battle participant (not a §17 stray)
    play_cost: CardNumber::ABSENT,
    ..CardDef::EMPTY
};

static ATK_A6: CardDef = red_dgm("S-ATK", 3, 3000, 3);

#[test]
fn a6_field_digi_egg_is_an_attackable_digimon() {
    // §4-3-1: a Digi-Egg in the battle area is a Digimon → it is a legal attack target,
    // and a battle resolves against it (here it loses to a 3000 attacker and is deleted).
    let reg = Registry::new(vec![&FIELD_EGG, &ATK_A6]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[0].battle.push(on_field(1, "S-ATK")); // 3000 attacker
    let mut egg = on_field(2, "S-EGG"); // 2000 field Digi-Egg
    egg.suspended = true; // a legal attack target must be suspended
    g.players[1].battle.push(egg);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2)
        }),
        StepResult::Idle // the egg IS a legal Digimon target (A6) → battle resolves
    );
    assert_eq!(e.committed().players[1].battle.len(), 0); // egg lost the battle, deleted
    assert_eq!(e.committed().players[0].battle.len(), 1); // attacker survives
}

#[test]
fn a6_field_digi_egg_can_itself_attack() {
    // §4-3-1: a field Digi-Egg may declare an attack like any Digimon.
    let reg = Registry::new(vec![&FIELD_EGG]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[0].battle.push(on_field(1, "S-EGG")); // the egg attacks
    g.players[1].security = vec!["S-EGG".into()]; // a security card to check (egg = SD 2000)
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle // the egg attacked (A6: not blocked by the non-Digimon gate)
    );
    assert!(e.committed().players[0].battle[0].suspended); // it declared (suspended)
}

// A Digimon CARD with no printed DP (a degenerate effect-placed card) — §17-1-3-2-1 trashes
// a "Digimon without DP" in the battle area (distinct from §17-1-3-1's 0-DP deletion, which
// needs a printed DP). Such a card reaching the battle area is a stray to be trashed.
static DPLESS_DIGIMON: CardDef = CardDef {
    number: "S-DPL",
    name: "DplessDigimon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::ABSENT, // no printed DP
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

#[test]
fn a6_dp_less_digimon_in_battle_is_a_trash_target() {
    // §17-1-3-2-1: a Digimon card without DP sitting in the battle area is a TRASH target
    // (not a §17-1-3-1 deletion target — that path requires a printed DP). The next §17
    // sweep removes the whole instance.
    let reg = Registry::new(vec![&DPLESS_DIGIMON]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 5; // AdvancePhase mustn't end the turn — we just want a §17 sweep via settle
    g.players[0].battle.push(on_field(1, "S-DPL"));
    let mut e = Engine::new(g, &reg);
    // Any action settles, running the §17 rule check.
    assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
    assert!(e.committed().players[0].battle.is_empty()); // §17-1-3-2-1 trashed it
    assert!(
        e.committed().players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S-DPL".to_string())
    );
}

// ───────── review triage: burst §8-3-2-1 / fusion gates / token §4-21 ─────────

#[test]
fn b3_burst_digivolve_end_of_turn_trashes_top() {
    // §8-3-2-1: at the end of the turn it burst-digivolved, the burst stack's top card is
    // trashed (a stacked card remains and the top is still a Digimon — both §8-3-2-1). After
    // the burst the stack is [ShineGreymon, ShineBurst]; ending the turn trashes ShineBurst,
    // leaving the ShineGreymon base alive on the field.
    let reg = Registry::new(vec![&MARCUS, &SHINE_BASE, &BURST_RESULT]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10; // burst is economy-safe; the turn doesn't end mid-action
    g.players[0].hand = vec!["S-BST".into()];
    g.players[0].deck = vec!["S-SHB".into()]; // §8-3-3 draw-1
    g.players[0].battle.push(on_field(1, "S-SHB"));
    g.players[0].battle.push(on_field(2, "S-MAR"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        }),
        StepResult::Idle
    );
    // burst happened: top is ShineBurst, base underneath.
    assert_eq!(
        e.committed().players[0].battle[0].stack(),
        vec!["S-SHB".to_string(), "S-BST".to_string()]
    );
    // Now end p0's turn: set memory to p1's side and advance the (Main) phase.
    let mut g2 = e.committed().clone();
    g2.phase = Phase::Main;
    g2.memory = -1; // p0's (turn==0) end condition (`memory < 0`) met
    let mut e2 = Engine::new(g2, &reg);
    assert_eq!(e2.act(Action::AdvancePhase), StepResult::Idle);
    assert_eq!(e2.committed().turn, 1); // handed over to p1
    // §8-3-2-1: ShineBurst (the top) was trashed; the ShineGreymon base survives.
    let inst = &e2.committed().players[0].battle[0];
    assert_eq!(inst.stack(), vec!["S-SHB".to_string()]);
    assert!(
        e2.committed().players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S-BST".to_string())
    );
}

#[test]
fn b3_burst_digivolve_end_of_turn_no_stack_under_does_not_trash() {
    // §8-3-2-1: if no stacked card remains under the top at end of turn, nothing is
    // trashed. We register an instance in burst_pending whose stack is a single card (the
    // degenerate case) and confirm the top is NOT trashed at end of turn. Built by burst-
    // digivolving, then manually clearing the under-card to model "no stacked cards remain".
    let reg = Registry::new(vec![&MARCUS, &SHINE_BASE, &BURST_RESULT]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-BST".into()];
    g.players[0].deck = vec!["S-SHB".into()];
    g.players[0].battle.push(on_field(1, "S-SHB"));
    g.players[0].battle.push(on_field(2, "S-MAR"));
    let mut e = Engine::new(g, &reg);
    e.act(Action::BurstDigivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
        tamer: 2,
    });
    // Reduce the burst stack to a single card (top only) → §8-3-2-1 "no stacked cards".
    let mut g2 = e.committed().clone();
    *g2.players[0].battle[0].stack_mut() = vec!["S-BST".into()];
    g2.phase = Phase::Main;
    g2.memory = -1;
    let mut e2 = Engine::new(g2, &reg);
    assert_eq!(e2.act(Action::AdvancePhase), StepResult::Idle);
    // The lone top card is NOT trashed (nothing remains beneath it).
    assert_eq!(
        e2.committed().players[0].battle[0].stack(),
        vec!["S-BST".to_string()]
    );
    assert!(
        !e2.committed().players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S-BST".to_string())
    );
}

// A Tamer that shares the DNA source color (level None spec) — only the is_field_digimon
// gate (§8-2-1) should reject it as a DNA source.
static DNA_TAMER_BLUE: CardDef = CardDef {
    number: "S-DTB",
    name: "DnaTamerBlue",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
// DNA req keyed on color only (level None) so the Tamer passes dna_source_ok and ONLY the
// field-Digimon gate stops it.
static DNA_RESULT_COLORONLY: CardDef = CardDef {
    number: "S-DNAC",
    name: "DnaColorOnly",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Blue),
            level: None,
        },
        right: DnaSourceSpec {
            color: Some(Color::Green),
            level: None,
        },
        cost: 0,
    }],
    ..CardDef::EMPTY
};

#[test]
fn b3_dna_digivolve_rejects_tamer_source() {
    // §8-2-1: a DNA source must be a Digimon. A blue Tamer matches the color-only spec but
    // must be rejected by the is_field_digimon gate → no DNA digivolution occurs.
    let reg = Registry::new(vec![&DNA_TAMER_BLUE, &DNA_GREEN4, &DNA_RESULT_COLORONLY]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-DNAC".into()];
    g.players[0].deck = vec!["S-DNAC".into()];
    g.players[0].battle.push(on_field(1, "S-DTB")); // the blue Tamer (illegal source)
    g.players[0].battle.push(on_field(2, "S-DG4")); // a legal green Lv.4 Digimon
    let mut e = Engine::new(g, &reg);
    e.act(Action::DnaDigivolve {
        player: 0,
        hand_idx: 0,
        sources: [1, 2],
    });
    // No-op: both source instances and the DNA card stay put (Tamer can't be a source).
    assert_eq!(e.committed().players[0].battle.len(), 2);
    assert_eq!(e.committed().players[0].hand, vec!["S-DNAC".to_string()]);
}

// A Tamer named "Shoutmon" (matches the DigiXros slot by name) — only is_field_digimon
// (§7-2-1) should reject it as a battle material.
static XROS_TAMER_SHOUTMON: CardDef = CardDef {
    number: "S-XTS",
    name: "シャウトモン", // same name as the DigiXros material slot
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

#[test]
fn b3_digixros_rejects_tamer_battle_material() {
    // §7-2-1: a battle-area DigiXros material must be a Digimon. A Tamer named "Shoutmon"
    // matches the slot name but the field-Digimon gate must reject it → no DigiXros.
    let reg = Registry::new(vec![&XROS_TAMER_SHOUTMON, &BALLISTA, &OMNIMON_X]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-XROS".into()];
    g.players[0].battle.push(on_field(1, "S-XTS")); // Tamer "Shoutmon" (illegal material)
    g.players[0].battle.push(on_field(2, "S-BAL")); // a legal Ballistamon
    let before = g.memory;
    let mut e = Engine::new(g, &reg);
    e.act(Action::DigiXros {
        player: 0,
        hand_idx: 0,
        materials: vec![
            crate::XrosMaterialData::Battle(1),
            crate::XrosMaterialData::Battle(2),
        ],
    });
    // No-op: the Tamer + Ballistamon stay on the field, the Xros card stays in hand, no cost.
    assert_eq!(e.committed().players[0].battle.len(), 2);
    assert_eq!(e.committed().players[0].hand, vec!["S-XROS".to_string()]);
    assert_eq!(before, e.committed().memory);
}

// A Tamer named "Gatchmon" (matches the app-fusion `from_name`) — only is_field_digimon
// (§8-4-1) should reject it as the app-fusion target.
static APP_TAMER_GATCHMON: CardDef = CardDef {
    number: "S-ATG",
    name: "ガッチモン", // same name as the app-fusion from_name
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

#[test]
fn b3_app_fusion_rejects_tamer_target() {
    // §8-4-1: the app-fusion target must be a Digimon. A Tamer named "Gatchmon" matches
    // the `from_name` but the field-Digimon gate must reject it → no app fusion.
    let reg = Registry::new(vec![&APP_TAMER_GATCHMON, &NAVIMON, &APP_RESULT]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-APP".into()];
    g.players[0].deck = vec!["S-ATG".into()];
    let mut tamer = on_field(1, "S-ATG"); // Tamer "Gatchmon"
    tamer.links_mut().push("S-NAV".into()); // even with the named link card present
    g.players[0].battle.push(tamer);
    let mut e = Engine::new(g, &reg);
    e.act(Action::AppFusion {
        player: 0,
        hand_idx: 0,
        target: 1,
        link_from: 1,
    });
    // No-op: the Tamer keeps its link card, the app-fusion card stays in hand.
    assert_eq!(
        e.committed().players[0].battle[0].stack(),
        vec!["S-ATG".to_string()]
    );
    assert_eq!(
        e.committed().players[0].battle[0].links(),
        vec!["S-NAV".to_string()]
    );
    assert_eq!(e.committed().players[0].hand, vec!["S-APP".to_string()]);
}

// A token Digimon (§4-21: removed from the game when it leaves the field).
static TOKEN_DGM: CardDef = CardDef {
    number: "S-TOK",
    name: "Tokmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::ABSENT,
    token: true,
    ..CardDef::EMPTY
};
// An effect that returns one chosen Digimon to hand (§: "Return 1 Digimon to the hand").
static BOUNCE: CardDef = CardDef {
    number: "S-BNC",
    name: "Bouncemon",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            let t = ctx.pick_digimon_prompt(
                crate::FilterData::any_digimon(),
                false,
                &PromptRef::position(0),
            )?;
            Ok(crate::OutcomeData::Sequence(
                t.into_iter()
                    .map(|iid| crate::OpData::ReturnToHand { iid })
                    .collect(),
            ))
        },
    })],
    ..CardDef::EMPTY
};

#[test]
fn return_to_hand_removes_token_from_game_not_to_hand() {
    // §4-21: a token Digimon that would be returned to the hand is REMOVED FROM THE GAME —
    // it must not enter the hand, the trash, or any other zone.
    let reg = Registry::new(vec![&TOKEN_DGM, &BOUNCE, &RDG]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-BNC".into()];
    g.players[0].battle.push(on_field(1, "S-TOK")); // the only Digimon → forced target
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::AwaitDecision
    );
    // The only Digimon (iid 1, the token) is the forced bounce target.
    assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
    // The token left the field and went NOWHERE (removed from game): not on field, not in
    // hand, not in trash (only the used Bounce Option is trashed).
    assert!(e.committed().players[0].battle.is_empty());
    assert!(
        !e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"S-TOK".to_string())
    );
    assert!(
        !e.committed().players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S-TOK".to_string())
    );
}

#[test]
fn return_to_hand_token_under_card_removed_from_game() {
    // §4-21: a token UNDER the returned top card (a digivolution card) is removed from the
    // game, not trashed; the non-token top still returns to the hand.
    let reg = Registry::new(vec![&TOKEN_DGM, &BOUNCE, &RDG]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 10;
    g.players[0].hand = vec!["S-BNC".into()];
    // A stack: token (bottom) + a normal Digimon on top.
    let mut inst = on_field(1, "S-TOK");
    inst.stack_mut()
        .push(StackCard::up(("S-RDG".to_string()).into())); // S-RDG is now the top (a real card)
    g.players[0].battle.push(inst);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0
        }),
        StepResult::AwaitDecision
    );
    // The only Digimon (iid 1) is the forced bounce target.
    assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
    // Top (S-RDG) returns to hand; the under-token is removed from game (not trashed).
    assert!(
        e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"S-RDG".to_string())
    );
    assert!(
        !e.committed().players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"S-TOK".to_string())
    );
    assert!(
        !e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"S-TOK".to_string())
    );
}

// F9: an [On Play] that grants <Blocker> to ONE of the OPPONENT's Digimon "until the end
// of YOUR next turn". The duration's "your" = the EFFECT CONTROLLER (the player who played
// this), NOT the buffed instance's owner. So the buff must outlive the opponent's
// intervening turn and expire only at the end of the controller's next turn.
static GRANT_TO_OPP: CardDef = CardDef {
    number: "S-GTO",
    name: "GrantToOpp",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(0),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let target = ctx.pick_digimon_prompt(
                    crate::FilterData::opponent_digimon(),
                    false,
                    &PromptRef::position(0),
                )?;
                Ok(crate::OutcomeData::Sequence(
                    target
                        .into_iter()
                        .map(|iid| crate::OpData::GrantKeyword {
                            targets: vec![iid],
                            keyword: Kw::Blocker,
                            duration: crate::DurationData::UntilEndOfYourNextTurn,
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn f9_your_next_turn_duration_is_relative_to_controller_not_target_owner() {
    // p0 plays GrantToOpp on p0's turn, granting <Blocker> to p1's Digimon "until end of
    // YOUR (= p0's) next turn". Holder = controller (p0): applied on p0's turn it expires at
    // the end of p0's NEXT turn — so it must STILL be present at the start of p0's next turn
    // (after p1's whole turn). With the old (buggy) holder = target owner (p1), it would
    // instead expire one turn early (end of p1's first turn) and be GONE here.
    let reg = Registry::new(vec![&GRANT_TO_OPP]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[0].hand = vec!["S-GTO".into()];
    g.players[0].deck = vec!["S-GTO".into()];
    g.players[1].deck = vec!["S-GTO".into()];
    g.players[1].battle.push(on_field(7, "S-GTO")); // p1's Digimon (the grant target)
    g.memory = 0; // free play keeps memory on p0's side
    let mut e = Engine::new(g, &reg);
    // Sole opponent Digimon (iid 7) is the forced grant target — prompted.
    assert_eq!(
        e.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![7])), StepResult::Idle);
    // The grant landed on p1's Digimon (iid 7).
    assert_eq!(
        e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 7)
            .map(|i| i.buffs().len()),
        Some(1)
    );
    // p0 ends their turn → p1's turn. Then p1 ends their turn → p0's NEXT turn opens.
    e.act(Action::Pass); // p0 → p1
    e.act(Action::Pass); // p1 → p0 (p0's NEXT turn)
    // The buff must STILL be present: it expires only at the END of p0's next turn,
    // which has only just begun. (The bug would have expired it at p1's turn-end.)
    let buffs_now = e.committed().players[1]
        .battle
        .iter()
        .find(|i| i.iid == 7)
        .map(|i| i.buffs().len());
    assert_eq!(
        buffs_now,
        Some(1),
        "buff is controller-relative: still active at the start of the controller's next turn"
    );
}

// A real inherited keyword grant raises its holder's Link capacity.
static LINK_PLUS2: CardDef = CardDef {
    number: "S-LP2",
    name: "LinkPlus2",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Keyword(Property::LinkPlus(1))]),
    }],
    ..CardDef::EMPTY
};

#[test]
fn f11_inherited_link_plus_raises_the_holders_capacity() {
    // An inherited grant applies; an ordinary top icon buried underneath does not.
    let reg = Registry::new(vec![&GATCHMON, &LINK_PLUS2]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.memory = 5; // a settle happens via AdvancePhase, running §17 — turn must not end
    let mut inst = on_field(1, "S-LP2"); // LinkPlus2 at the bottom
    inst.stack_mut()
        .push(StackCard::up(("S-GAT".to_string()).into())); // Gatchmon on top (no link icon of its own)
    inst.links_mut().push("S-NAV1".into()); // two link cards present
    inst.links_mut().push("S-NAV2".into());
    g.players[0].battle.push(inst);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
    // The inherited Link +1 raises capacity to 2.
    assert_eq!(e.committed().players[0].battle[0].links().len(), 2);
}
