//! WHERE a deletion-fired box is printed, across all three channels that tell the player: the
//! `ClientEvent::EffectActivated` log line for every path `Sim::enqueue_deletion_triggers`
//! enqueues, the §15-4-3 picker row that chooses which box resolves first, and the prompt of any
//! question the box then asks. Plus §4-3-5's link relation, which all three must not call a
//! digivolution source.
//!
//! Five enqueue paths reach `run_effect` with `iid: None` (the acting instance is gone): the
//! deleted stack's printed `[On Deletion]` boxes (top and inherited), an ABSORBED under-card's
//! top box (Q1942), an `installed` grant, a `[Link Effect]` on one of the host's link cards
//! (Q5648), and a board grant. They share one `Event::Deleted`, so the actor face comes from the
//! event rather than from the (dead) instance — and only the board-grant path had a test.
//!
//! §4-3-5 is the reason `link` exists as its own flag: "A Digimon gains the link effects on its
//! link card", where a link card is plugged in SIDEWAYS and is never placed under the Digimon —
//! unlike §4-3-3's inherited effects, which come "of the digivolution cards placed under it".
//! Reporting a `[Link Effect]` as inherited names the wrong zone AND sends the UI to the link
//! card's (empty) inherited box for the text.

use crate::sim::Sim;
use crate::*;

const fn dgm(number: &'static str, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    }
}

/// The op every test box produces: one draw, so the box is observably non-empty (`run_effect`
/// only logs an activation that produced ops) without needing a target.
fn draw_one(ctx: &crate::ActivationCtx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

const fn on_deletion(active_at: ActiveAt) -> Effect {
    Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::test_from_active_at(active_at),
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_one(ctx),
        },
    )
}

/// The attacker: enough DP to delete any defender below without dying itself.
static FOE: CardDef = dgm("T7-FOE", 12000);
/// A plain top card for a stack whose `[On Deletion]` lives somewhere else.
static TOP: CardDef = dgm("T7-TOP", 1000);
/// A digivolution card carrying an INHERITED `[On Deletion]` (§4-3-3 / §15-3-1).
static UNDER: CardDef = CardDef {
    effects: &[on_deletion(ActiveAt::Inherited)],
    ..dgm("T7-UND", 1000)
};
/// A LINK card carrying a `[Link Effect][On Deletion]` — the BT24-036/057/071 shape (§4-3-5).
static LINK: CardDef = CardDef {
    effects: &[on_deletion(ActiveAt::Link)],
    ..dgm("T7-LNK", 1000)
};
/// A grant-only `[On Deletion]` body, installed onto the recipient (the ST14-07 shape).
static DONOR: CardDef = CardDef {
    effects: &[on_deletion(ActiveAt::Granted)],
    ..dgm("T7-DON", 1000)
};
/// The BT12-072 Chaosdramon (X) shape: a top card that gains the TOP boxes of the under-cards
/// whose names contain the needle (Q1942).
static ABSORBER: CardDef = CardDef {
    effect_acquisitions: &[EffectAcquisition {
        turn: TurnScope::Unmarked,
        subset: EffectSubset::Upper,
        active_at: ActiveAt::Top,
        donors: EffectDonors::Names(AbsorbedNames::Contains(&["T7-ABS"])),
    }],
    ..dgm("T7-CAR", 1000)
};
/// The absorbed under-card: its own printed TOP box is what the carrier gains.
static ABSORBED: CardDef = CardDef {
    effects: &[on_deletion(ActiveAt::Top)],
    ..dgm("T7-ABS", 1000)
};
/// The F7 control: an OFF-FIELD trash responder listening to ANY deletion. It also arrives at
/// `run_effect` with `iid: None`, but the deleted card is somebody else's — it must keep naming
/// its own card.
static WATCHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Trash,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_one(ctx),
        },
    )],
    ..dgm("T7-WCH", 1000)
};

fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
}

/// The board every driver below attacks on: player 1's 12000-DP attacker against player 0's
/// instance 1, plus the decks and security both sides draw from while it resolves.
fn stage_lethal_attack(g: &mut Game) {
    stage_lethal_attack_by(g, "T7-FOE");
}

/// [`stage_lethal_attack`] with a named attacker — the cause tests below need one that ASKS
/// something when it is about to leave, so a pause unwinds through the link box's frame.
fn stage_lethal_attack_by(g: &mut Game, attacker: &str) {
    g.turn = 1;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = -3; // the turn player's side (§6-1-4: turn 1 keeps acting while memory < 0)
    g.next_iid = 50;
    // §11-2-2: a Digimon may only be attacked while SUSPENDED.
    if let Some(target) = g.players[0].battle.first_mut() {
        target.suspended = true;
    }
    g.players[1].battle.push(inst(10, &[attacker]));
    g.players[0].deck = vec!["T7-TOP".into(); 5];
    g.players[1].deck = vec!["T7-TOP".into(); 5];
    g.players[0].security = vec!["T7-TOP".into(); 3];
    g.players[1].security = vec!["T7-TOP".into(); 3];
}

