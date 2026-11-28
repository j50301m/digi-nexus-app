//! A card that cannot stand alone in the battle area. Q1921 (BT9-109 [X Antibody],
//! updated 2024-03-28), on what happens when ＜De-Digivolve＞ makes an Option the topmost card of
//! a stack. Official English edition, verbatim:
//!
//! > "As with Digimon without DP, this card can't exist in the battle area as the top card,
//! > therefore it's trashed. This isn't considered deletion. If this card has other digivolution
//! > cards under it, they are also trashed."
//!
//! "As with Digimon without DP" is the ruling's own analogy to §17-1-3-2-1 — the reason the Option
//! branch shares one §17-1-3-2 trash list with the DP-less-Digimon branch instead of getting a
//! pass of its own: the ruling puts both cards in one category, so they are gathered together and
//! leave together.
//!
//! Three properties, each pinned below: the WHOLE stack leaves (§4-7-8), it is not a deletion
//! (§17-1-3-2 is the trash list, not the §17-1-3-1 deletion list), and it is a RULE trash — so no
//! "an effect trashed this digivolution card" reactor fires, and the card's own 「効果で破棄でき
//! ない」 protection does not bar it. The last one is self-consistent: precisely BECAUSE the rules
//! are doing it, the protected card goes anyway (proved on the real card in `cards/BT9/BT9_109.rs`).
//!
//! The mechanism is §17-1-3-2-2 ("Option cards in the battle area, **except** those placed by an
//! effect") read together with §4-28 (which defines "Option card in the battle area" as an
//! effect-PLACED one). It is a rule CHECK, not a peel side effect: §17-1-2-2 forbids rule checks
//! during effect processing, so the surfaced Option stays on the board until the resolving effect
//! finishes. That is also why it covers every op that can surface a buried Option, not just the
//! peel — ＜De-Digivolve＞, `Op::TrashTopOfStack`, `Op::ReturnTopOfStackToHand`,
//! `Op::TopCardToSecurity` and the ＜CS-cycle＞ all leave the same illegal board, and one sweep
//! answers all of them.
//!
//! Every assertion here has a control on the same board shape: the paths that must NOT change
//! (a Tamer top — §8-3-2-1's own parenthetical keeps it on the field; a Digimon top; an
//! effect-placed ＜Delay＞ Option) are asserted to still work, so a mutation that widened the sweep
//! would be caught here rather than nowhere.

use crate::*;

const fn dgm(number: &'static str, level: u8) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(1000 * level as i32),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

static LV5: CardDef = dgm("S425-LV5", 5);
static LV3: CardDef = dgm("S425-LV3", 3);

/// The Q1921 bottom card: a Digi-Egg (§4-3-1 a Digimon once on the field, and DP-less).
static EGG: CardDef = CardDef {
    number: "S425-EGG",
    name: "S425-EGG",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    ..CardDef::EMPTY
};

/// A plain Option with no effects — the [X Antibody] stand-in, buried as a digivolution card.
static OPT: CardDef = CardDef {
    number: "S425-OPT",
    name: "S425-OPT",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

/// A Tamer — §8-3-2-1's parenthetical ("it became a Tamer via ＜De-Digivolve＞") says a stack whose
/// top became a Tamer is still there at the end of the turn, so a Tamer top is NOT on any
/// §17-1-3-2 list. The control that keeps the sweep honest about card types.
static TAMER: CardDef = CardDef {
    number: "S425-TAM",
    name: "S425-TAM",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// An Option whose `[Main]` places ITSELF in the battle area — a §4-28 "Option card in the battle
/// area", the ONE Option top §17-1-3-2-2 spares. Its board shape (one Option card, nothing under
/// it) is identical to a stack peeled down to a buried Option, so only the provenance tells them
/// apart; that is exactly what this control tests.
static DELAY_OPT: CardDef = CardDef {
    number: "S425-DELAY",
    name: "S425-DELAY",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |_| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::PlaceThisOptionInBattle,
            ]))
        },
    })],
    ..CardDef::EMPTY
};

