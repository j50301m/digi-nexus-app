//! (BT25) Batch B — would-window / zone-scan mechanism tests. Each builds throwaway
//! `CardDef` statics with the new `When`/`Replace`/`Op`/sweep shapes and drives them through the
//! REAL engine path (`Engine::act` / `resume`), failing if the mechanism is reverted. Mirrors
//! `ascension_and_link_provenance_tests.rs` (Batch A).
//!
//! B1  `When::WouldLink` + `crate::ReplaceData::ReduceLinkCost` — the §10-1-2-3 window at BOTH pay sites.
//! B2  `When::WouldBeUsed` battle-area responder pool (the M6 `WouldBePlayed` board pool, §9-1).
//! B3  `ActiveAt::Link` would-leave boxes: the prevent polls (via `collect_responders`' standard
//!     link scan) + the `WouldLeaveSelf` observer symmetry scan.
//! B4  the parameterised turn-end SECURITY sweep: `{Security}[End of Your Turn]` (turn player)
//!     alongside the BT20 `{Security}[End of Opponent's Turn]` (non-turn player).
//! B5  `crate::OpData::PlaceThisSecurityCardUnder` — security slot → host's bottom digivolution card.

use crate::*;

// ───────────────────────────── shared test-card builders ─────────────────────────────

const fn dgm(number: &'static str, colors: &'static [Color], level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors,
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(level as i32),
        ..CardDef::EMPTY
    }
}

fn on_field(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards.iter().map(|c| c.to_string().into()).collect(),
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 5;
    g.memory = 10;
    g.next_iid = 100;
    g
}

fn drain(e: &mut Engine, mut r: StepResult, yes: bool) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        // Only yes/no gates (and the pending picker, answered "ask each" to keep
        // the pre-picker default order) may pause in these tests — anything else is a test
        // bug that must surface loudly, not be silently absorbed by a wrong-typed answer.
        r = match e.decision().map(|d| d.kind.clone()) {
            Some(DecisionKind::ChooseReaction { options }) => {
                e.resume(Answer::Number(if yes { 0 } else { options.len() as i32 }))
            }
            Some(DecisionKind::YesNo) => e.resume(Answer::Bool(yes)),
            Some(DecisionKind::ChoosePendingEffect { options }) => {
                e.resume(Answer::Number(options.len() as i32))
            }
            other => panic!("drain(): unexpected decision {other:?}"),
        };
    }
    r
}

// A no-effect filler Digimon.
static FILL: CardDef = dgm("T-FILL", &[Color::Red], 3, 3000);

// ═══════════════════════════ B1: `When::WouldLink` window ═══════════════════════════
//
// BT25-045 Onmon: "[Your Turn] [Once Per Turn] When a [Social], [Tool] or [Game] trait card would
// link to this Digimon, you may reduce the cost by 1." (BT25-004 Tapmon: the same box INHERITED.)

// A linkable card: `[Link]` cost 3, no condition.
static LINK3: CardDef = CardDef {
    link: Some(LinkReq {
        min_level: None,
        traits: &[],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 1000,
    ..dgm("T-LINK3", &[Color::Green], 3, 2000)
};

// A host whose PRINTED top box reduces every incoming link's cost by 1 ([Once Per Turn]).
// ＜Link +1＞ so two attached links never trip the §17-1-3-2-5 trim in the OPT test.
static HOST_RED1: CardDef = CardDef {
    properties: &[Property::LinkPlus(1)],
    effects: &[Effect::new(
        When::WouldLink,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReduceLinkCost(1),
                }))
            },
        },
    )],
    ..dgm("T-HOSTRED1", &[Color::Green], 4, 4000)
};

// The Tapmon shape: the SAME box as an INHERITED (digivolution-card) effect.
static INH_RED1: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLink,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReduceLinkCost(1),
                }))
            },
        },
    )],
    ..dgm("T-INHRED1", &[Color::Green], 2, 1000)
};

// An over-reducer (−5 on a cost-3 link) — proves the §1-3-9 floor at 0.
static HOST_RED5: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLink,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReduceLinkCost(5),
                }))
            },
        },
    )],
    ..dgm("T-HOSTRED5", &[Color::Green], 4, 4000)
};