/// Declare the fixture attack.
fn declare_lethal_attack(e: &mut Engine) -> StepResult {
    e.act(Action::Attack {
        attacker: 10,
        target: crate::AttackTargetData::Digimon(1),
    })
}

/// Delete player 0's instance 1 by having player 1's 12000-DP attacker run it over, then hand
/// back every logged `EffectActivated`.
fn events_after_lethal_attack(mut g: Game, reg: &Registry) -> Vec<ClientEvent> {
    stage_lethal_attack(&mut g);
    let mut e = Engine::new(g, reg);
    let mut r = declare_lethal_attack(&mut e);
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        r = match kind {
            // Default queue order: let every pending resolve, asking each gate.
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    assert_eq!(r, StepResult::Idle, "the attack resolved");
    assert!(
        !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
        "the defender was deleted (the fixture, not the assertion under test)"
    );
    e.events().to_vec()
}

/// The one assertion every path shares: the line names the DELETED card as the actor, and the
/// card the box is printed on as its provenance — with `link` saying which relation that is.
#[track_caller]
fn assert_attributed(
    events: &[ClientEvent],
    actor: &str,
    from: Option<&str>,
    granted: bool,
    link: bool,
) {
    assert!(
        events.iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated { source, inherited_from, granted: g, link: l, .. }
                if source.card.as_deref() == Some(actor)
                    && inherited_from.as_ref().and_then(|f| f.card.as_deref()) == from
                    && *g == granted
                    && *l == link
        )),
        "expected actor {actor:?} / from {from:?} / granted {granted} / link {link}: {events:#?}"
    );
}

#[test]
fn a_printed_inherited_on_deletion_names_the_deleted_top_and_its_under_card() {
    let reg = Registry::new(vec![&FOE, &TOP, &UNDER]);
    let mut g = Game::new();
    g.players[0].battle.push(inst(1, &["T7-UND", "T7-TOP"]));
    let events = events_after_lethal_attack(g, &reg);
    assert_attributed(&events, "T7-TOP", Some("T7-UND"), false, false);
}

#[test]
fn an_absorbed_top_box_names_the_deleted_carrier_and_the_absorbed_card() {
    let reg = Registry::new(vec![&FOE, &ABSORBER, &ABSORBED]);
    let mut g = Game::new();
    g.players[0].battle.push(inst(1, &["T7-ABS", "T7-CAR"]));
    let events = events_after_lethal_attack(g, &reg);
    assert_attributed(&events, "T7-CAR", Some("T7-ABS"), false, false);
}

#[test]
fn an_installed_granted_on_deletion_names_the_deleted_recipient_and_credits_the_donor() {
    let reg = Registry::new(vec![&FOE, &TOP, &DONOR]);
    let mut g = Game::new();
    let mut host = inst(1, &["T7-TOP"]);
    host.installed.push(Installed {
        display_origin: None,
        id: 0,
        source: "T7-DON".into(),
        effect_idx: 0,
        expires: crate::DurationData::UntilNextTurn,
        granter: Some(0),
        granted_source: None,
    });
    g.players[0].battle.push(host);
    let events = events_after_lethal_attack(g, &reg);
    assert_attributed(&events, "T7-TOP", Some("T7-DON"), true, false);
}

/// §4-3-5, the F4 regression: the link card is NOT a digivolution source, so the line must carry
/// `link: true`. Revert proof: drop the `link` argument's `ActiveAt::Link` test in `run_effect`
/// (hardcode `false`) and this goes red while the inherited test above stays green — which is
/// exactly the state that shipped "digivolution source: <link card>" to the log.
#[test]
fn a_link_effect_on_deletion_is_flagged_as_a_link_not_a_digivolution_source() {
    let reg = Registry::new(vec![&FOE, &TOP, &LINK]);
    let mut g = Game::new();
    let mut host = inst(1, &["T7-TOP"]);
    host.links = vec!["T7-LNK".into()];
    g.players[0].battle.push(host);
    let events = events_after_lethal_attack(g, &reg);
    assert_attributed(&events, "T7-TOP", Some("T7-LNK"), false, true);
}