/// Buried under the Option: draws 1 when an EFFECT trashes it from digivolution cards.
static REACTOR: CardDef = CardDef {
    effects: &[Effect::new(
        When::ThisDigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S425-REACT", 3)
};

/// A bystander that draws 1 whenever ANY Digimon is deleted — the "is it a deletion?" probe.
static DEATH_WATCH: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S425-WATCH", 4)
};

/// A bystander that draws 1 whenever an Option card is trashed from the battle area (§4-28-worded,
/// Q3166) — the probe for whether the rule trash of a NON-§4-28 Option fires it.
static OPT_WATCH: CardDef = CardDef {
    effects: &[Effect::new(
        When::OptionTrashedFromBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S425-OWATCH", 4)
};

/// A board card whose `[Main]` fires one fixed op batch at the victim instance, iid 10.
macro_rules! actor {
    ($name:ident, $num:literal, $($op:tt)*) => {
        static $name: CardDef = CardDef {
            effects: &[Effect::new(When::Main, EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
uses_per_turn: 0,
                condition: None,
                run: |ctx| Ok(ctx.test_expose_outcome(crate::Outcome::Sequence(vec![$($op)*]))),
            })],
            ..dgm($num, 4)
        };
    };
}

actor!(
    DEDIG3,
    "S425-DDG",
    crate::OpData::DeDigivolve { iid: 10, max: 3 }
);
// A ＜De-Digivolve 1＞: since ruling 58 the strip no longer halts at a level-less
// would-be top, so surfacing a BURIED Option and leaving it there takes a peel that stops on
// its own count. A ＜De-Digivolve 3＞ over the same stack now peels the Option off itself —
// which is §16-12-6 working, not this sweep, and is pinned in `dedigivolution_level_floor_tests`.
actor!(
    DEDIG1,
    "S425-DD1",
    crate::OpData::DeDigivolve { iid: 10, max: 1 }
);
actor!(
    TOP_TRASH,
    "S425-TTS",
    crate::OpData::TrashTopOfStack { iid: 10 }
);
actor!(
    TOP_HAND,
    "S425-TRH",
    crate::OpData::ReturnTopOfStackToHand { iid: 10 }
);
actor!(
    TOP_SEC,
    "S425-TCS",
    crate::OpData::TopCardToSecurity { iid: 10 }
);
actor!(
    TOP_CYCLE,
    "S425-CYC",
    crate::OpData::PlaceOwnTopStackAsBottomDigivolution { iid: 10 }
);
actor!(DELETER, "S425-DEL", crate::OpData::Delete { iid: 10 });
actor!(
    BOTTOM_TRASH,
    "S425-BOT",
    crate::OpData::TrashBottomDigivolution {
        iid: 10,
        count: Declared::Fixed(1)
    }
);
actor!(
    OPT_TRASH,
    "S425-OTR",
    crate::OpData::TrashOptionInBattle { iid: 10 }
);
// §1-2: a victory in the same effect batch stops rule processing.
actor!(
    DEDIG_WIN,
    "S425-WIN",
    crate::OpData::DeDigivolve { iid: 10, max: 3 },
    crate::OpData::WinGame { player: 0 }
);

/// An ＜Armor Purge＞ Digimon printed at **0 DP**. §17-1-3-1 dooms it on the rule check itself, so
/// its §16-19 prevent — "trash this Digimon's TOP card to prevent its deletion" — is paid INSIDE
/// `rule_check_step`'s own `doomed` loop. That top-pop is the one Option-surfacing path that
/// happens during the sweep rather than before it; see
/// `an_option_surfaced_inside_the_sweep_is_swept_by_that_same_pass`.
static APMON0: CardDef = CardDef {
    number: "S425-AP0",
    name: "S425-AP0",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(0),
    play_cost: CardNumber::new(4),
    properties: &[Property::ArmorPurge],
    ..CardDef::EMPTY
};

/// The BT9-044 Magnamon (X Antibody) shape, printed at **0 DP** so §17-1-3-1 dooms it on the rule
/// check itself: a `When::WouldBeDeleted` prevent whose §15-8-5 COST peels its own top card
/// (`Op::PlaceTopOfThisOnSecurityFacedown` — the same pop as ＜Armor Purge＞, security-face-down
/// instead of trash). The SECOND op that can surface a buried Option from inside the `doomed`
/// loop; see `a_prevent_cost_paid_with_its_own_top_surfaces_an_option_mid_sweep`. The real card
/// gates on Q1840 (unpayable below 2 stack cards) and on the BT9-103 security-add lock; neither is
/// modelled here, because what is under test is the ORDERING, not BT9-044's own conditions.
static SHED0: CardDef = CardDef {
    number: "S425-SHED",
    name: "S425-SHED",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(0),
    play_cost: CardNumber::new(4),
    effects: &[Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::WouldBeDeleted { ref iid, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if *iid != me {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::PlaceTopOfThisOnSecurityFacedown {
                        iid: me,
                    }],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

// An actor whose `[Main]` touches nothing — it exists only to make the engine run an action, and
// therefore a `settle()`, over a board that is already illegal.
actor!(NUDGE, "S425-NDG", crate::OpData::Draw { player: 0, n: 1 });

fn reg() -> Registry {
    Registry::new(vec![
        &LV5,
        &LV3,
        &EGG,
        &OPT,
        &TAMER,
        &DELAY_OPT,
        &REACTOR,
        &DEATH_WATCH,
        &OPT_WATCH,
        &DEDIG3,
        &DEDIG1,
        &TOP_TRASH,
        &TOP_HAND,
        &TOP_SEC,
        &TOP_CYCLE,
        &DELETER,
        &BOTTOM_TRASH,
        &OPT_TRASH,
        &APMON0,
        &SHED0,
        &NUDGE,
        &DEDIG_WIN,
    ])
}

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    Instance {
        iid,
        stack: stack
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

/// p0 acts (actor at iid 1) on its OWN victim at iid 10 — every op used here is friendly-scoped
/// except ＜De-Digivolve＞, and keeping one side avoids an immunity/targeting variable.
fn board(actor: &'static CardDef, victim_stack: &[&str]) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].deck = vec![("S425-LV3".to_string()).into(); 10];
    g.players[1].deck = vec![("S425-LV3".to_string()).into(); 10];
    g.players[0].battle.push(inst(1, &[actor.number]));
    g.players[0].battle.push(inst(10, victim_stack));
    g
}

fn drive(e: &mut Engine, action: Action) {
    let mut r = e.act(action);
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        r = match e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                e.answer_choice(Answer::Iids(vec![10]))
            }
            DecisionKind::ChooseDigimon { options, .. } => {
                e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
            }
            DecisionKind::ChooseCards { options, max, .. } => {
                let take = (max as usize).min(options.len());
                e.answer_choice(Answer::Indices((0..take).collect()))
            }
            DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Bool(true)),
        };
    }
    assert_eq!(r, StepResult::Idle, "the drive never settled");
}

fn on_field(g: &Game, p: usize, iid: Iid) -> bool {
    g.players[p].battle.iter().any(|i| i.iid == iid)
}

fn stack_of(g: &Game, p: usize, iid: Iid) -> Option<Vec<String>> {
    g.players[p]
        .battle
        .iter()
        .find(|i| i.iid == iid)
        .map(|i| i.stack().clone())
}

// ────────────── (a) the ruling's three properties ──────────────

#[test]
fn the_surfaced_option_takes_the_whole_stack_with_it() {
    // The ruling's own worked example, bottom to top: Lv.2 Digi-Egg / Lv.3 / [X Antibody] / Lv.5.
    // ＜De-Digivolve 1＞ takes the Lv.5 and the count runs out — then the rules take the surfaced
    // Option AND both cards beneath it. (The declared count is what stops the strip here: since
    // ruling 58 a level-less card is no longer a stopping condition, so a ＜De-Digivolve 3＞ would
    // peel the Option itself and leave the Lv.3 standing — a different board, tested elsewhere.)
    let reg = reg();
    let g = board(&DEDIG1, &["S425-EGG", "S425-LV3", "S425-OPT", "S425-LV5"]);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert!(
        !on_field(c, 0, 10),
        "the instance is gone — not 'trash the Option, leave the Lv.3 standing'"
    );
    for card in ["S425-LV5", "S425-OPT", "S425-LV3", "S425-EGG"] {
        assert!(
            c.players[0].trash.iter().any(|x| x == card),
            "{card} reached the trash"
        );
    }
}

#[test]
fn the_rule_trash_is_not_a_deletion() {
    // "This isn't considered deletion" (Q1921): nothing keyed to a deletion may fire, and the
    // display fact must not claim one either.
    let reg = reg();
    let mut g = board(&DEDIG3, &["S425-OPT", "S425-LV5"]);
    g.players[0].battle.push(inst(2, &["S425-WATCH"]));
    let before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let saw_deleted = e
        .events()
        .iter()
        .any(|ev| matches!(ev, ClientEvent::Deleted { .. }));
    let saw_left_field = e.events().iter().any(|ev| {
        matches!(
            ev,
            ClientEvent::LeftField {
                to: Zone::Trash,
                ..
            }
        )
    });
    let c = e.committed();
    assert!(!on_field(c, 0, 10), "the stack left the battle area");
    assert_eq!(
        c.players[0].hand.len(),
        before,
        "no ＜Draw 1＞: 'when a Digimon is deleted' did not trigger"
    );
    assert!(!saw_deleted, "no Deleted display fact for a rule trash");
    assert!(saw_left_field, "the player still sees the stack leave");
}

#[test]
fn a_deletion_of_the_same_board_does_fire_the_watcher() {
    // Control for the test above: the probe has teeth — delete the very same instance and the
    // 'when a Digimon is deleted' bystander draws.
    let reg = reg();
    let mut g = board(&DELETER, &["S425-OPT", "S425-LV5"]);
    g.players[0].battle.push(inst(2, &["S425-WATCH"]));
    let before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert!(!on_field(c, 0, 10));
    assert_eq!(
        c.players[0].hand.len(),
        before + 1,
        "a real deletion fires the watcher"
    );
}

#[test]
fn the_rule_trash_is_not_an_effect_trashing_a_digivolution_card() {
    // A RULE trash, so the buried "when an effect trashes this digivolution card" reactor stays
    // silent even though the reactor card does reach the trash. ＜De-Digivolve 1＞: the count is
    // what leaves the Option on top (ruling 58 — a level-less card no longer stops the strip).
    let reg = reg();
    let g = board(&DEDIG1, &["S425-REACT", "S425-OPT", "S425-LV5"]);
    let before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert!(!on_field(c, 0, 10));
    assert!(
        c.players[0].trash.iter().any(|x| x == "S425-REACT"),
        "the reactor card is in the trash — it just did not get there by an effect"
    );
    assert_eq!(
        c.players[0].hand.len(),
        before,
        "no ＜Draw 1＞: the rules trashed it, not an effect"
    );
}

#[test]
fn an_effect_trashing_the_same_buried_card_does_fire_the_reactor() {
    // Control for the test above: the same buried reactor, taken by an effect that really does
    // trash a digivolution card.
    let reg = reg();
    let g = board(&BOTTOM_TRASH, &["S425-REACT", "S425-OPT", "S425-LV5"]);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "an effect trash of a digivolution card fires the buried reactor"
    );
}

// ────────────── (b) §4-28: which Option tops are spared ──────────────

#[test]
fn an_effect_placed_option_is_never_swept() {
    // §17-1-3-2-2 exempts Options an EFFECT placed in the battle area. The board shape is
    // identical to a stack peeled down to a lone Option, so only the provenance separates them.
    let reg = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].deck = vec![("S425-LV3".to_string()).into(); 10];
    g.players[0].hand = vec!["S425-DELAY".into()];
    g.players[0].battle.push(inst(1, &["S425-LV3"])); // §4-22 red requirement
    let mut e = Engine::new(g, &reg);
    drive(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
    );
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("S425-DELAY")),
        "a ＜Delay＞ Option placed by an effect stays in the battle area"
    );
    assert!(
        !c.players[0].trash.iter().any(|x| x == "S425-DELAY"),
        "…and is not in the trash"
    );
}