// The optional "you may" shape: a yes/no gate inside the window (replay/pause coverage).
static HOST_GATED: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLink,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.pick_yesno()? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReduceLinkCost(1),
                }))
            },
        },
    )],
    ..dgm("T-HOSTGATE", &[Color::Green], 4, 4000)
};

// A Tamer whose [Main] links the controller's hand card 0 onto iid 5 with a fixed discount of 1
// (the `crate::OpData::LinkCard` remainder-cost path).
static LINKER: CardDef = CardDef {
    number: "T-LINKER",
    name: "T-LINKER",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::LinkCard {
                        host: ctx.game.test_reference(5),
                        source: crate::LinkCardSourceData::Hand(0),
                        discount: 1,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// The `Action::Link` pay site: the host's printed `WouldLink` box reduces cost 3 → 2, and its
// [Once Per Turn] holds across a second link the same turn. Revert the `poll_would_link` call in
// `Sim::link` → both links pay 3 and this fails.
#[test]
fn b1_action_link_reduced_by_host_box_with_opt() {
    let reg = Registry::new(vec![&LINK3, &HOST_RED1]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-HOSTRED1"]));
    g.players[0].hand = vec!["T-LINK3".into(), "T-LINK3".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 5,
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 8, "paid 3 − 1 = 2");
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 5,
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().memory,
        5,
        "OPT spent — the 2nd link pays the full 3"
    );
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host");
    assert_eq!(host.links.len(), 2, "both links attached");
}

// The Tapmon shape: the SAME window fires from an INHERITED box (the host's buried
// digivolution card), via `collect_responders`' subject-keyed full-stack scan.
#[test]
fn b1_inherited_would_link_box_reduces() {
    let reg = Registry::new(vec![&LINK3, &INH_RED1, &FILL]);
    let mut g = main_game();
    g.players[0]
        .battle
        .push(on_field(5, &["T-INHRED1", "T-FILL"]));
    g.players[0].hand = vec!["T-LINK3".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 5,
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 8, "the inherited box reduced 3 → 2");
}

// §1-3-9: the summed reduction floors the cost at 0 — never a memory GAIN.
#[test]
fn b1_reduction_floors_at_zero() {
    let reg = Registry::new(vec![&LINK3, &HOST_RED5]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-HOSTRED5"]));
    g.players[0].hand = vec!["T-LINK3".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 5,
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().memory, 10, "cost 3 − 5 floors at 0 (§1-3-9)");
}

// The `crate::OpData::LinkCard` remainder-cost path also opens the window: the op's fixed discount (1) and
// the window's reduction (1) SUM against the cost (3) → pays 1. Revert the `poll_would_link` call
// in `link_card_op` → pays 2 and this fails.
#[test]
fn b1_op_link_card_remainder_cost_polls_window() {
    let reg = Registry::new(vec![&LINK3, &HOST_RED1, &LINKER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-LINKER"]));
    g.players[0].battle.push(on_field(5, &["T-HOSTRED1"]));
    g.players[0].hand = vec!["T-LINK3".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.memory, 9, "paid 3 − 1 (discount) − 1 (window) = 1");
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host");
    assert_eq!(host.links, vec!["T-LINK3".to_string()], "linked by the op");
}

// The optional "you may" pauses inside the window (replay model): yes → reduced, no → full cost.
#[test]
fn b1_gated_window_yes_no() {
    let reg = Registry::new(vec![&LINK3, &HOST_GATED]);
    for (answer, expect_memory) in [(true, 8), (false, 7)] {
        let mut g = main_game();
        g.players[0].battle.push(on_field(5, &["T-HOSTGATE"]));
        g.players[0].hand = vec!["T-LINK3".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 5,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the 'you may' gate pauses");
        assert_eq!(e.resume(Answer::Bool(answer)), StepResult::Idle);
        assert_eq!(e.committed().memory, expect_memory);
    }
}

// HOST-keyed: a `WouldLink` box on a DIFFERENT Digimon than the link target never fires.
#[test]
fn b1_window_is_host_keyed() {
    let reg = Registry::new(vec![&LINK3, &HOST_RED1, &FILL]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(5, &["T-FILL"])); // the target: no box
    g.players[0].battle.push(on_field(6, &["T-HOSTRED1"])); // bystander WITH the box
    g.players[0].hand = vec!["T-LINK3".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 5,
        }),
        StepResult::Idle
    );
    assert_eq!(
        e.committed().memory,
        7,
        "full cost 3 — the bystander's box never fired"
    );
}

// ═══════════════════════════ B2: `WouldBeUsed` board pool ═══════════════════════════
//
// BT25-049 Armalizamon / BT25-090 Tomoro Tenma: "[Your Turn][Once Per Turn] When you would use an
// Option card …, by [paying X], reduce the cost by N" — a BATTLE-AREA responder (the use-window
// mirror of the M6 `WouldBePlayed` board pool).

// A green Option, use cost 5, no-op [Main] (also satisfies the §4-22 colour requirement source).
static OPT5: CardDef = CardDef {
    number: "T-OPT5",
    name: "T-OPT5",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(5),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |_| Ok(crate::OutcomeData::Nothing),
    })],
    ..CardDef::EMPTY
};

// A green Option with its OWN `WouldBeUsed@Hand` box (the BT12-102 shape): reduce by 1.
static OPT5_SELF: CardDef = CardDef {
    number: "T-OPT5S",
    name: "T-OPT5S",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(5),
    effects: &[
        Effect::hand(
            HandTiming::WouldBeUsed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![],
                        replace: crate::ReplaceData::ReduceUseCost(1),
                    }))
                },
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        }),
    ],
    ..CardDef::EMPTY
};