/// The F7 control: an off-field responder reacting to SOMEBODY ELSE's deletion also arrives with
/// `iid: None`, and the event's deleted card is not its face. No production path enqueues this
/// today — which is exactly why the actor fallback could key on the event's shape and stay
/// green — so the pending is staged directly, the way the anchor tests stage one.
///
/// Revert proof: widen the fallback back to "any `iid: None` pending on an `Event::Deleted`"
/// (drop the `own_deletion &&` guard) and this goes red — the watcher's line starts claiming the
/// dead Digimon acted, and credits the watcher as its digivolution source.
#[test]
fn an_off_field_deletion_watcher_still_names_its_own_card() {
    let reg = Registry::new(vec![&TOP, &WATCHER]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.players[0].trash = vec!["T7-WCH".into()];
    g.players[0].deck = vec!["T7-TOP".into(); 3];
    g.pending.push(PendingEffect {
        display_grant: None,
        processing: None,
        prior_position: None,
        origin: None,
        sequence: 0,
        iid: None,
        source: "T7-WCH".into(),
        effect_idx: 0,
        controller: 0,
        event: crate::LiveEvent::Deleted {
            members: vec![crate::DeletionData {
                battle_opponent: None,
                iid: 1,
                top: "T7-TOP".into(),
                owner: 0,
                cause: Cause::Effect,
                had_digivolution: false,
                digivolution_cards: Vec::new(),

                facts: None,
                by: None,
            }],
        },
        generation: 1,
        owned_scan: false,
        added_timing: None,
        granter: None,
        granted_source: None,
        anchor: Some(ZoneAnchor::Trash { owner: 0, ix: 0 }),
        kind: PendingKind::Effect,
    });
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.settle().expect("the staged pending resolves");
    let events = sim.take_events();
    drop(sim);
    assert_eq!(
        g.players[0].hand.len(),
        1,
        "the staged pending actually ran (the fixture, not the assertion under test)"
    );
    assert_attributed(&events, "T7-WCH", None, false, false);
}

// ── the §15-4-3 picker and the decision prompt read the same relation ──
//
// The log line above resolves the deleted face off `Event::Deleted`, so it was already right.
// The other two channels a player reads — the picker row that CHOOSES which `[On Deletion]`
// resolves first, and the prompt of any question that box then asks — derive the relation from
// the live board instead, and the board no longer holds the host. Both reported "printed on the
// acting card itself", which sends the UI to the wrong text box: for a link card, its (empty)
// inherited box; for a digivolution source, its printed box.

/// A yes/no asked from inside the box, so the pause carries the prompt under test.
fn ask_then_draw(ctx: &crate::ActivationCtx) -> RunResult {
    static ASK: PromptRef = PromptRef::new("Draw?", "引く？", "抽卡？", "抽卡？");
    if !ctx.pick_yesno_prompt(&ASK)? {
        return Ok(crate::OutcomeData::Nothing);
    }
    draw_one(ctx)
}

const fn asking_on_deletion(active_at: ActiveAt) -> Effect {
    Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::test_from_active_at(active_at),
            uses_per_turn: 0,
            condition: None,
            run: |ctx| ask_then_draw(ctx),
        },
    )
}

/// A link card whose `[Link Effect][On Deletion]` asks something (BT24-036/057/071 all do).
static LINK_ASKS: CardDef = CardDef {
    effects: &[asking_on_deletion(ActiveAt::Link)],
    ..dgm("T7-LKA", 1000)
};
/// A digivolution card whose INHERITED `[On Deletion]` asks something.
static UNDER_ASKS: CardDef = CardDef {
    effects: &[asking_on_deletion(ActiveAt::Inherited)],
    ..dgm("T7-UNA", 1000)
};
/// A top card with its OWN `[On Deletion]`: the second, distinguishable row that makes the
/// §15-4-3 picker open at all.
static TOP_DEL: CardDef = CardDef {
    effects: &[on_deletion(ActiveAt::Top)],
    ..dgm("T7-TPD", 1000)
};

/// Drive the fixture attack until a decision satisfies `want`, then hand THAT decision back.
/// Everything before it is answered with the emptiest legal reply, so the walk keeps moving
/// without the answers deciding anything the assertions read.
fn decision_after_lethal_attack(
    g: Game,
    reg: &Registry,
    want: impl Fn(&Decision) -> bool,
) -> Decision {
    decision_after_lethal_attack_by(g, reg, "T7-FOE", want)
}

/// [`decision_after_lethal_attack`] with a named attacker (see [`stage_lethal_attack_by`]).
fn decision_after_lethal_attack_by(
    mut g: Game,
    reg: &Registry,
    attacker: &str,
    want: impl Fn(&Decision) -> bool,
) -> Decision {
    stage_lethal_attack_by(&mut g, attacker);
    let mut e = Engine::new(g, reg);
    let mut r = declare_lethal_attack(&mut e);
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let d = e.decision().expect("decision").clone();
        if want(&d) {
            return d;
        }
        r = e.answer_choice(match d.kind.selection_kind().clone() {
            DecisionKind::ChooseReaction { .. } => Answer::Number(0),
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
            _ => Answer::Iids(vec![]),
        });
    }
    panic!("no decision matched: {r:?}");
}

/// The §15-4-3 picker's rows.
fn picker_options_after_lethal_attack(g: Game, reg: &Registry) -> Vec<PendingEffectView> {
    let d = decision_after_lethal_attack(g, reg, |d| {
        matches!(d.kind, DecisionKind::ChoosePendingEffect { .. })
    });
    match d.kind.selection_kind().clone() {
        DecisionKind::ChoosePendingEffect { options } => options,
        other => panic!("the predicate matched, the destructure did not: {other:?}"),
    }
}