#[test]
fn the_option_trashed_trigger_is_scoped_to_effect_placed_options() {
    // §4-28 defines "Option card in the battle area" as an effect-placed one, so a surfaced
    // Option the rules trash is precisely the Option that cannot be referenced as one — the
    // §4-28-worded "when an Option card is trashed from the battle area" trigger stays silent.
    let reg = reg();
    let mut g = board(&DEDIG3, &["S425-OPT", "S425-LV5"]);
    g.players[0].battle.push(inst(2, &["S425-OWATCH"]));
    let before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert!(!on_field(c, 0, 10), "the stack still left");
    assert_eq!(
        c.players[0].hand.len(),
        before,
        "no ＜Draw 1＞: a §17-1-3-2-2 rule trash is not an Option card in the battle area leaving"
    );
}

#[test]
fn trashing_a_real_option_in_the_battle_area_does_fire_the_trigger() {
    // Control for the test above: the same probe, over a §4-28 Option — the ＜Delay＞-activation
    // shape (`Op::TrashOptionInBattle`) still fires it. `next_iid` is seeded so the placed Option
    // lands on iid 10, the fixed target of the actor's op.
    let reg = reg();
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = 8;
    g.next_iid = 10;
    g.players[0].deck = vec![("S425-LV3".to_string()).into(); 10];
    g.players[0].hand = vec!["S425-DELAY".into()];
    g.players[0].battle.push(inst(2, &["S425-OWATCH"])); // probe + the §4-22 red requirement
    g.players[0].battle.push(inst(3, &["S425-OTR"]));
    let mut e = Engine::new(g, &reg);
    drive(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
    );
    let before = e.committed().players[0].hand.len();
    assert!(
        e.committed().players[0]
            .battle
            .iter()
            .any(|i| i.iid == 10 && i.stack_top().map(String::as_str) == Some("S425-DELAY")),
        "the placed Option took iid 10"
    );
    drive(&mut e, Action::ActivateMain { iid: 3 });
    assert_eq!(
        e.committed().players[0].hand.len(),
        before + 1,
        "a §4-28 Option leaving the battle area DOES fire the trigger"
    );
}