// A green Tamer with the NEW board `WouldBeUsed@Top` box ([Once Per Turn], own-side-scoped like a
// real card): reduce the use cost by 2.
static USE_TAMER: CardDef = CardDef {
    number: "T-USETAMER",
    name: "T-USETAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::WouldBeUsed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                // Own-side scope: only the carrying player's own use.
                if let crate::LiveEvent::WouldBeUsed { player, .. } = &ctx.event
                    && *player != ctx.controller
                {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReduceUseCost(2),
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

// The board pool: the Tamer's box reduces a use (5 → 3), and its OPT holds for a second use the
// same turn. Revert the `collect_responders` pool in `poll_would_be_used` → both pay 5.
#[test]
fn b2_board_responder_reduces_use_cost_with_opt() {
    let reg = Registry::new(vec![&OPT5, &USE_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-USETAMER"]));
    g.players[0].hand = vec!["T-OPT5".into(), "T-OPT5".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    assert_eq!(e.committed().memory, 7, "paid 5 − 2 = 3");
    let r = e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    assert_eq!(
        e.committed().memory,
        2,
        "OPT spent — the 2nd use pays the full 5"
    );
}

// Regression: the used card's OWN `WouldBeUsed@Hand` box (BT12-102) keeps working exactly as
// before — and SUMS with the new board pool (§16-10): 5 − 2 (board) − 1 (self) = 2.
#[test]
fn b2_self_hand_box_still_works_and_sums_with_board_pool() {
    static GREEN: CardDef = dgm("T-GREEN", &[Color::Green], 3, 3000);
    // Self box alone (a plain green Digimon covers the §4-22 colour requirement).
    let reg = Registry::new(vec![&OPT5_SELF, &GREEN]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-GREEN"])); // no board responder
    g.players[0].hand = vec!["T-OPT5S".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    assert_eq!(e.committed().memory, 6, "paid 5 − 1 (self hand box) = 4");

    // Self box + board pool sum.
    let reg = Registry::new(vec![&OPT5_SELF, &USE_TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-USETAMER"]));
    g.players[0].hand = vec!["T-OPT5S".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    assert_eq!(e.committed().memory, 8, "paid 5 − 2 (board) − 1 (self) = 2");
}

// ═══════════════════ B3: `ActiveAt::Link` would-leave boxes ═══════════════════
//
// BT25-101 Divine Arms Version Ω: "[Link Effect] [All Turns] When this [Vulcanusmon] would leave
// the battle area, by trashing 1 of its link cards, it doesn't leave."

// The protective link card: a `WouldLeave@Link` prevent, cost = trash 1 of the host's link cards.
static LINK_PROT: CardDef = CardDef {
    number: "T-LPROT",
    name: "T-LPROT",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    link: Some(LinkReq {
        min_level: None,
        traits: &[],
        name: None,
        cost: 0,
        name_exact: None,
        in_text: None,
    }),
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Link,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::TrashLinks {
                        iid: me,
                        amount: LinkTrashAmount::Exact(1),
                        picked: false,
                    }],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A `WouldLeaveSelf@Link` OBSERVER (run-ops-don't-prevent): draw 1 as the host leaves.
static LINK_OBS: CardDef = CardDef {
    number: "T-LOBS",
    name: "T-LOBS",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::WouldLeaveSelf,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Link,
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
    ..CardDef::EMPTY
};

// A p1 Tamer whose [Main] deletes iid 5.
static KILLER: CardDef = CardDef {
    number: "T-KILLER",
    name: "T-KILLER",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(5),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A p1 Tamer whose [Main] bounces iid 5 to its owner's hand.
static BOUNCER: CardDef = CardDef {
    number: "T-BOUNCER",
    name: "T-BOUNCER",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(5),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// p1 (the acting Tamer's side) is the turn player; the victim iid 5 is p0's, carrying
// `host_links` as attached link cards.
fn b3_game(actor: &str, host_links: &[&str]) -> Game {
    let mut g = main_game();
    g.memory = -10; // on p1's side — p1 acts
    g.turn = 1;
    g.players[1].battle.push(on_field(1, &[actor]));
    let mut host = on_field(5, &["T-FILL"]);
    host.links = host_links
        .iter()
        .map(|c| c.to_string())
        .map(Into::into)
        .collect();
    g.players[0].battle.push(host);
    g
}

// The DELETION prevent poll reaches the leaving instance's `ActiveAt::Link` box through
// `collect_responders`' standard link scan: the deletion is prevented by trashing the link card.
// (A regression pin on the shared scan — B3's prevent half.)
#[test]
fn b3_link_box_prevents_deletion_by_trashing_itself() {
    let reg = Registry::new(vec![&FILL, &LINK_PROT, &KILLER]);
    let g = b3_game("T-KILLER", &["T-LPROT"]);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host survived");
    assert!(
        host.links.is_empty(),
        "the link card was trashed as the cost"
    );
    assert!(
        c.players[0]
            .trash
            .iter()
            .any(|card| card.number() == &"T-LPROT".to_string()),
        "the trashed link card reached the trash"
    );
}

// The same box prevents a NON-deletion leave (bounce to hand) — "would leave the battle area".
#[test]
fn b3_link_box_prevents_bounce_leave() {
    let reg = Registry::new(vec![&FILL, &LINK_PROT, &BOUNCER]);
    let g = b3_game("T-BOUNCER", &["T-LPROT"]);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 5),
        "the bounce was prevented — the host stays"
    );
    assert!(c.players[0].hand.is_empty(), "nothing bounced to the hand");
}

// HOST-keyed: a protective link on a DIFFERENT Digimon never prevents this one's deletion.
#[test]
fn b3_other_instances_link_box_does_not_fire() {
    let reg = Registry::new(vec![&FILL, &LINK_PROT, &KILLER]);
    let mut g = b3_game("T-KILLER", &[]); // the victim has NO link
    let mut bystander = on_field(6, &["T-FILL"]);
    bystander.links = vec!["T-LPROT".into()];
    g.players[0].battle.push(bystander);
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 5),
        "iid 5 was deleted — the bystander's link box never fired"
    );
    let bystander = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 6)
        .expect("bystander");
    assert_eq!(
        bystander.links,
        vec!["T-LPROT".to_string()],
        "its link is untouched"
    );
}

// The `WouldLeaveSelf@Link` OBSERVER symmetry: the box's ops run (draw 1) and the leave still
// proceeds. Revert the B3 links scan in `poll_would_leave_observers` → no draw, this fails.
#[test]
fn b3_would_leave_self_link_observer_runs_ops_without_preventing() {
    let reg = Registry::new(vec![&FILL, &LINK_OBS, &KILLER]);
    let mut g = b3_game("T-KILLER", &["T-LOBS"]);
    g.players[0].deck = vec!["T-FILL".into(); 3];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 5),
        "an observer never prevents — the host left"
    );
    assert_eq!(c.players[0].hand.len(), 1, "the observer's Draw 1 ran");
    assert_eq!(c.players[0].deck.len(), 2);
}

// ═════════════════ B4: turn-player `{Security}[End of Your Turn]` sweep ═════════════════
//
// BT25-039 Sirenmon: "{Security} [End of Your Turn] You may play 1 [Ceresmon] from your hand with
// the cost reduced by 7 …" — the TURN-player mirror of the BT20 G-A EoOppT security sweep.

// A `{Security}[End of Your Turn]` box: its owner draws 1 (slot-read, arbitrary-ops shape).
static SEC_EOT: CardDef = CardDef {
    number: "T-SECEOT",
    name: "T-SECEOT",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some((owner, _)) = ctx.security_slot() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: owner,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// The BT20 G-A shape: `{Security}[End of Opponent's Turn]`, owner draws 1.
static SEC_EOOT: CardDef = CardDef {
    number: "T-SECEOOT",
    name: "T-SECEOOT",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    effects: &[Effect::new(
        When::EndOfOpponentTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some((owner, _)) = ctx.security_slot() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: owner,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn b4_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = 3;
    g.next_iid = 30;
    g.players[0].deck = vec!["T-FILL".into(); 5];
    g.players[1].deck = vec!["T-FILL".into(); 5];
    g
}

// A face-up security effect follows its owner's printed turn timing.
#[test]
fn b4_turn_player_security_eot_box_fires_at_own_turn_end() {
    let reg = Registry::new(vec![&SEC_EOT, &FILL]);
    let mut g = b4_game();
    g.players[0].security = vec![SecCard::up("T-SECEOT".into())];
    g.players[1].security = vec![SecCard::up("T-SECEOT".into())];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass); // p0's turn ends → p1's turn starts (p1 turn-draws 1)
    assert_eq!(drain(&mut e, r, false), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].deck.len(),
        4,
        "p0's box drew 1 at p0's own turn end (no turn draw for p0)"
    );
    assert_eq!(
        c.players[1].deck.len(),
        4,
        "p1 only turn-drew — p1's [End of Your Turn] security box did NOT fire on p0's turn end"
    );
    assert_eq!(
        c.players[0].security.len(),
        1,
        "the box card stays in security"
    );
}

// Regression (BT20 G-A through the parameterised sweep): the NON-turn player's
// `[End of Opponent's Turn]` box still fires, and the turn player's own EoOppT box does not.
#[test]
fn b4_non_turn_player_eoopp_security_box_still_fires() {
    let reg = Registry::new(vec![&SEC_EOOT, &FILL]);
    let mut g = b4_game();
    g.players[0].security = vec![SecCard::up("T-SECEOOT".into())];
    g.players[1].security = vec![SecCard::up("T-SECEOOT".into())];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    assert_eq!(drain(&mut e, r, false), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[1].deck.len(),
        3,
        "p1 turn-drew 1 AND its EoOppT security box drew 1"
    );
    assert_eq!(
        c.players[0].deck.len(),
        5,
        "p0's EoOppT box did NOT fire at p0's own turn end"
    );
}

// ═════════════════ B5: `crate::OpData::PlaceThisSecurityCardUnder` ═════════════════
//
// BT25-039 Sirenmon: "If this effect played, you may place this card as the played Digimon's
// bottom digivolution card." — security slot → host stack BOTTOM (§4-4-2, NOT a digivolution).

// A p0 Tamer whose [Main] places security slot (0,0) under iid 5.
static SEC_PLACER: CardDef = CardDef {
    number: "T-SECPLACER",
    name: "T-SECPLACER",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(card) = ctx.fixture_security_card(0, 0) else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisSecurityCardUnder {
                        card,
                        host: ctx.game.test_reference(5),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A field reactor: `[When a card is removed from a security stack]` → draw 1 (proves §13-1-6).
static SEC_WATCHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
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
    ..dgm("T-SECWATCH", &[Color::Yellow], 4, 4000)
};

// A host with a `WhenUnderPlaced` self-trigger → draw 1 (proves the single under-add choke fired,
// and that NO `[When Digivolving]` path was taken — the host's top never changed).
static UNDER_HOST: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenUnderPlaced,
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
    ..dgm("T-UNDERHOST", &[Color::Yellow], 4, 4000)
};

fn b5_game(host_card: &str) -> Game {
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-SECPLACER"]));
    g.players[0].battle.push(on_field(5, &[host_card]));
    g.players[0].security = vec![SecCard::down("T-FILL".into())];
    g.players[0].deck = vec!["T-FILL".into(); 5];
    g
}

// The op: the security slot is removed (§13-1-6 fires `WhenSecurityRemoved`), the card lands at
// the host's stack BOTTOM (§4-4-2), and the under-add choke fires the host's `WhenUnderPlaced`.
#[test]
fn b5_places_security_card_at_host_stack_bottom() {
    let reg = Registry::new(vec![&FILL, &SEC_PLACER, &UNDER_HOST, &SEC_WATCHER]);
    let mut g = b5_game("T-UNDERHOST");
    g.players[0].battle.push(on_field(6, &["T-SECWATCH"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].security.is_empty(),
        "the security slot was removed"
    );
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host");
    assert_eq!(
        host.stack(),
        vec!["T-FILL".to_string(), "T-UNDERHOST".to_string()],
        "the card landed at the BOTTOM (index 0), the host's top unchanged"
    );
    // Two draws: the §13-1-6 `WhenSecurityRemoved` watcher + the host's `WhenUnderPlaced`.
    assert_eq!(
        c.players[0].deck.len(),
        3,
        "both triggers fired exactly once"
    );
}

// Fail-closed: a Tamer host / an unknown host / an out-of-range slot are all no-ops — the
// security card stays put.
#[test]
fn b5_invalid_host_or_slot_is_a_no_op() {
    // Tamer host (iid 5 IS a Tamer here).
    static TAMER5: CardDef = CardDef {
        number: "T-TAMER5",
        name: "T-TAMER5",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&FILL, &SEC_PLACER, &TAMER5]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-SECPLACER"]));
    g.players[0].battle.push(on_field(5, &["T-TAMER5"]));
    g.players[0].security = vec![SecCard::down("T-FILL".into())];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.players[0].security.len(),
        1,
        "Tamer host → no-op, the slot stays"
    );
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("tamer");
    assert_eq!(host.stack.len(), 1, "nothing placed under the Tamer");

    // Unknown host iid (5 doesn't exist).
    let reg = Registry::new(vec![&FILL, &SEC_PLACER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-SECPLACER"]));
    g.players[0].security = vec![SecCard::down("T-FILL".into())];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    assert_eq!(
        e.committed().players[0].security.len(),
        1,
        "unknown host → no-op"
    );

    // Out-of-range slot (empty security).
    let reg = Registry::new(vec![&FILL, &SEC_PLACER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-SECPLACER"]));
    g.players[0].battle.push(on_field(5, &["T-FILL"]));
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(drain(&mut e, r, true), StepResult::Idle);
    let c = e.committed();
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host");
    assert_eq!(host.stack.len(), 1, "empty security → no-op");
}

// End-to-end B4+B5 (the Sirenmon shape): a `{Security}[End of Your Turn]` box that places ITSELF
// under a field Digimon via its own `Ctx::security_slot`.
static SEC_SELF_PLACE: CardDef = CardDef {
    number: "T-SECSELF",
    name: "T-SECSELF",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(card) = ctx.security_effect_card() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisSecurityCardUnder {
                        card,
                        host: ctx.game.test_reference(5),
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn b5_security_eot_box_places_itself_under_host() {
    let reg = Registry::new(vec![&SEC_SELF_PLACE, &FILL]);
    let mut g = b4_game();
    g.players[0].battle.push(on_field(5, &["T-FILL"]));
    g.players[0].security = vec![SecCard::up("T-SECSELF".into())];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Pass);
    assert_eq!(drain(&mut e, r, false), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].security.is_empty(),
        "the card left security at p0's turn end"
    );
    let host = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 5)
        .expect("host");
    assert_eq!(
        host.stack(),
        vec!["T-SECSELF".to_string(), "T-FILL".to_string()],
        "it became the host's BOTTOM digivolution card"
    );
}