/// The first prompt carrying a card-authored [`PromptText`] — i.e. a question the BOX asked,
/// not an engine-system one.
fn prompt_after_lethal_attack(g: Game, reg: &Registry) -> DecisionPrompt {
    decision_after_lethal_attack(g, reg, |d| d.prompt.label.is_some()).prompt
}

/// §4-3-5 / Q5648. Revert proof: put `pending_effect_view`'s provenance back on the
/// face-vs-source comparison (`top.is_some() && top.as_deref() != Some(pe.source.as_str())`)
/// and this goes red — the row loses `inherited_from` entirely, so the UI falls back to
/// timing-cropping the LINK card's printed text and shows the card's other same-timing box
/// alongside the one actually waiting (BT24-036 prints ITS own `[On Deletion]` too).
#[test]
fn a_link_effect_picker_row_names_the_link_card_it_is_printed_on() {
    let reg = Registry::new(vec![&FOE, &TOP_DEL, &LINK]);
    let mut g = Game::new();
    let mut host = inst(1, &["T7-TPD"]);
    host.links = vec!["T7-LNK".into()];
    g.players[0].battle.push(host);
    let options = picker_options_after_lethal_attack(g, &reg);
    let row = options
        .iter()
        .find(|o| o.link)
        .expect("the link row is listed");
    assert_eq!(row.inherited_from.as_deref(), Some("T7-LNK"));
    let printed = options
        .iter()
        .find(|o| !o.link)
        .expect("the host's own printed row is listed");
    assert_eq!(printed.inherited_from, None, "a top box is nobody else's");
}

/// The same hole on the §15-3-1 side: an inherited `[On Deletion]` row must name the
/// digivolution card, or the UI quotes the acting face's printed box instead of the under-card's
/// inherited one.
#[test]
fn an_inherited_picker_row_names_the_digivolution_card_it_is_printed_on() {
    let reg = Registry::new(vec![&FOE, &TOP_DEL, &UNDER]);
    let mut g = Game::new();
    g.players[0].battle.push(inst(1, &["T7-UND", "T7-TPD"]));
    let options = picker_options_after_lethal_attack(g, &reg);
    let row = options
        .iter()
        .find(|o| o.inherited_from.is_some())
        .expect("the inherited row is listed");
    assert_eq!(row.inherited_from.as_deref(), Some("T7-UND"));
    assert!(!row.link, "a digivolution source is not a link card");
}

/// The question a dead host's `[Link Effect]` asks must still say where it came from — the modal
/// quotes `inherited_from` + `link` and has nothing else to go on. Revert proof: drop
/// `printed_on`'s `off_field` arm (back to `iid.and_then(…)`) and both this and the inherited
/// twin below go red with `inherited_from: None`.
#[test]
fn a_link_effects_own_question_names_the_link_card() {
    let reg = Registry::new(vec![&FOE, &TOP, &LINK_ASKS]);
    let mut g = Game::new();
    let mut host = inst(1, &["T7-TOP"]);
    host.links = vec!["T7-LKA".into()];
    g.players[0].battle.push(host);
    let prompt = prompt_after_lethal_attack(g, &reg);
    assert_eq!(prompt.inherited_from.as_deref(), Some("T7-LKA"));
    assert!(prompt.link);
}

#[test]
fn an_inherited_boxs_own_question_names_the_digivolution_card() {
    let reg = Registry::new(vec![&FOE, &TOP, &UNDER_ASKS]);
    let mut g = Game::new();
    g.players[0].battle.push(inst(1, &["T7-UNA", "T7-TOP"]));
    let prompt = prompt_after_lethal_attack(g, &reg);
    assert_eq!(prompt.inherited_from.as_deref(), Some("T7-UNA"));
    assert!(!prompt.link);
}

// ── the fourth channel: `cause_*`, the "why am I being asked this" on someone ELSE's prompt ──
//
// The three above all describe the box the CHOOSER's own side is resolving. `cause_*` is the
// other direction: a decision raised INSIDE a foreign effect's frame, where the question is
// "what is being done to me". It carries its own `cause_granted` / `cause_inherited` pair, and
// neither is true of a `[Link Effect]` — so a link box's cause fell through to "crop the cause
// card's printed effect by timing", which on BT24-036/057 (an `[On Deletion]` in the printed
// box AND in the link box) hands the player the other effect.

/// The gate that makes a pause carry a `cause`: asked of the ATTACKER's controller while the
/// link box (the defender's) is mid-resolution.
static LEAVE_GATE: PromptRef = PromptRef::new("stop it?", "止める？", "阻止？", "阻止？");