// ────────────── (c) every path that can surface a buried Option ──────────────

#[test]
fn every_top_removal_path_that_surfaces_an_option_ends_the_same_way() {
    // The sweep is a state-based rule check, so it does not care WHICH op took the top card off.
    // All five survivors-with-a-new-top ops leave the same illegal board and get the same answer.
    let reg = reg();
    for actor in [&DEDIG3, &TOP_TRASH, &TOP_HAND, &TOP_SEC, &TOP_CYCLE] {
        let g = board(actor, &["S425-OPT", "S425-LV5"]);
        let mut e = Engine::new(g, &reg);
        drive(&mut e, Action::ActivateMain { iid: 1 });
        let c = e.committed();
        assert!(
            !on_field(c, 0, 10),
            "{}: the surfaced Option cannot stand alone",
            actor.number
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "S425-OPT"),
            "{}: the Option itself reached the trash",
            actor.number
        );
    }
}

#[test]
fn an_option_surfaced_inside_the_sweep_is_swept_before_the_action_commits() {
    // The EIGHTH surfacing path, and one of TWO that can run INSIDE the rule check instead of
    // before it (the other is BT9-044's prevent cost — see the sibling test below). The six that
    // only ever surface their Option during effect processing are answered by the unconditional
    // `settle()` closing `run_action`, which re-runs the whole check on a fresh snapshot. §16-19
    // ＜Armor Purge＞ is different: a 0-DP ＜Armor Purge＞ Digimon is doomed by §17-1-3-1 on the
    // check itself, and pays by popping its own top card — surfacing the Option from inside the
    // sweep that was supposed to be looking at a fixed board.
    //
    // Re-derived WHICH pass takes it, and the answer changed: the pop is rule PROCESSING,
    // so §17-1-2-1 ends this check and the NEXT one — a genuinely fresh snapshot — sweeps the
    // Option. Until then it was the same call's second read (`strays` gathered below the `doomed`
    // loop under an ORDER-CRITICAL note), because a PREVENTED deletion reported `any == false` and
    // there was no next check to hand it to. This test was named
    // `..._is_swept_by_that_same_pass` and asserted a mechanism, not a rule; what it always
    // actually pinned is below, and is the part that matters.
    //
    // REVERT-PROOF: make `rule_check_step` report `changed` from the outer `delete` alone again
    // and this goes red — `settle` stops with the surfaced Option standing, it COMMITS, and the
    // next `Sim::new` seeds it as effect-placed, exempt from §17-1-3-2-2 forever.
    let reg = reg();
    let mut g = board(&NUDGE, &["S425-OPT", "S425-AP0"]);
    g.players[0].battle.push(inst(2, &["S425-WATCH"]));
    let hand_before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let saw_deleted = e
        .events()
        .iter()
        .any(|ev| matches!(ev, ClientEvent::Deleted { .. }));
    let c = e.committed();
    assert!(
        !saw_deleted,
        "＜Armor Purge＞ PREVENTED the §17-1-3-1 deletion — that is what leaves `any` false"
    );
    assert_eq!(
        c.players[0].hand.len(),
        hand_before + 1,
        "only the actor's own ＜Draw 1＞: no deletion happened for the watcher to see"
    );
    assert!(
        c.players[0].trash.iter().any(|x| x == "S425-AP0"),
        "the ＜Armor Purge＞ cost trashed the top card, surfacing the Option beneath"
    );
    assert!(
        !on_field(c, 0, 10),
        "…and the sweep took the surfaced Option before the action committed — a committed game \
         must never hold one, or the next run's §4-28 seed reads it as effect-placed"
    );
    assert!(
        c.players[0].trash.iter().any(|x| x == "S425-OPT"),
        "the Option itself reached the trash"
    );
}