/// The attacker of every cause test: 12000 DP (so the fixture attack still kills), plus a
/// `When::WouldBeDeleted` gate and a `When::WouldLeaveBoard` one — the two prevent polls that
/// pause on the two op paths below (`Op::Delete` and `Op::ReturnToHand`).
static GUARDED_FOE: CardDef = CardDef {
    effects: &[
        Effect::new(
            When::WouldBeDeleted,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if ctx.pick_yesno_prompt(&LEAVE_GATE)? {
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![],
                            replace: crate::ReplaceData::PreventLeave,
                        }))
                    } else {
                        Ok(crate::OutcomeData::Nothing)
                    }
                },
            },
        ),
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldLeaveBoard { members } = &ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if !members
                        .iter()
                        .any(|m| Some(m.iid.clone()) == ctx.self_iid.clone())
                    {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    if ctx.pick_yesno_prompt(&LEAVE_GATE)? {
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![],
                            replace: crate::ReplaceData::PreventLeaves {
                                targets: match &ctx.event {
                                    crate::LiveEvent::WouldLeaveBoard { members } => {
                                        members.iter().map(|m| m.iid.clone()).collect()
                                    }
                                    _ => vec![],
                                },
                            },
                        }))
                    } else {
                        Ok(crate::OutcomeData::Nothing)
                    }
                },
            },
        ),
    ],
    ..dgm("T7-GFO", 12000)
};

const fn on_deletion_doing(
    active_at: ActiveAt,
    run: fn(&crate::ActivationCtx) -> RunResult,
) -> Effect {
    Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::test_from_active_at(active_at),
            uses_per_turn: 0,
            condition: None,
            run,
        },
    )
}

fn delete_the_attacker(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
        iid: ctx.game.test_reference(10),
    }]))
}

fn bounce_the_attacker(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::ReturnToHand {
            iid: ctx.game.test_reference(10),
        },
    ]))
}

/// -12000 DP: the attacker above is at exactly 12000, so this is the §17-1-3-1 route — the
/// deletion has NO effect source (`Cause::DpZero`), and the cause comes from the DP attribution
/// table instead of from the op frame.
fn zero_the_attacker(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::ModifyDp {
            iid: ctx.game.test_reference(10),
            delta: -12000,
            duration: crate::DurationData::ThisTurn,
        },
    ]))
}

/// A link card whose `[Link Effect][On Deletion]` deletes the opponent's Digimon.
static LINK_DELETES: CardDef = CardDef {
    effects: &[on_deletion_doing(ActiveAt::Link, |ctx| {
        delete_the_attacker(ctx)
    })],
    ..dgm("T7-LKD", 1000)
};
/// The §4-3-3 control: the same body on a DIGIVOLUTION card.
static UNDER_DELETES: CardDef = CardDef {
    effects: &[on_deletion_doing(ActiveAt::Inherited, |ctx| {
        delete_the_attacker(ctx)
    })],
    ..dgm("T7-UND2", 1000)
};
/// The printed control: the same body in the acting card's OWN box.
static TOP_DELETES: CardDef = CardDef {
    effects: &[on_deletion_doing(ActiveAt::Top, |ctx| {
        delete_the_attacker(ctx)
    })],
    ..dgm("T7-TPX", 1000)
};
/// A link card that BOUNCES instead — the §4-7-8 leave, whose prevent poll pauses on the
/// `apply_sequence` stamping site rather than on `delete`'s own.
static LINK_BOUNCES: CardDef = CardDef {
    effects: &[on_deletion_doing(ActiveAt::Link, |ctx| {
        bounce_the_attacker(ctx)
    })],
    ..dgm("T7-LKB", 1000)
};
/// A link card that reduces the opponent to 0 DP — the §17-1-3-1 attribution route.
static LINK_ZEROES: CardDef = CardDef {
    effects: &[on_deletion_doing(ActiveAt::Link, |ctx| {
        zero_the_attacker(ctx)
    })],
    ..dgm("T7-LKZ", 1000)
};
/// The §4-3-3 control on the same route.
static UNDER_ZEROES: CardDef = CardDef {
    effects: &[on_deletion_doing(ActiveAt::Inherited, |ctx| {
        zero_the_attacker(ctx)
    })],
    ..dgm("T7-UNZ", 1000)
};

/// Half the attacker's DP — two of these reach 0, so BOTH boxes below are to blame.
fn halve_the_attacker(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::ModifyDp {
            iid: ctx.game.test_reference(10),
            delta: -6000,
            duration: crate::DurationData::ThisTurn,
        },
    ]))
}

/// The BT24-036 shape with both boxes taking DP: ONE card number printing a `[On Deletion]`
/// and a `[Link Effect][On Deletion]`. Two copies reach the board — one as the defender's top
/// card, one plugged into it sideways (§4-3-5) — so one deletion fires both.
static DUAL_ZEROES: CardDef = CardDef {
    effects: &[
        on_deletion_doing(ActiveAt::Top, |ctx| halve_the_attacker(ctx)),
        on_deletion_doing(ActiveAt::Link, |ctx| halve_the_attacker(ctx)),
    ],
    ..dgm("T7-DUO", 1000)
};

/// [`decision_after_lethal_attack_by`] answering the §15-4-3 order picker: two simultaneous
/// `[On Deletion]` boxes of one player raise it, and the shared driver's `Iids` answer is not
/// what it asks for.
fn decision_ordering_two_boxes(
    mut g: Game,
    reg: &Registry,
    want: impl Fn(&Decision) -> bool,
) -> Decision {
    stage_lethal_attack_by(&mut g, "T7-GFO");
    let mut e = Engine::new(g, reg);
    let mut r = declare_lethal_attack(&mut e);
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let d = e.decision().expect("decision").clone();
        if want(&d) {
            return d;
        }
        r = match d.kind.selection_kind().clone() {
            DecisionKind::ChoosePendingEffect { .. } => e.answer_choice(Answer::Number(0)),
            _ => e.answer_choice(Answer::Iids(vec![])),
        };
    }
    panic!("no decision matched: {r:?}");
}

/// The first prompt that names a CAUSE — the question raised inside the link box's frame.
fn caused_prompt(g: Game, reg: &Registry) -> DecisionPrompt {
    decision_after_lethal_attack_by(g, reg, "T7-GFO", |d| d.prompt.cause.is_some()).prompt
}

/// The host + one link card, staged as player 0's defender.
fn linked_defender(g: &mut Game, top: &str, link: &str) {
    let mut host = inst(1, &[top]);
    host.links = vec![link.into()];
    g.players[0].battle.push(host);
}

/// §4-3-5 on the `apply_sequence`/`delete` stamping path. Revert proof: put
/// `EffectSource::resolving` back on `inherited: active_at == ActiveAt::Inherited` alone (drop
/// the `link` assignment) and this goes red with `cause_link: false` — which is the state that
/// sent the dialog to `extractRelevantBox`, cropping BT24-036's PRINTED `[On Deletion]` and
/// showing it as the reason a link box was killing you.
#[test]
fn a_link_effects_cause_is_flagged_as_a_link_box() {
    let reg = Registry::new(vec![&GUARDED_FOE, &TOP, &LINK_DELETES]);
    let mut g = Game::new();
    linked_defender(&mut g, "T7-TOP", "T7-LKD");
    let prompt = caused_prompt(g, &reg);
    assert_eq!(prompt.cause.as_deref(), Some("T7-LKD"));
    assert_eq!(prompt.cause_timing, Some(EffectTiming::OnDeletion));
    assert!(prompt.cause_link, "the causing box is a [Link Effect]");
    assert!(
        !prompt.cause_inherited,
        "a link card is not a digivolution source (§4-3-5 vs §4-3-3)"
    );
}

/// The §4-7-8 twin: a bounce's prevent poll pauses without passing `delete`'s own stamp, so the
/// `apply_sequence` site is the one that fills the payload. Revert proof: drop
/// `e.0.prompt.cause_link = src.link;` in `sim/ops.rs` and only this goes red.
#[test]
fn a_link_effects_cause_survives_the_general_leave_path() {
    let reg = Registry::new(vec![&GUARDED_FOE, &TOP, &LINK_BOUNCES]);
    let mut g = Game::new();
    linked_defender(&mut g, "T7-TOP", "T7-LKB");
    let prompt = caused_prompt(g, &reg);
    assert_eq!(prompt.cause.as_deref(), Some("T7-LKB"));
    assert!(prompt.cause_link);
    assert!(!prompt.cause_inherited);
}

/// The §4-3-3 control on the same path: an inherited cause keeps its own flag and must NOT
/// acquire the link one.
#[test]
fn an_inherited_cause_is_still_flagged_inherited_and_not_linked() {
    let reg = Registry::new(vec![&GUARDED_FOE, &TOP, &UNDER_DELETES]);
    let mut g = Game::new();
    g.players[0].battle.push(inst(1, &["T7-UND2", "T7-TOP"]));
    let prompt = caused_prompt(g, &reg);
    assert_eq!(prompt.cause.as_deref(), Some("T7-UND2"));
    assert!(prompt.cause_inherited);
    assert!(!prompt.cause_link);
}

/// The printed control: neither flag, so the dialog keeps cropping the cause card's own effect
/// by timing (the default branch this whole channel hangs off).
#[test]
fn a_printed_cause_carries_neither_relation_flag() {
    let reg = Registry::new(vec![&GUARDED_FOE, &TOP_DELETES]);
    let mut g = Game::new();
    g.players[0].battle.push(inst(1, &["T7-TPX"]));
    let prompt = caused_prompt(g, &reg);
    assert_eq!(prompt.cause.as_deref(), Some("T7-TPX"));
    assert!(!prompt.cause_inherited && !prompt.cause_link);
}

// ── the §17-1-3-1 branch of the same channel ──
//
// A 0-DP deletion has no effect frame to name (`Cause::DpZero` carries no source), so the cause
// comes from the DP attribution table: `dp_reducers` for the card, `sole_reducer_box` for WHICH
// of its boxes took the DP. That chain recorded `inherited` and nothing else, so a link card's
// reduction arrived at the dialog wearing the printed box's clothes.