#[test]
fn a_prevent_cost_paid_with_its_own_top_surfaces_an_option_mid_sweep() {
    // ＜Armor Purge＞ is NOT the only §15-8-5 prevent cost that pops a top from inside the `doomed`
    // loop, and reading it as an engine-fixed keyword quirk is what made the ordering look like a
    // one-card special case. BT9-044 Magnamon (X Antibody) is the same shape written on a card:
    // `When::WouldBeDeleted` → `Outcome::Prevent { cost_sequence: [Op::PlaceTopOfThisOnSecurityFacedown] }`,
    // i.e. peel my own top, survive as the card beneath — the destination is security-face-down
    // instead of the trash, and nothing else differs. The real card's Q1840 gate ("unpayable below
    // 2 stack cards") guarantees there IS a card beneath, so a buried Option is exactly what it can
    // uncover. Same board shape as the ＜Armor Purge＞ test above, same expectation: the surfaced
    // Option must be taken before the action commits (by the §17-1-2-1 rule check that
    // follows this one, on a fresh snapshot — not, as this comment used to say, by the same pass).
    let reg = reg();
    let g = board(&NUDGE, &["S425-OPT", "S425-SHED"]);
    let sec_before = g.players[0].security.len();
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let saw_deleted = e
        .events()
        .iter()
        .any(|ev| matches!(ev, ClientEvent::Deleted { .. }));
    let c = e.committed();
    assert!(
        !saw_deleted,
        "the prevent fired — a PREVENTED §17-1-3-1 deletion is what leaves `any` false"
    );
    assert_eq!(
        c.players[0].security.len(),
        sec_before + 1,
        "the cost was actually paid: the peeled top went to security face down"
    );
    assert!(
        !on_field(c, 0, 10),
        "the sweep took the Option the cost surfaced — the second in-sweep path, not just \
         ＜Armor Purge＞"
    );
    assert!(
        c.players[0].trash.iter().any(|x| x == "S425-OPT"),
        "the Option itself reached the trash"
    );
    assert!(
        !c.players[0].trash.iter().any(|x| x == "S425-SHED"),
        "…and the card that paid did NOT: it left for security, which is the whole point of the \
         shape being distinct from ＜Armor Purge＞"
    );
}