/// Revert proof: drop `link: src.link` from the `DpAttribution` push in `sim/buffs.rs` (or
/// `reducer.link` from the rule-check stamp in `sim/deletion.rs`) and this goes red — the death
/// dialog then quotes BT24-036's printed `[On Deletion]` as the reason its LINK box killed you.
#[test]
fn a_link_effects_dp_reduction_is_blamed_on_the_link_box() {
    let reg = Registry::new(vec![&GUARDED_FOE, &TOP, &LINK_ZEROES]);
    let mut g = Game::new();
    linked_defender(&mut g, "T7-TOP", "T7-LKZ");
    let prompt = caused_prompt(g, &reg);
    assert_eq!(prompt.cause.as_deref(), Some("T7-LKZ"));
    assert_eq!(prompt.cause_deletion, Some(Cause::DpZero), "the §17 route");
    assert_eq!(prompt.cause_timing, Some(EffectTiming::OnDeletion));
    assert!(prompt.cause_link);
    assert!(!prompt.cause_inherited);
}

#[test]
fn an_inherited_dp_reduction_is_still_blamed_on_the_inherited_box() {
    let reg = Registry::new(vec![&GUARDED_FOE, &TOP, &UNDER_ZEROES]);
    let mut g = Game::new();
    g.players[0].battle.push(inst(1, &["T7-UNZ", "T7-TOP"]));
    let prompt = caused_prompt(g, &reg);
    assert_eq!(prompt.cause.as_deref(), Some("T7-UNZ"));
    assert!(prompt.cause_inherited);
    assert!(!prompt.cause_link);
}

/// UNIT level — it calls the helper directly, past the `[only]` gate its production caller sits
/// behind; the end-to-end twin is
/// [`two_boxes_of_one_card_still_name_the_card_and_leave_the_box_unclaimed`].
/// One card, one timing, TWO boxes: BT24-036 reduces DP from its printed `[On Deletion]` and
/// from its `[Link Effect][On Deletion]`. Card and timing agree, so the old sameness test
/// claimed a box — a coin flip between two texts, one of which the player never saw fire.
/// Revert proof: drop the `a.link == first.link` clause from `sole_reducer_box` and this goes
/// red (the helper starts claiming `link: false`, the first entry's).
#[test]
fn two_boxes_of_one_card_at_one_timing_claim_no_box() {
    let reg = Registry::new(vec![&TOP]);
    let mut g = Game::new();
    let mut victim = inst(10, &["T7-TOP"]);
    for _ in 0..2 {
        victim.buffs.push(Buff::rule(
            BuffKind::Dp(-500),
            crate::DurationData::ThisTurn,
        ));
    }
    g.players[1].battle.push(victim);
    for link in [false, true] {
        g.dp_attribution.push(DpAttribution {
            granted: false,
            effect_ref: None,
            iid: 10,
            source: "BT24-036".into(),
            invoked_from: None,
            source_owner: 0,
            delta: -500,
            expires: crate::DurationData::ThisTurn,
            when: Some(When::OnDeletion),
            inherited: false,
            link,
            by_effect: None,
        });
    }
    let sim = Sim::new(&mut g, &reg, &[]);
    assert!(
        sim.reader().sole_reducer_box(10).is_none(),
        "two different boxes of one card leave the box unclaimed"
    );
}

/// The positive control for the test above: one reduction, from a link box, IS claimed — so a
/// helper that simply never answers cannot pass the pair.
#[test]
fn a_lone_link_reduction_claims_the_link_box() {
    let reg = Registry::new(vec![&TOP]);
    let mut g = Game::new();
    let mut victim = inst(10, &["T7-TOP"]);
    victim.buffs.push(Buff::rule(
        BuffKind::Dp(-500),
        crate::DurationData::ThisTurn,
    ));
    g.players[1].battle.push(victim);
    g.dp_attribution.push(DpAttribution {
        granted: false,
        effect_ref: None,
        iid: 10,
        source: "BT24-036".into(),
        invoked_from: None,
        source_owner: 0,
        delta: -500,
        expires: crate::DurationData::ThisTurn,
        when: Some(When::OnDeletion),
        inherited: false,
        link: true,
        by_effect: None,
    });
    let sim = Sim::new(&mut g, &reg, &[]);
    let claimed = sim
        .reader()
        .sole_reducer_box(10)
        .expect("one reduction, one box");
    assert!(claimed.link && !claimed.inherited);
    assert_eq!(claimed.when, Some(When::OnDeletion));
}