// ────────────── (d) the tops that must be left alone ──────────────

#[test]
fn a_tamer_top_left_by_a_de_digivolve_stays_on_the_field() {
    // §8-3-2-1's own parenthetical — "it became a Tamer via ＜De-Digivolve＞" — presumes exactly
    // this board and leaves the stack standing. A Tamer in the battle area IS its home, so it is
    // on none of the §17-1-3-2 lists.
    let reg = reg();
    let g = board(&DEDIG3, &["S425-TAM", "S425-LV5"]);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert_eq!(
        stack_of(c, 0, 10),
        Some(vec!["S425-TAM".to_string()]),
        "a surfaced Tamer keeps its place in the battle area"
    );
}

#[test]
fn a_digimon_top_left_by_a_de_digivolve_stays_on_the_field() {
    // The everyday peel: the sweep must not touch a perfectly legal Digimon top.
    let reg = reg();
    let g = board(&DEDIG3, &["S425-LV3", "S425-LV5"]);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert_eq!(
        stack_of(c, 0, 10),
        Some(vec!["S425-LV3".to_string()]),
        "＜De-Digivolve＞ de-formed the Digimon and left it there"
    );
}

#[test]
fn a_dp_less_digimon_top_is_still_a_1_3_2_1_trash_target() {
    // The neighbouring branch of the same sweep, untouched : a Digi-Egg surfaced into
    // the battle area is a Digimon (§4-3-1) WITHOUT DP, so §17-1-3-2-1 takes it. Its own control
    // group — if the Option branch were written so as to shadow this one, this goes red.
    let reg = reg();
    let g = board(&TOP_TRASH, &["S425-EGG", "S425-LV3"]);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert!(!on_field(c, 0, 10), "§17-1-3-2-1 trashed the DP-less top");
    assert!(c.players[0].trash.iter().any(|x| x == "S425-EGG"));
}

// ────────────── (e) the one board where the derivation's premise is false ──────────────

#[test]
fn a_run_that_wins_while_surfacing_an_option_commits_with_it_standing() {
    // §1-2 stops further rules after the winner is decided; provenance still remains unmarked.
    let reg = reg();
    let g = board(&DEDIG_WIN, &["S425-OPT", "S425-LV5"]);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert_eq!(c.winner(), Some(0), "the same run also decided the game");
    assert_eq!(
        stack_of(c, 0, 10),
        Some(vec!["S425-OPT".to_string()]),
        "§1-2 stopped the settle before the sweep, so the surfaced Option reached the commit"
    );

    // Reopening a synthetic winner-cleared snapshot must not promote that physical Option.
    let mut next = c.clone();
    next.result = None;
    next.phase = Phase::Main;
    next.turn = 0;
    next.memory = 8;
    next.players[0].battle.push(inst(2, &["S425-NDG"]));
    next.players[0].battle.push(inst(3, &["S425-OWATCH"]));
    next.players[0].battle.push(inst(4, &["S425-OTR"]));
    let mut e2 = Engine::new(next, &reg);
    drive(&mut e2, Action::ActivateMain { iid: 2 });
    assert!(
        !on_field(e2.committed(), 0, 10),
        "a fresh run sweeps the unplaced Option"
    );
    let before = e2.committed().players[0].hand.len();
    drive(&mut e2, Action::ActivateMain { iid: 4 });
    assert_eq!(
        e2.committed().players[0].hand.len(),
        before,
        "rule cleanup is not a placed-Option trash trigger"
    );
}