/// The production path the unit test above cannot reach: one card takes the attacker's DP
/// with BOTH of its `[On Deletion]` boxes, the §17-1-3-1 sweep deletes it, and the leave poll
/// pauses. Two reductions, one card — so the card IS named, and the box is left unclaimed
/// because two of its boxes are equally to blame.
///
/// Revert proof (two clauses, one test): drop the by-card dedupe in the `rule_check_step`
/// stamp and `cause` goes back to `None` (the dialog shows a name and no text); drop
/// `a.link == first.link` from `sole_reducer_box` and `cause_timing` comes back as the first
/// entry's box.
#[test]
fn two_boxes_of_one_card_still_name_the_card_and_leave_the_box_unclaimed() {
    let reg = Registry::new(vec![&GUARDED_FOE, &DUAL_ZEROES]);
    let mut g = Game::new();
    linked_defender(&mut g, "T7-DUO", "T7-DUO");
    let prompt = decision_ordering_two_boxes(g, &reg, |d| !d.prompt.cause_cards.is_empty()).prompt;
    assert_eq!(prompt.cause_deletion, Some(Cause::DpZero), "the §17 route");
    assert_eq!(
        prompt.cause.as_deref(),
        Some("T7-DUO"),
        "one card to blame is still a nameable cause"
    );
    assert_eq!(
        prompt.cause_cards,
        vec!["T7-DUO".to_string()],
        "one card, listed once — two entries read downstream as two blameworthy cards"
    );
    assert!(
        prompt.cause_timing.is_none() && !prompt.cause_link && !prompt.cause_inherited,
        "two boxes of that card took the DP — claiming either one would be a coin flip"
    );
}

#[test]
fn timed_grants_name_the_donor_in_choices_and_activation_events() {
    let reg = crate::card_registry();
    for donor in ["EX1-068", "EX5-026"] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.players[0].battle.push(inst(1, &["BT1-010"]));
        game.timed_auras.push(
            serde_json::from_value(serde_json::json!({
                "id": 0, "controller": 1, "side": "Opponent", "color": null,
                "trait_contains": null, "effect": [donor, 2], "until": "Permanent"
            }))
            .unwrap(),
        );
        let mut sim = Sim::new(&mut game, &reg, &[]);
        sim.emit_attacking(1, crate::AttackTargetData::Player, 0)
            .unwrap();
        let pending = sim
            .game
            .pending
            .iter()
            .find(|pe| pe.source == donor)
            .unwrap()
            .clone();
        let view = sim.pending_effect_view(&pending);
        assert!(
            view.granted,
            "{donor} grants its body regardless of registration zone"
        );
        assert_eq!(view.card, "BT1-010");
        assert_eq!(view.inherited_from.as_deref(), Some(donor));
        let definition = reg.get(donor).unwrap();
        let reference = view.effect_ref.as_ref().unwrap();
        let text = definition
            .effect_texts
            .iter()
            .find(|text| text.id == reference.id)
            .unwrap();
        assert_eq!(
            text.section,
            crate::EffectSection::Granted,
            "{donor}: granted body"
        );
        if donor == "EX5-026" {
            assert_eq!(text.text.en, "[When Attacking] Lose 4 memory.");
        }
        sim.run_effect(&pending).unwrap();
        assert_attributed(&sim.events, "BT1-010", Some(donor), true, false);
    }
}

#[test]
fn granted_body_and_continuation_picks_keep_the_donor() {
    static AFTER_DRAW: CardDef = CardDef {
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }],
                        |ctx, _| {
                            let _ = ctx.pick_digimon_prompt(
                                crate::FilterData::your_digimon(),
                                false,
                                &PromptRef::new("Choose", "選ぶ", "選擇", "选择"),
                            )?;
                            Ok(crate::OutcomeData::Nothing)
                        },
                    ))
                },
            },
        )],
        ..dgm("T-GRANT-THEN", 1000)
    };
    let reg = Registry::new(vec![
        &TOP,
        &AFTER_DRAW,
        crate::cards::card("EX10-058").unwrap(),
    ]);
    for (donor, index) in [("EX10-058", 4), ("T-GRANT-THEN", 0)] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.players[0].battle = vec![inst(1, &["T7-TOP"]), inst(2, &["T7-TOP"])];
        game.players[0].deck = vec!["T7-TOP".into(); 2];
        game.players[0].battle[0].installed.push(Installed {
            display_origin: None,
            id: 0,
            source: donor.into(),
            effect_idx: index,
            expires: crate::DurationData::ThisTurn,
            granter: Some(1),
            granted_source: None,
        });
        let mut sim = Sim::new(&mut game, &reg, &[]);
        sim.emit_trigger(crate::LiveEvent::TurnEnded, 0).unwrap();
        let pending = sim
            .game
            .pending
            .iter()
            .find(|pe| pe.source == donor)
            .unwrap()
            .clone();
        let decision = sim.run_effect(&pending).unwrap_err().0;
        assert_eq!(decision.prompt.source.as_deref(), Some("T7-TOP"));
        assert_eq!(decision.prompt.cause.as_deref(), Some(donor));
        assert_eq!(decision.prompt.cause_owner, Some(1));
        assert!(decision.prompt.cause_granted);
    }
}
