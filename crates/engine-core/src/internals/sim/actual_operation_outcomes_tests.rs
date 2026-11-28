//! An effect that can see its own hands: `Outcome::ThenSequence` + the `Applied` report.
//!
//! Every test here drives a SYNTHETIC card through the public engine (`Engine` / `Sim` / `Ctx`)
//! and pins one clause of the mechanism:
//!
//! (a) a continuation reads what step 1 REALLY did — `deleted(iid)` is false for an immune target
//!     (Q1814 / Q6863), and the played iid is visible with its POST-op effective DP (Q1494);
//! (b) a step-1 victim's `[On Deletion]` resolves AFTER step 2 (§15-4-1 / §15-8-3);
//! (b2) the answer cursor threads OUT of a continuation into the action's NEXT question;
//! (b3) the same wait on the arrival side — a card PLAYED by step 1 runs its `[On Play]` after it;
//! (c) `Outcome::paid_sequence` withholds the benefit when the cost's Digimon evades (§15-7-2, Q4775);
//! (d) a card-authored `Outcome::Prevent` grants no replacement when its cost fails (Q5599);
//! (e) a pause INSIDE step 2 replays: snapshot + restore reproduces the uninterrupted board;
//! (f) a `Replace::MoveTo` redirect is NOT a deletion (spec E-1);
//! (g) a Tactimon redirect reports the ACTUAL count into the acting card's report (E-5, Q2006);
//! plus the guard: every op handler with an immunity / prevention early-return reports `Failed`.

use crate::sim::{BoxIdx, EffectSource, Sim};
use crate::*;

// ───────────────────────────── shared fixtures ─────────────────────────────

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

/// p0's main phase, memory on p0's side.
fn p0_main() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 50;
    g.players[0].deck = vec!["T-FILL".into(); 6];
    g.players[1].deck = vec!["T-FILL".into(); 6];
    g
}

/// Drive `e` to `Idle`, answering each pause by kind: `pick(options)` chooses the Digimon(s),
/// yes/no answers `yes`, the picker takes queue order, everything else its first option.
fn drive(e: &mut Engine, mut r: StepResult, yes: bool, mut pick: impl FnMut(&[Iid]) -> Vec<Iid>) {
    let mut guard = 0;
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        guard += 1;
        assert!(guard < 40, "the engine never settled");
        let d = e.decision().expect("paused ⇒ a decision").clone();
        r = match d.kind.selection_kind().clone() {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::ChooseDigimon { options, .. } => {
                e.answer_choice(Answer::Iids(pick(&options)))
            }
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(yes)),
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
            DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
            other => panic!("unexpected decision {other:?}"),
        };
    }
    assert_eq!(r, StepResult::Idle);
}

static FILL: CardDef = CardDef {
    number: "T-FILL",
    name: "Fillmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static PLAIN: CardDef = CardDef {
    number: "T-PLAIN",
    name: "Plainmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    ..CardDef::EMPTY
};
/// Can't be deleted by effects (the Q1814 / Q6863 target).
static IMMUNE: CardDef = CardDef {
    number: "T-IMM",
    name: "Immunemon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::DeletionByEffects)]
        }),
    }],
    ..CardDef::EMPTY
};
/// A ＜Evade＞ Digimon — its owner may suspend it to survive any deletion (§16-22).
static EVADER: CardDef = CardDef {
    number: "T-EVA",
    name: "Evademon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    properties: &[Property::Evade],
    ..CardDef::EMPTY
};
/// `[On Deletion]` its owner draws 1 — the trigger whose ORDER (b) pins.
static VICTIM: CardDef = CardDef {
    number: "T-VIC",
    name: "Victimon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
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
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

static PICK: PromptRef = PromptRef::new(
    "Choose 1 of your opponent's Digimon to delete",
    "消滅させる相手のデジモンを1体選ぶ",
    "選擇要消滅的 1 隻對方數碼寶貝",
    "选择要消灭的 1 只对方数码宝贝",
);
static PICK_OWN: PromptRef = PromptRef::new(
    "Choose 1 of your Digimon",
    "自分のデジモンを1体選ぶ",
    "選擇你的 1 隻數碼寶貝",
    "选择你的 1 只数码宝贝",
);
static GATE: PromptRef = PromptRef::new(
    "Activate this effect?",
    "この効果を発揮する？",
    "發動此效果？",
    "发动此效果？",
);

/// `[Main]` Delete 1 opponent Digimon. If this effect deleted, gain 1 memory; if it didn't,
/// draw 1 — a two-step effect that acts on BOTH branches, so the event ORDER is observable.
static DEL_THEN: CardDef = CardDef {
    number: "T-DELTHEN",
    name: "Delthenmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                let Some(t) =
                    ctx.pick_digimon_prompt(crate::FilterData::opponent_digimon(), false, &PICK)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Delete { iid: t.clone() }],
                    move |_ctx, applied| {
                        Ok(crate::OutcomeData::Sequence(vec![if applied.deleted(t) {
                            crate::OpData::GainMemory {
                                player: p,
                                delta: 1,
                            }
                        } else {
                            crate::OpData::Draw { player: p, n: 1 }
                        }]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn engine_main(reg: &Registry, g: Game, iid: Iid) -> (Engine<'_>, StepResult) {
    let mut e = Engine::new(g, reg);
    let r = e.act(Action::ActivateMain { iid });
    (e, r)
}

// ───────────────────────────── (a) the report ─────────────────────────────

#[test]
fn a_continuation_sees_a_real_deletion_and_a_prevented_one() {
    let reg = Registry::new(vec![&DEL_THEN, &PLAIN, &IMMUNE, &FILL]);
    // A plain target: deleted ⇒ the "deleted" branch (+1 memory), no draw.
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELTHEN"]));
    g.players[1].battle.push(inst(10, &["T-PLAIN"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]);
    let c = e.committed();
    assert!(!c.players[1].battle.iter().any(|i| i.iid == 10), "deleted");
    assert_eq!(c.memory, 6, "deleted ⇒ +1 memory");
    assert!(c.players[0].hand.is_empty(), "deleted ⇒ no draw");

    // An immune target: chosen (Q1813: you may not decline), survives ⇒ `deleted(10) == false`
    // ⇒ the "didn't delete" branch (draw 1), no memory (Q1814 / Q6863).
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELTHEN"]));
    g.players[1].battle.push(inst(10, &["T-IMM"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]);
    let c = e.committed();
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 10),
        "the immune target survived"
    );
    assert_eq!(c.players[0].hand.len(), 1, "not deleted ⇒ draw 1");
    assert_eq!(c.memory, 5, "not deleted ⇒ no memory");
}

/// The BT6-110 shape (Q1494): `[Main]` play the top card of your trash for free; then delete 1
/// opponent Digimon with DP ≤ the PLAYED Digimon's DP — read on the post-op board, so a Tamer's
/// +1000 counts.
static PLAY_THEN_DELETE: CardDef = CardDef {
    number: "T-PLAYTHEN",
    name: "Playthenmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                let Some(idx) = ctx.game.trash(p).len().checked_sub(1) else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let play = crate::OpData::PlayCardFromZone {
                    player: p,
                    zone: Zone::Trash,
                    index: idx,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                };
                Ok(crate::OutcomeData::then_sequence(
                    vec![play],
                    |ctx, applied| {
                        let Some(played) = applied.played().first().cloned() else {
                            return Ok(crate::OutcomeData::Nothing); // nothing was played ⇒ nothing to measure by
                        };
                        let cap = ctx.dp(&played);
                        Ok(
                            match ctx.pick_digimon_prompt(
                                crate::FilterData::opponent_digimon().max_dp(cap),
                                false,
                                &PICK,
                            )? {
                                Some(t) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: t,
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
/// The played card: 6000 DP.
static EOS: CardDef = CardDef {
    number: "T-EOS",
    name: "エオスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    ..CardDef::EMPTY
};
/// A Tamer: all your Digimon get +1000 DP.
static TAMER_PLUS: CardDef = CardDef {
    number: "T-TAMER1K",
    name: "Plusmon Tamer",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
    }],
    ..CardDef::EMPTY
};
static OPP7K: CardDef = CardDef {
    number: "T-OPP7K",
    name: "Sevenkmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    ..CardDef::EMPTY
};

#[test]
fn a_continuation_reads_the_played_card_on_the_post_op_board() {
    let reg = Registry::new(vec![&PLAY_THEN_DELETE, &EOS, &TAMER_PLUS, &OPP7K, &FILL]);
    // With the Tamer: the played 6000 reads 7000 on the board ⇒ the 7000 opponent is in range.
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-PLAYTHEN"]));
    g.players[0].battle.push(inst(2, &["T-TAMER1K"]));
    g.players[0].trash = vec!["T-EOS".into()];
    g.players[1].battle.push(inst(10, &["T-OPP7K"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]);
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("T-EOS")),
        "the trash card was played"
    );
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "Q1494: the cap is the played card's boosted DP (7000) ⇒ the 7000 target is deleted"
    );
    // Without the Tamer: the cap is 6000 ⇒ no candidate ⇒ nothing deleted.
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-PLAYTHEN"]));
    g.players[0].trash = vec!["T-EOS".into()];
    g.players[1].battle.push(inst(10, &["T-OPP7K"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]);
    let c = e.committed();
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 10),
        "printed 6000 < 7000 ⇒ not a candidate ⇒ survives"
    );
}

// ───────────────────── (b) pending triggers wait for the whole effect ─────────────────────

#[test]
fn b_a_victims_on_deletion_resolves_after_step_two() {
    let reg = Registry::new(vec![&DEL_THEN, &VICTIM, &FILL]);
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELTHEN"]));
    g.players[1].battle.push(inst(10, &["T-VIC"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]);
    let c = e.committed();
    assert_eq!(c.memory, 6, "step 2 ran (deleted ⇒ +1 memory)");
    assert_eq!(
        c.players[1].hand.len(),
        1,
        "the victim's [On Deletion] drew for its owner"
    );
    // Order: the deletion, then step 2's memory change, THEN the victim's trigger. §15-4-1 /
    // §15-8-3: a trigger-type effect can't activate during effect processing — it waits for
    // the whole two-step effect, it does not slip between step 1 and step 2.
    let evs = e.events();
    let pos = |pred: &dyn Fn(&ClientEvent) -> bool| evs.iter().position(pred);
    let deleted =
        pos(&|ev| matches!(ev, ClientEvent::Deleted { card, .. } if card.iid == Some(10)))
            .expect("Deleted logged");
    let memory = pos(&|ev| matches!(ev, ClientEvent::MemoryChanged { .. })).expect("step 2 logged");
    let drew =
        pos(&|ev| matches!(ev, ClientEvent::Drew { player: 1, .. })).expect("trigger logged");
    assert!(deleted < memory, "step 1 before step 2: {evs:?}");
    assert!(
        memory < drew,
        "the victim's [On Deletion] resolved AFTER step 2 (§15-4-1), got {evs:?}"
    );
}

/// `[On Deletion]` Suspend 1 of your Digimon — an `[On Deletion]` that ASKS. The answer it is
/// handed is the observable fact about where the action-wide cursor stands after a continuation.
static VICTIM_PICK: CardDef = CardDef {
    number: "T-VICPICK",
    name: "Vicpickmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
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
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::your_digimon(),
                        false,
                        &PICK_OWN,
                    )? {
                        Some(t) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Suspend { iid: t }])
                        }
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

/// A continuation runs on its own [`Ctx`], with its own private answer cursor; `Sim::run_then`
/// reads that cursor back into the action-wide one. Drop that read-back and the answers step 2
/// consumed stay "unused": the NEXT question of the same action is handed step 2's answer.
///
/// Nothing in the other tests here bites on it — they either end at step 2 or ask nothing
/// afterwards. This one asks three times, from three DISJOINT candidate pools (p1's board,
/// p0's board, p1's survivors), so an answer read at a stale cursor cannot validate and the
/// third question is re-asked forever. Hence the hard spin cap: the failure must be an
/// assertion, not a hang.
#[test]
fn b2_the_answer_cursor_carries_out_of_a_continuation_into_the_next_question() {
    let reg = Registry::new(vec![&DEL_THEN_PICK, &VICTIM_PICK, &PLAIN, &FILL]);
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELPICK"]));
    g.players[0].battle.push(inst(2, &["T-FILL"]));
    g.players[1].battle.push(inst(10, &["T-VICPICK"]));
    g.players[1].battle.push(inst(11, &["T-PLAIN"]));
    g.players[1].battle.push(inst(12, &["T-FILL"]));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    // In order: step 1's victim (p1's board), step 2's own Digimon (p0's board), the victim's
    // `[On Deletion]` pick (p1's survivors).
    let wanted = [10, 2, 11];
    let mut asked: Vec<Vec<Iid>> = Vec::new();
    let mut spins = 0;
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        spins += 1;
        assert!(
            spins <= 8,
            "the action never settled; questions asked: {asked:?}"
        );
        let d = e.decision().expect("paused ⇒ a decision").clone();
        r = match d.kind.selection_kind().clone() {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::ChooseDigimon { options, .. } => {
                asked.push(options.clone());
                let pick = wanted
                    .get(asked.len() - 1)
                    .copied()
                    .filter(|w| options.contains(w))
                    .or_else(|| options.first().copied());
                e.answer_choice(Answer::Iids(pick.into_iter().collect()))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            other => panic!("unexpected decision {other:?}"),
        };
    }
    assert_eq!(r, StepResult::Idle);
    assert_eq!(
        asked.len(),
        3,
        "three questions, each asked once: {asked:?}"
    );
    assert_eq!(asked[0], vec![10, 11, 12], "step 1 chose from p1's board");
    assert_eq!(asked[1], vec![1, 2], "step 2 chose from p0's board");
    assert_eq!(
        asked[2],
        vec![11, 12],
        "the victim's [On Deletion] chose from p1's survivors"
    );
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "step 1 deleted the victim"
    );
    assert_eq!(
        crate::effective_dp(c, &reg, 2),
        5000,
        "step 2 read `deleted` ⇒ +2000 on the Digimon IT picked"
    );
    assert!(
        c.players[1]
            .battle
            .iter()
            .any(|i| i.iid == 11 && i.suspended),
        "the [On Deletion] suspended the Digimon IT picked, not step 2's answer"
    );
    assert!(
        c.players[1]
            .battle
            .iter()
            .any(|i| i.iid == 12 && !i.suspended),
        "and only that one"
    );
}

/// `[On Play]` its owner draws 1 — the played card's own trigger, the one (b3) orders.
static ON_PLAY_DRAW: CardDef = CardDef {
    number: "T-OPDRAW",
    name: "Onplaydrawmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    effects: &[Effect::new(
        When::OnPlay,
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
    ..CardDef::EMPTY
};

/// `[Main]` Play the top card of your trash for free. Then gain 1 memory — step 2 acts
/// unconditionally, so its event marks where the effect finished.
static PLAY_THEN_MEMORY: CardDef = CardDef {
    number: "T-PLAYTHENMEM",
    name: "Playthenmemmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                let Some(index) = ctx.game.trash(p).len().checked_sub(1) else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        player: p,
                        zone: Zone::Trash,
                        index,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    }],
                    move |_ctx, _applied| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: p,
                                delta: 1,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// (b)'s mirror image on the other arrival path. (b) shows a step-1 VICTIM's `[On Deletion]`
/// waiting for step 2; this shows a step-1 ARRIVAL's own `[On Play]` waiting for it too.
/// Same enqueue path, so it passes as written — which is the point: the two halves of §15-4-1
/// were asserted asymmetrically, and an ordering rule proven in one direction only invites the
/// belief that the other direction is different.
#[test]
fn b3_a_played_cards_on_play_resolves_after_step_two() {
    let reg = Registry::new(vec![&PLAY_THEN_MEMORY, &ON_PLAY_DRAW, &FILL]);
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-PLAYTHENMEM"]));
    g.players[0].trash = vec!["T-OPDRAW".into()];
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]);
    let c = e.committed();
    assert!(
        c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("T-OPDRAW")),
        "step 1 played the trash card"
    );
    assert_eq!(c.memory, 6, "step 2 ran (+1 memory)");
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "the played card's [On Play] drew for its owner"
    );
    let evs = e.events();
    let pos = |pred: &dyn Fn(&ClientEvent) -> bool| evs.iter().position(pred);
    let played = pos(&|ev| matches!(ev, ClientEvent::Played { player: 0, card } if card.card.as_deref() == Some("T-OPDRAW")))
        .expect("Played logged");
    let memory = pos(&|ev| matches!(ev, ClientEvent::MemoryChanged { .. })).expect("step 2 logged");
    let drew =
        pos(&|ev| matches!(ev, ClientEvent::Drew { player: 0, .. })).expect("[On Play] logged");
    assert!(played < memory, "step 1 before step 2: {evs:?}");
    assert!(
        memory < drew,
        "the played card's [On Play] resolved AFTER step 2 (§15-4-1), got {evs:?}"
    );
}

// ───────────────────────────── (c) `paid` ─────────────────────────────

/// `[Main]` By deleting 1 of your other Digimon, draw 2.
static PAY_DRAW: CardDef = CardDef {
    number: "T-PAYDRAW",
    name: "Paydrawmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let Some(sac) = ctx.pick_digimon_prompt(
                    crate::FilterData::your_digimon().exclude(Some(me)),
                    false,
                    &PICK_OWN,
                )?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::Delete { iid: sac }],
                    move |_ctx, _applied| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: p,
                            n: 2,
                        }]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn c_paid_withholds_the_benefit_when_the_cost_evades() {
    let reg = Registry::new(vec![&PAY_DRAW, &EVADER, &FILL]);
    // The sacrifice evades (its owner suspends it) ⇒ the cost was not executed ⇒ no draw
    // (§15-7-2 / Q4775).
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-PAYDRAW"]));
    g.players[0].battle.push(inst(2, &["T-EVA"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]); // gate yes, pick the evader, evade yes
    let c = e.committed();
    let sac = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 2)
        .expect("the evader survived");
    assert!(sac.suspended, "＜Evade＞ paid: suspended");
    assert!(
        c.players[0].hand.is_empty(),
        "cost not paid ⇒ no ＜Draw 2＞"
    );
    // The evade is declined ⇒ the sacrifice dies ⇒ the cost went through ⇒ draw 2.
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-PAYDRAW"]));
    g.players[0].battle.push(inst(2, &["T-EVA"]));
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::ActivateMain { iid: 1 });
    let mut yesno = 0;
    let mut guard = 0;
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        guard += 1;
        assert!(guard < 20);
        let d = e.decision().expect("d").clone();
        r = match d.kind.selection_kind().clone() {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            DecisionKind::ChooseDigimon { options, .. } => {
                e.answer_choice(Answer::Iids(vec![options[0]]))
            }
            DecisionKind::YesNo | DecisionKind::Confirm => {
                yesno += 1;
                // 1st yes/no = the activation gate (yes); 2nd = the ＜Evade＞ offer (no).
                e.answer_choice(Answer::Bool(yesno == 1))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            other => panic!("unexpected {other:?}"),
        };
    }
    let c = e.committed();
    assert!(
        !c.players[0].battle.iter().any(|i| i.iid == 2),
        "sacrificed"
    );
    assert_eq!(c.players[0].hand.len(), 2, "cost paid ⇒ ＜Draw 2＞");
}

// ───────────────────────────── (d) `Prevent` cost gate ─────────────────────────────

/// "When this Digimon would be deleted, by deleting 1 of your other Digimon, it isn't deleted."
static PREVENT_BY_SAC: CardDef = CardDef {
    number: "T-PREVSAC",
    name: "Prevsacmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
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
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let Some(sac) = ctx.pick_digimon_prompt(
                    crate::FilterData::your_digimon().exclude(Some(me)),
                    false,
                    &PICK_OWN,
                )?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::DeleteWithFacts {
                        iid: sac,
                        read: DeletedFactKind::PlayCost,
                    }],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
/// `[Main]` Delete 1 opponent Digimon (a plain one-step deleter).
static DELETER: CardDef = CardDef {
    number: "T-DELR",
    name: "Deletermon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        crate::FilterData::opponent_digimon(),
                        false,
                        &PICK,
                    )? {
                        Some(t) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid: t }])
                        }
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn d_prevent_grants_no_replacement_when_its_cost_fails() {
    let reg = Registry::new(vec![&DELETER, &PREVENT_BY_SAC, &EVADER, &PLAIN, &FILL]);
    // The sacrifice evades ⇒ the "by deleting" cost was not executed ⇒ the leaver IS deleted
    // (BT24-018 Q5599: "Yes, it leaves").
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELR"]));
    g.players[1].battle.push(inst(10, &["T-PREVSAC"]));
    g.players[1].battle.push(inst(11, &["T-EVA"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    // p0 picks 10; p1's gate yes; p1 picks the evader (only candidate); p1 evades yes.
    drive(&mut e, r, true, |o| vec![o[0]]);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the cost failed ⇒ no prevention ⇒ deleted (Q5599)"
    );
    assert!(
        c.players[1]
            .battle
            .iter()
            .any(|i| i.iid == 11 && i.suspended),
        "the evader survived, suspended"
    );
    assert!(
        !e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::EffectActivated {
                source,
                timing: Some(EffectTiming::Prevent),
                ..
            } if source.card.as_deref() == Some("T-PREVSAC")
        )),
        "no phantom \"prevented\" log line for a prevention that never happened"
    );
    // A plain sacrifice ⇒ the cost went through ⇒ prevented (unchanged behaviour).
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELR"]));
    g.players[1].battle.push(inst(10, &["T-PREVSAC"]));
    g.players[1].battle.push(inst(11, &["T-PLAIN"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]);
    let c = e.committed();
    assert!(c.players[1].battle.iter().any(|i| i.iid == 10), "prevented");
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 11),
        "sacrificed"
    );
}

// ───────────────────────────── (e) replay through step 2 ─────────────────────────────

/// `[Main]` Delete 1 opponent Digimon. Then 1 of your Digimon gets +1000 DP for the turn — the
/// step-2 pick is a PAUSE inside the continuation.
static DEL_THEN_PICK: CardDef = CardDef {
    number: "T-DELPICK",
    name: "Delpickmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) =
                    ctx.pick_digimon_prompt(crate::FilterData::opponent_digimon(), false, &PICK)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Delete { iid: t.clone() }],
                    move |ctx, applied| {
                        let Some(mine) = ctx.pick_digimon_prompt(
                            crate::FilterData::your_digimon(),
                            false,
                            &PICK_OWN,
                        )?
                        else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        // The bonus is bigger when step 1 really deleted — so the board tells whether
                        // the resumed run saw the same report.
                        let delta = if applied.deleted(t) { 2000 } else { 1000 };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: mine,
                                delta,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn e_a_pause_inside_step_two_replays_to_the_same_board() {
    let reg = Registry::new(vec![&DEL_THEN_PICK, &PLAIN, &FILL]);
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELPICK"]));
    g.players[0].battle.push(inst(2, &["T-FILL"]));
    g.players[1].battle.push(inst(10, &["T-PLAIN"]));
    // Uninterrupted: pick 10 (step 1), pick 2 (step 2).
    let mut e = Engine::new(g.clone(), &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision
    );
    // The pause is INSIDE step 2: step 1's deletion already shows on the preview board.
    assert!(
        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
        "paused in step 2 — the preview shows step 1 applied"
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
    let straight = serde_json::to_string(e.committed()).expect("serialize");
    assert_eq!(
        crate::effective_dp(e.committed(), &reg, 2),
        5000,
        "deleted ⇒ +2000"
    );

    // Interrupted: pause in step 2, snapshot the continuation, restore, resume.
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.answer_choice(Answer::Iids(vec![10])),
        StepResult::AwaitDecision
    );
    let cont = e.snapshot();
    let json = serde_json::to_string(&cont).expect("a Continuation serializes as before");
    let cont: Continuation = serde_json::from_str(&json).expect("round-trips");
    let mut e2 = Engine::restore(cont, &reg);
    assert!(
        matches!(
            e2.decision().map(|d| &d.kind),
            Some(DecisionKind::ChooseDigimon { .. })
        ),
        "the restored engine re-derived the step-2 pause"
    );
    assert_eq!(e2.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
    let resumed = serde_json::to_string(e2.committed()).expect("serialize");
    assert_eq!(
        straight, resumed,
        "replay through a step-2 pause reproduces the board"
    );
}

// ───────────────────────────── (f) MoveTo is not a deletion ─────────────────────────────

/// "When this Digimon would be deleted, place it as the top security card instead."
static MOVER: CardDef = CardDef {
    number: "T-MOVER",
    name: "Movermon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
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
                if ctx.self_iid.clone() != Some(iid.clone()) {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::FieldToSecurity {
                        iid: iid.clone(),
                        top: true,
                        face_up: false,
                    }],
                    replace: crate::ReplaceData::MoveTo(Zone::Security),
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn f_a_move_to_redirect_reads_as_not_deleted() {
    let reg = Registry::new(vec![&DEL_THEN, &MOVER, &FILL]);
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELTHEN"]));
    g.players[1].battle.push(inst(10, &["T-MOVER"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the target left the field…"
    );
    assert!(
        c.players[1].security.iter().any(|s| s.card == "T-MOVER"),
        "…to the security stack (redirected), not the trash"
    );
    assert!(
        !c.players[1].trash.iter().any(|x| x == "T-MOVER"),
        "not in the trash — this was not a deletion"
    );
    assert_eq!(
        c.players[0].hand.len(),
        1,
        "E-1: MoveTo ⇒ \"didn't delete\" ⇒ draw 1"
    );
    assert_eq!(c.memory, 5, "E-1: MoveTo ⇒ not deleted ⇒ no memory");
}

// ───────────────────────────── (g) Tactimon redirect count ─────────────────────────────

/// `[Opponent's Turn]` When an opponent's Digimon attacks, by trashing 2 of this Digimon's
/// digivolution cards, draw 2 — the BT10-077 MadLeomon shape Q2008 answers, on the opponent's
/// turn so the owner's Tactimon (`[Opponent's Turn]`) is live.
static PAY_DV: CardDef = CardDef {
    number: "T-PAYDV",
    name: "Paydvmon",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let p = ctx.controller;
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let dv = ctx
                    .game
                    .instance(&me)
                    .map(|i| i.digivolution_len())
                    .unwrap_or(0);
                if dv < 2 || !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashDigivolutionAt {
                        iid: me.clone(),
                        stack_indices: vec![0, 1]
                            .into_iter()
                            .map(|position| {
                                crate::SelectedUnderCardData::test_selected(me.clone(), position)
                            })
                            .collect(),
                        count: None,
                    }],
                    move |_ctx, _applied| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: p,
                            n: 2,
                        }]))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// p0 attacks; p1 owns BOTH the acting Digimon (2 digivolution cards, iid 10) and the Tactimon
/// (`tactimon_dv` digivolution cards, iid 20) — "one of your OTHER Digimon's digivolution cards".
fn tactimon_board(tactimon_dv: usize) -> Game {
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-PLAIN"])); // the attacker
    g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
    g.players[1]
        .battle
        .push(inst(10, &["T-FILL", "T-FILL", "T-PAYDV"]));
    let mut stack: Vec<&str> = vec!["T-FILL"; tactimon_dv];
    stack.push("BT10-084");
    g.players[1].battle.push(inst(20, &stack));
    g
}

fn engine_attack(reg: &Registry, g: Game) -> (Engine<'_>, StepResult) {
    let mut e = Engine::new(g, reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    (e, r)
}

fn drive_tactimon(e: &mut Engine, mut r: StepResult) {
    let mut guard = 0;
    while r == StepResult::AwaitDecision {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints
                .complete_order(selected, selected)
                .expect("valid default order");
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }

        guard += 1;
        assert!(guard < 30, "the engine never settled");
        let d = e.decision().expect("d").clone();
        r = match d.kind.selection_kind().clone() {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => e.answer_choice(Answer::Indices(
                constraints
                    .complete_order(&selected, &selected)
                    .expect("valid default order"),
            )),
            // The acting gate and Tactimon's redirect gate (both p1's): yes.
            DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
            // No blocker is declared (p1 has none anyway).
            DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
            // Tactimon's "choose up to N of this card's digivolution cards" (Q2005): all offered.
            DecisionKind::ChooseCards { options, max, .. } => {
                let n = (max as usize).min(options.len());
                e.answer_choice(Answer::Indices((0..n).collect()))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
            other => panic!("unexpected {other:?}"),
        };
    }
    assert_eq!(r, StepResult::Idle);
}

#[test]
fn g_a_tactimon_redirect_reports_the_actual_count() {
    let reg = Registry::new(vec![
        &PAY_DV,
        &crate::cards::card_bt10_084::CARD,
        &FILL,
        &PLAIN,
    ]);
    // Tactimon has only ONE digivolution card: it redirects, supplies 1 of the 2 asked for ⇒
    // the "by trashing 2" cost is not met (Q2006) ⇒ no draw; the acting stack is untouched.
    let (mut e, r) = engine_attack(&reg, tactimon_board(1));
    drive_tactimon(&mut e, r);
    let c = e.committed();
    let me = c.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("acting");
    assert_eq!(me.stack().len(), 3, "the redirect spared the acting stack");
    let tac = c.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 20)
        .expect("タクティモン");
    assert_eq!(tac.stack().len(), 1, "タクティモン gave its 1 card");
    assert!(
        c.players[1].hand.is_empty(),
        "Q2006: only 1 of 2 could be trashed after the redirect ⇒ the cost is unmet ⇒ no draw"
    );
    // Tactimon has TWO: it supplies both ⇒ the cost is met ⇒ ＜Draw 2＞ (Q2006's first half).
    let (mut e, r) = engine_attack(&reg, tactimon_board(2));
    drive_tactimon(&mut e, r);
    let c = e.committed();
    let me = c.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 10)
        .expect("acting");
    assert_eq!(me.stack().len(), 3, "the redirect spared the acting stack");
    let tac = c.players[1]
        .battle
        .iter()
        .find(|i| i.iid == 20)
        .expect("タクティモン");
    assert_eq!(tac.stack().len(), 1, "タクティモン gave both cards");
    assert_eq!(
        c.players[1].hand.len(),
        2,
        "cost met after the redirect ⇒ ＜Draw 2＞"
    );
}

/// The other authoring rule: a `Then` whose step 1 is empty is just its continuation — the
/// test build refuses it (production would run the continuation on an empty report).
#[test]
#[should_panic(expected = "Outcome::ThenSequence with an empty step")]
fn an_empty_first_step_fails_the_test_build() {
    static EMPTY_STEP: CardDef = CardDef {
        number: "T-EMPTYSTEP",
        name: "Emptystepmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    Ok(crate::OutcomeData::then_sequence(vec![], move |_, _| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: p,
                            n: 1,
                        }]))
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&EMPTY_STEP, &FILL]);
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-EMPTYSTEP"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    drive(&mut e, r, true, |o| vec![o[0]]);
}

// ─────────────────── the census: every op says how it can end ───────────────────

/// How one op's report can go wrong, told apart by whether its handler has a path that quietly
/// leaves the op undone.
///
/// The dispatcher's exhaustive `match` is what makes a NEW op produce SOME report. This is what
/// makes it produce an HONEST one — and it is exhaustive on `Op` for the same reason
/// `sim/protection.rs`'s `plan` is: a variant nobody classified does not compile.
pub(super) enum Blocking {
    /// `crate::OpReportData::Took` is the whole truth: no rule, no card, no empty zone and no marker bound
    /// can leave this op having done nothing (§15-7-4: an empty zone IS such a path, and so is
    /// the memory marker's ±10 stop — an op with either is guarded, not here).
    CannotBeBlocked(&'static str),
    /// A guarded handler with a case below: a board that blocks it, asserted to report `Failed`.
    GuardedWithACase,
}

impl Blocking {
    /// Reads every field, so the classification stays data the compiler keeps.
    pub(super) fn detail(&self) -> String {
        match self {
            Blocking::CannotBeBlocked(why) => (*why).to_string(),
            Blocking::GuardedWithACase => "a case below blocks it".to_string(),
        }
    }
}

/// How many arms below answer [`Blocking::GuardedWithACase`]. The case lists — the one in the
/// guard test below and `typed_operation_result_tests::blocked_cases` — must name exactly that many ops between
/// them, or a classification promised a case nobody wrote.
const GUARDED_WITH_A_CASE: usize = 146;

/// Exhaustive classification: every new operation must declare its blocking behavior.
pub(super) fn blocking(op: &Op) -> Blocking {
    match op {
        crate::OpData::Simultaneous(_) => {
            Blocking::CannotBeBlocked("members enforce their own checkpoints")
        }
        crate::OpData::RouteRevealed { .. }
        | crate::OpData::BeginSecurityReveal { .. }
        | crate::OpData::ReturnRevealedSecurity { .. }
        | crate::OpData::BeginHandReveal { .. }
        | crate::OpData::PlaceRevealedHandOnSecurity { .. }
        | crate::OpData::BeginReveal { .. }
        | crate::OpData::InspectSecurity { .. }
        | crate::OpData::FinishSecurityInspection { .. }
        | crate::OpData::AddInspectedSecurityToHand { .. }
        | crate::OpData::DigivolveInspectedSecurity { .. }
        | crate::OpData::ReturnRevealed { .. }
        | crate::OpData::ReturnRevealedOrdered { .. }
        | crate::OpData::TrashRevealed { .. }
        | crate::OpData::AddRevealedToHand { .. }
        | crate::OpData::TrashSelectedRevealed { .. }
        | crate::OpData::PlayRevealedCard { .. }
        | crate::OpData::PlayRevealedCardWithPayment { .. }
        | crate::OpData::PlayInspectedSecurity { .. }
        | crate::OpData::PlaceRevealedUnder { .. }
        | crate::OpData::PlaceRevealedOnSecurity { .. }
        | crate::OpData::DigivolveRevealed { .. } => Blocking::GuardedWithACase,
        crate::OpData::Draw { .. } => Blocking::GuardedWithACase,
        crate::OpData::GainMemory { .. } => Blocking::GuardedWithACase,
        crate::OpData::SetMemory { .. } => Blocking::GuardedWithACase,
        crate::OpData::Delete { .. } | crate::OpData::DeleteWithFacts { .. } => {
            Blocking::GuardedWithACase
        }
        crate::OpData::Suspend { .. } => Blocking::GuardedWithACase,
        crate::OpData::SuspendForDigisorption { .. } => Blocking::GuardedWithACase,
        crate::OpData::Unsuspend { .. } => Blocking::GuardedWithACase,
        crate::OpData::SkipNextUnsuspend { .. } => Blocking::GuardedWithACase,
        crate::OpData::SkipNextUnsuspendIfDpAtMost { .. } => Blocking::GuardedWithACase,
        crate::OpData::SetNextUnsuspendPhaseLock { .. } => {
            Blocking::CannotBeBlocked("registers a one-phase window")
        }
        crate::OpData::AddTimedFieldRestriction { .. } => {
            Blocking::CannotBeBlocked("pushes a game-level restriction")
        }
        crate::OpData::SwitchAttackTarget { .. } => Blocking::GuardedWithACase,
        crate::OpData::EndTheAttack => Blocking::GuardedWithACase,
        crate::OpData::GrantEffect { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashFromHand { .. } => Blocking::GuardedWithACase,
        crate::OpData::ModifyDp { .. } => Blocking::GuardedWithACase,
        crate::OpData::ModifyPlayCost { .. } => Blocking::GuardedWithACase,
        crate::OpData::GrantKeyword { .. } => Blocking::GuardedWithACase,
        crate::OpData::AddColor { .. } => Blocking::GuardedWithACase,
        crate::OpData::ReturnToHand { .. } => Blocking::GuardedWithACase,
        crate::OpData::ReturnToDeckBottom { .. } => Blocking::GuardedWithACase,
        crate::OpData::ToSecurityFromDeck { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashTopDeck { .. } => Blocking::GuardedWithACase,
        crate::OpData::MoveToHand { .. } => Blocking::GuardedWithACase,
        crate::OpData::DeDigivolve { .. } => Blocking::GuardedWithACase,
        crate::OpData::ModifySecurityDp { .. } => Blocking::CannotBeBlocked(
            "pushes a player-wide security-DP buff; no instance to be gone",
        ),
        crate::OpData::PlayThisSecurityCard => Blocking::CannotBeBlocked(
            "a context marker: reaching the dispatcher means no owning context, and the arm already reports `Failed`",
        ),
        crate::OpData::PlaySecurityCardSelf { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlayThisSecurityCardEndOfBattle => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::DeleteThisSecurityCardAtEndOfTurn => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::ReturnThisSecurityCard => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::PlayCardFromZone { .. } => Blocking::GuardedWithACase,
        crate::OpData::SaveDigivolutionCardsUnderTamer { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceUnderTamerFromHand { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceUnderTamerFacedownFromHand { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceUnderTamerFacedownFromDeckTop { .. } => Blocking::GuardedWithACase,
        crate::OpData::MoveThisBattleCardUnderTamerFacedown { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashUnderTamerFacedownBottom { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashLinks { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashLinkAt { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceSelectedLinkUnder { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceLinkCardUnder { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashBottomDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashChosenDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceFacedownAsDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashBottomFacedownDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlayLinkCardAsDigimon { .. } => Blocking::GuardedWithACase,
        crate::OpData::Restrict { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlayUnderCardAsDigimon { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlayUnderCardAsTamer { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashSecurityTop { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashThisSecurityCardAt { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceThisSecurityCardUnder { .. } => Blocking::GuardedWithACase,
        crate::OpData::DnaDigivolve { .. } => Blocking::GuardedWithACase,
        crate::OpData::DnaDigivolveFromTrash { .. } => Blocking::GuardedWithACase,
        crate::OpData::DnaDigivolveMixedZone { .. } => Blocking::GuardedWithACase,
        crate::OpData::ToSecurityFromTrash { .. } => Blocking::GuardedWithACase,
        crate::OpData::ShuffleSecurity { .. } => Blocking::GuardedWithACase,
        crate::OpData::InspectOwnTop { .. }
        | crate::OpData::RevealSecurityCard { .. }
        | crate::OpData::RevealHandCard { .. } => {
            Blocking::CannotBeBlocked("information disclosure does not move or affect a field card")
        }
        crate::OpData::SearchSecurityToHand { .. } => Blocking::GuardedWithACase,
        crate::OpData::FieldToSecurity { .. } => Blocking::GuardedWithACase,
        crate::OpData::FlipSecurityFaceUp { .. } => Blocking::GuardedWithACase,
        crate::OpData::FlipSecurityFaceDown { .. } => Blocking::GuardedWithACase,
        crate::OpData::AllowAttackUnsuspended { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceThisOptionInBattle => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::PlaceThisOptionUnderDigimon { .. } => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::TrashOptionInBattle { .. } => Blocking::GuardedWithACase,
        crate::OpData::AddNextDigivolveDiscount { .. } => {
            Blocking::CannotBeBlocked("adds to a turn-level counter")
        }
        crate::OpData::PlaceUnderAsDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::MindLink { .. } => Blocking::GuardedWithACase,
        crate::OpData::GrantImmunity { .. } | crate::OpData::GrantImmunityDuring { .. } => {
            Blocking::GuardedWithACase
        }
        crate::OpData::GrantSuppressCheckedOptionSecurity { .. } => Blocking::GuardedWithACase,
        crate::OpData::ReturnHandToDeckTop { .. } => Blocking::GuardedWithACase,

        crate::OpData::ReturnDigiEggsToBottom { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceCardsOnDeckBottom { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceOptionFromTrashInBattle { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceOptionFromHandInBattle { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceUnderOptionInBattle { .. } => Blocking::GuardedWithACase,
        crate::OpData::ForceAttack { .. } => Blocking::GuardedWithACase,
        crate::OpData::EndOfTurnAttack { .. } => Blocking::GuardedWithACase,
        crate::OpData::Blitz { .. } | crate::OpData::OptionalDigimonAttack { .. } => {
            Blocking::GuardedWithACase
        }
        crate::OpData::BattleByEffect { .. } => Blocking::GuardedWithACase,
        crate::OpData::BlastDigivolve { .. } => Blocking::GuardedWithACase,
        crate::OpData::BlastDnaDigivolve { .. } => Blocking::GuardedWithACase,
        crate::OpData::UseOptionFree { .. } => Blocking::GuardedWithACase,
        crate::OpData::ActivateOptionSideMain { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashTopDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashTopOfStack { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceTopOfThisOnSecurityFacedown { .. } => Blocking::GuardedWithACase,
        crate::OpData::TopCardToSecurity { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceOwnTopStackAsBottomDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashDigivolutionAt { .. } => Blocking::GuardedWithACase,
        crate::OpData::DigivolveFromUnderTamer { .. } => Blocking::GuardedWithACase,
        crate::OpData::EffectDigivolveFromHand { .. }
        | crate::OpData::EffectDigivolveFromTrash { .. } => Blocking::GuardedWithACase,
        crate::OpData::DigivolveFromSecurity { .. } => Blocking::GuardedWithACase,
        crate::OpData::AppFusionByEffect { .. } => Blocking::GuardedWithACase,
        crate::OpData::SpiritEvolveByEffect { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceTrashCardsUnder { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceHandCardUnderAsDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::DigivolveThisSecurityCard => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::PlaceThisCardFaceUpOnSecurity => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::PlaceThisCardFaceUpOnSecurityBottom => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::PlaceThisCardFaceDownOnSecurity
        | crate::OpData::PlaceThisCardFaceDownOnSecurityBottom => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::LinkThisCard { .. } => {
            Blocking::CannotBeBlocked("a context marker: the arm already reports `Failed`")
        }
        crate::OpData::LinkCard { .. } | crate::OpData::LinkCardWithPayment { .. } => {
            Blocking::GuardedWithACase
        }
        crate::OpData::CreateToken { .. } => Blocking::GuardedWithACase,
        crate::OpData::GainMemoryAtEndOfTurn { .. } => Blocking::GuardedWithACase,
        crate::OpData::DeleteAtEndOfTurn { .. } => Blocking::CannotBeBlocked(
            "queues a deletion; the deletion itself is guarded later, at the drain",
        ),
        crate::OpData::ScheduleFuturePlay { .. } => {
            Blocking::CannotBeBlocked("queues a future play; the queue entry is the whole op")
        }
        crate::OpData::ScheduleFutureLeave { .. } => Blocking::CannotBeBlocked(
            "queues a leave; the leave itself is guarded later, at the drain",
        ),
        crate::OpData::SetBaseDp { .. } => Blocking::GuardedWithACase,
        crate::OpData::TreatTamerAsDigimon { .. } => Blocking::GuardedWithACase,
        crate::OpData::OverrideCardInfo { .. } => Blocking::GuardedWithACase,
        crate::OpData::ReturnDigivolutionCardToHand { .. } => Blocking::GuardedWithACase,

        crate::OpData::ReturnDigivolutionCardsToDeckBottom { .. } => Blocking::GuardedWithACase,
        crate::OpData::HatchDigiEgg { .. } => Blocking::GuardedWithACase,
        crate::OpData::MoveBreedingToBattle { .. }
        | crate::OpData::MoveBreedingInstanceToBattle { .. }
        | crate::OpData::MoveBattleInstanceToBreeding { .. } => Blocking::GuardedWithACase,
        crate::OpData::WinGame { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlayHandCardToBreeding { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlayTrashCardToBreeding { .. } => Blocking::GuardedWithACase,
        crate::OpData::SetNextDigivolveDiscountConditional { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level discount window")
        }
        crate::OpData::SetNoBattleDeletionThisTurn => {
            Blocking::CannotBeBlocked("sets a turn-level flag")
        }
        crate::OpData::SetOpponentCantPlayDigimonByEffect { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
        crate::OpData::SetOpponentCantPlayDigimonUnderDpByEffect { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
        crate::OpData::SetOpponentCantMoveDigimonUnderDpByEffect { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
        crate::OpData::SetOpponentCantPlayTamerByEffect { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
        crate::OpData::SetOpponentCantActivateOnPlay { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
        crate::OpData::SetOpponentCantAddSecurityByEffect { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
        crate::OpData::SuppressOpponentSecurityEffects { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
        crate::OpData::SetNextDigisorptionWindow { .. } => {
            Blocking::CannotBeBlocked("registers a one-shot window")
        }
        crate::OpData::AddTimedAura { .. }
        | crate::OpData::AddTimedPlayCostRestriction { .. }
        | crate::OpData::AddTimedDigimonAura { .. }
        | crate::OpData::AddTimedPlayCost { .. } => {
            Blocking::CannotBeBlocked("pushes a game-level aura; it has no recipient to be gone")
        }
        crate::OpData::LockOpponentOption { .. } => {
            Blocking::CannotBeBlocked("pushes a timed player lock")
        }
        crate::OpData::ActivateEffectBox { .. } => Blocking::GuardedWithACase,
        crate::OpData::ActivateSecurityEffectBox { .. } => Blocking::GuardedWithACase,
        crate::OpData::ActivateOwnSecurityEffectBox { .. } => Blocking::GuardedWithACase,
        crate::OpData::RevealAllSecurityChoose { .. } => Blocking::GuardedWithACase,
        crate::OpData::GrantXrosWildcard { .. } => Blocking::GuardedWithACase,
        crate::OpData::GrantAllianceExtra { .. } => Blocking::GuardedWithACase,
        crate::OpData::DigiXrosFromTrash { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlayUnderTamerCardAsDigimon { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceUnderTamerStackCardUnderDigimon { .. } => Blocking::GuardedWithACase,
        crate::OpData::StagePlayUnderTamerCards { .. } => Blocking::GuardedWithACase,
        crate::OpData::StagePlayBattleCardUnder { .. } => Blocking::GuardedWithACase,
        crate::OpData::StagePlayTrashCardsUnder { .. } => Blocking::GuardedWithACase,
        crate::OpData::StagePlaySecurityCardsUnder { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceTrashCardUnderTamer { .. } => Blocking::GuardedWithACase,
        crate::OpData::RevealEggDeckTopUnderHost { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceEggDeckTopAsTopDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlayUpToNNamedFromDigivolution { .. } => Blocking::GuardedWithACase,
        crate::OpData::MoveNamedDigivolutionCardToHostBottom { .. } => Blocking::GuardedWithACase,
        crate::OpData::BlindReturnOpponentHandToDeckBottom { .. } => Blocking::GuardedWithACase,
        crate::OpData::BlindPlaceOpponentHandCardUnder { .. } => Blocking::GuardedWithACase,
        crate::OpData::PlaceHandCardOnSecurityTopFacedown { .. } => Blocking::GuardedWithACase,
        crate::OpData::TrashBreedingDigimon { .. }
        | crate::OpData::DeleteBreedingDigimon { .. } => Blocking::GuardedWithACase,
        crate::OpData::MoveStackTop { .. } | crate::OpData::SecurityTopToDeckBottom { .. } => {
            Blocking::GuardedWithACase
        }
        crate::OpData::ReturnTopOfStackToHand { .. } => Blocking::GuardedWithACase,
        crate::OpData::SetOpponentCost10PlusCantAttackPlayers { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
        crate::OpData::SetOpponentCantSuspendExceptHighestCost { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
        crate::OpData::SetOpponentCantPlayFromTrashByEffect { .. } => {
            Blocking::CannotBeBlocked("sets a turn-level player lock")
        }
    }
}

// ───────────────────────────── the handler guard ─────────────────────────────

/// Every op the census calls [`Blocking::GuardedWithACase`] gets a board that blocks it, and the
/// assertion is that its report did not take effect. The two directions are checked against each
/// other: a case whose op is classified otherwise fails here, and a classification that promises
/// a case nobody wrote fails the count.
#[test]
fn guard_every_guarded_handler_reports_failed_when_blocked() {
    /// A Digimon that isn't affected by the opponent's Digimon effects, with 2 digivolution
    /// cards and a link card — the universal blocked target for the opponent-sourced ops.
    static SHIELDED: CardDef = CardDef {
        number: "T-SHIELD",
        name: "Shieldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![
                    Modifier::Immune(Immunity::OpponentDigimonEffects),
                    Modifier::Immune(Immunity::DigivolutionTrashByEffects),
                    Modifier::Immune(Immunity::ReturnByEffects),
                    Modifier::Immune(Immunity::DeDigivolve),
                ]
            }),
        }],
        ..CardDef::EMPTY
    };
    /// A per-case board tweak on top of the shared "shielded target vs opponent deleter" board.
    type Setup = Box<dyn Fn(&mut Game)>;
    // The acting (opponent, p0) Digimon whose effect issues every op.
    let reg = Registry::new(vec![&SHIELDED, &DELETER, &PLAIN, &FILL]);
    let source = EffectSource::effect("T-DELR", BoxIdx::Effect(0));
    let cases: Vec<(&str, Setup, Op)> = vec![
        (
            "ReturnDigiEggsToBottom (another player's source)",
            Box::new(|_| {}),
            crate::OpData::ReturnDigiEggsToBottom {
                order: PlacementOrder::Choose,
                player: 1,
                sources: vec![crate::DigiEggReturnSourceData::Digivolution {
                    card: crate::SelectedUnderCardData::test_selected(10, 0),
                }],
                count: Declared::Fixed(1),
            },
        ),
        (
            "InspectSecurity",
            Box::new(|_| {}),
            crate::OpData::InspectSecurity { player: 2 },
        ),
        (
            "FinishSecurityInspection",
            Box::new(|_| {}),
            crate::OpData::FinishSecurityInspection {
                batch: RevealBatch::new(usize::MAX),
            },
        ),
        (
            "AddInspectedSecurityToHand (stale batch)",
            Box::new(|_| {}),
            crate::OpData::AddInspectedSecurityToHand {
                batch: RevealBatch::new(usize::MAX),
                index: 0,
            },
        ),
        (
            "PlayInspectedSecurity (stale batch)",
            Box::new(|_| {}),
            crate::OpData::PlayInspectedSecurity {
                batch: RevealBatch::new(usize::MAX),
                index: 0,
                trigger_on_play: true,
                enters_suspended: false,
            },
        ),
        (
            "DigivolveInspectedSecurity",
            Box::new(|_| {}),
            crate::OpData::DigivolveInspectedSecurity {
                batch: RevealBatch::new(usize::MAX),
                index: 0,
                target: 10,
                payment: Payment::WithoutPaying,
            },
        ),
        (
            "BeginSecurityReveal",
            Box::new(|_| {}),
            crate::OpData::BeginSecurityReveal { player: usize::MAX },
        ),
        (
            "ReturnRevealedSecurity",
            Box::new(|_| {}),
            crate::OpData::ReturnRevealedSecurity {
                card: RevealedCardReceipt::new(usize::MAX),
            },
        ),
        (
            "BeginHandReveal",
            Box::new(|_| {}),
            crate::OpData::BeginHandReveal {
                player: 0,
                index: usize::MAX,
            },
        ),
        (
            "PlaceRevealedHandOnSecurity",
            Box::new(|_| {}),
            crate::OpData::PlaceRevealedHandOnSecurity {
                card: RevealedHandCard::new(usize::MAX),
            },
        ),
        (
            "BeginReveal",
            Box::new(|_| {}),
            crate::OpData::BeginReveal { player: 2, n: 1 },
        ),
        (
            "ReturnRevealed",
            Box::new(|_| {}),
            crate::OpData::ReturnRevealed {
                batch: RevealBatch::new(usize::MAX),
                to_top_offsets: vec![],
            },
        ),
        (
            "ReturnRevealedOrdered",
            Box::new(|_| {}),
            crate::OpData::ReturnRevealedOrdered {
                batch: RevealBatch::new(usize::MAX),
                to_top_offsets: vec![],
                to_bottom_offsets: vec![],
            },
        ),
        (
            "TrashRevealed",
            Box::new(|_| {}),
            crate::OpData::TrashRevealed {
                batch: RevealBatch::new(usize::MAX),
            },
        ),
        (
            "AddRevealedToHand",
            Box::new(|_| {}),
            crate::OpData::AddRevealedToHand {
                batch: RevealBatch::new(usize::MAX),
                offsets: vec![DeckOffset(0)],
            },
        ),
        (
            "PlayRevealedCard (stale batch)",
            Box::new(|_| {}),
            crate::OpData::PlayRevealedCard {
                batch: RevealBatch::new(usize::MAX),
                offset: DeckOffset(0),
                trigger_on_play: true,
                enters_suspended: false,
            },
        ),
        (
            "PlayRevealedCardWithPayment (stale batch)",
            Box::new(|_| {}),
            crate::OpData::PlayRevealedCardWithPayment {
                batch: RevealBatch::new(usize::MAX),
                offset: DeckOffset(0),
                payment: Payment::PrintedCost { discount: 5 },
                trigger_on_play: true,
                enters_suspended: false,
            },
        ),
        (
            "TrashSelectedRevealed",
            Box::new(|_| {}),
            crate::OpData::TrashSelectedRevealed {
                batch: RevealBatch::new(usize::MAX),
                offsets: vec![DeckOffset(0)],
            },
        ),
        (
            "PlaceRevealedUnder",
            Box::new(|_| {}),
            crate::OpData::PlaceRevealedUnder {
                batch: RevealBatch::new(usize::MAX),
                offsets: vec![DeckOffset(0)],
                host: 10,
                below_top: false,
            },
        ),
        (
            "PlaceRevealedOnSecurity",
            Box::new(|_| {}),
            crate::OpData::PlaceRevealedOnSecurity {
                batch: RevealBatch::new(usize::MAX),
                offsets: vec![DeckOffset(0)],
            },
        ),
        (
            "DigivolveRevealed",
            Box::new(|_| {}),
            crate::OpData::DigivolveRevealed {
                batch: RevealBatch::new(usize::MAX),
                offset: DeckOffset(0),
                target: 10,
            },
        ),
        (
            "Delete",
            Box::new(|_| {}),
            crate::OpData::Delete { iid: 10 },
        ),
        (
            "DeleteWithFacts level",
            Box::new(|_| {}),
            crate::OpData::DeleteWithFacts {
                iid: 10,
                read: DeletedFactKind::Level,
            },
        ),
        (
            "Suspend",
            Box::new(|_| {}),
            crate::OpData::Suspend { iid: 10 },
        ),
        (
            "SuspendForDigisorption",
            Box::new(|_| {}),
            crate::OpData::SuspendForDigisorption { iid: 10 },
        ),
        (
            "ReturnToHand",
            Box::new(|_| {}),
            crate::OpData::ReturnToHand { iid: 10 },
        ),
        (
            "ReturnToDeckBottom",
            Box::new(|_| {}),
            crate::OpData::ReturnToDeckBottom {
                iid: 10,
                top: false,
            },
        ),
        (
            "DeDigivolve",
            Box::new(|_| {}),
            crate::OpData::DeDigivolve { iid: 10, max: 1 },
        ),
        (
            "TrashTopDigivolution",
            Box::new(|_| {}),
            crate::OpData::TrashTopDigivolution { iid: 10, count: 1 },
        ),
        (
            "TrashBottomDigivolution",
            Box::new(|_| {}),
            crate::OpData::TrashBottomDigivolution {
                iid: 10,
                count: Declared::Fixed(1),
            },
        ),
        // The player-chosen sibling reports `Failed` on the same whole-stack immunity
        // (its own blocked case — every picked card guarded — lives in `chosen_pile_trash_tests`).
        (
            "TrashChosenDigivolution",
            Box::new(|_| {}),
            crate::OpData::TrashChosenDigivolution {
                iid: 10,
                count: Declared::Fixed(1),
                digiburst: true,
                selected: None,
            },
        ),
        (
            "TrashDigivolutionAt",
            Box::new(|_| {}),
            crate::OpData::TrashDigivolutionAt {
                iid: 10,
                stack_indices: vec![0]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(10, position))
                    .collect(),
                count: None,
            },
        ),
        (
            "TrashTopOfStack",
            Box::new(|_| {}),
            crate::OpData::TrashTopOfStack { iid: 10 },
        ),
        (
            "ReturnDigivolutionCardsToDeckBottom (no valid index)",
            Box::new(|_| {}),
            crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                order: PlacementOrder::Choose,
                host: 10,
                cards: crate::UnderCardSetData::Chosen(
                    vec![9]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(10, position))
                        .collect(),
                ),
            },
        ),
        (
            "FieldToSecurity",
            Box::new(|_| {}),
            crate::OpData::FieldToSecurity {
                iid: 10,
                top: true,
                face_up: false,
            },
        ),
        (
            "PlaceUnderAsDigivolution (immune source)",
            Box::new(|g| g.players[1].battle.push(inst(11, &["T-PLAIN"]))),
            crate::OpData::PlaceUnderAsDigivolution {
                source: 10,
                host: 11,
            },
        ),
        (
            "MindLink (host is not the controller's)",
            Box::new(|_| {}),
            crate::OpData::MindLink { tamer: 1, host: 10 },
        ),
        (
            "PlaceTrashCardsUnder (unknown host)",
            Box::new(|g| g.players[0].trash = vec!["T-FILL".into()]),
            crate::OpData::PlaceTrashCardsUnder {
                order: PlacementOrder::Choose,
                player: 0,
                host: 99,
                indices: vec![0],
                below_top: false,
            },
        ),
        (
            "PlaceHandCardUnderAsDigivolution (unknown host)",
            Box::new(|g| g.players[0].hand = vec!["T-FILL".into()]),
            crate::OpData::PlaceHandCardUnderAsDigivolution {
                host: 99,
                hand_index: 0,
                bottom: true,
            },
        ),
        (
            "BlindPlaceOpponentHandCardUnder (immune host)",
            Box::new(|g| g.players[1].hand = vec!["T-FILL".into()]),
            crate::OpData::BlindPlaceOpponentHandCardUnder { host: 10 },
        ),
        (
            "PlaceDigivolutionCardsOnSecurity (locked adder)",
            Box::new(|g| {
                g.no_effect_security_adds_for = Some(0);
                g.players[0].battle.push(inst(2, &["T-FILL", "T-PLAIN"]));
            }),
            {
                let card = crate::SelectedUnderCardData::test_selected(2, 0);
                crate::OpData::Simultaneous(
                    crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: card.host(),
                        cards: vec![card],
                        bottom: false,
                    },
                )
            },
        ),
        (
            // The switch choke refuses while the attack's target can't change
            // (§11-2-7-2/3, Q6081) — a §15-1-3 prohibition, so the op must not report `Took`.
            "SwitchAttackTarget (the attack's target can't change)",
            Box::new(|g| {
                g.current_attack = Some(crate::AttackStateData {
                    attack_id: 1,
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                    attacker_card: None,
                    target_card: None,
                    declared_target: Some(crate::AttackTargetData::Player),
                    declared_target_card: None,
                    ended: false,
                    piercing_pending: false,
                    by_execute: false,
                });
                // The lock is a live restriction on the ATTACKER, not an attack flag.
                if let Some(a) = g.players[0].battle.iter_mut().find(|i| i.iid == 1) {
                    a.buffs.push(Buff::rule(
                        BuffKind::Restrict(Restriction::AttackTargetChange),
                        crate::DurationData::ThisTurn,
                    ));
                }
            }),
            crate::OpData::SwitchAttackTarget {
                target: crate::AttackTargetData::Digimon(10),
            },
        ),
        (
            "PlayCardFromZone (play-locked)",
            Box::new(|g| {
                g.cant_play_digimon_by_effect = Some(0);
                g.players[0].trash = vec!["T-PLAIN".into()];
            }),
            crate::OpData::PlayCardFromZone {
                player: 0,
                zone: Zone::Trash,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
        ),
    ];
    let mut with_a_case: std::collections::HashSet<std::mem::Discriminant<Op>> =
        std::collections::HashSet::new();
    for (name, setup, op) in cases {
        assert!(
            matches!(&op, crate::OpData::Simultaneous(_))
                || matches!(blocking(&op), Blocking::GuardedWithACase),
            "{name}: has a case here, but the census says: {}",
            blocking(&op).detail()
        );
        assert!(
            matches!(&op, crate::OpData::Simultaneous(_))
                || with_a_case.insert(std::mem::discriminant(&op)),
            "{name}: two cases for the same op"
        );
        let mut g = p0_main();
        g.players[0].battle.push(inst(1, &["T-DELR"]));
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL", "T-SHIELD"]));
        setup(&mut g);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let applied = sim
            .apply_sequence(vec![op.clone()], Some(source), 0, 0)
            .expect("no pause");
        assert!(
            !applied.took_effect(0),
            "{name}: a blocked {op:?} must report Failed, got {:?}",
            applied.reports()
        );
        // And it must say WHY. `Failed` alone leaves the dry-run probe with a board
        // that did not move and no way to tell the player what stopped it.
        assert!(
            !sim.refusals.is_empty(),
            "{name}: a blocked {op:?} reported Failed without a reason"
        );
    }
    // The rest of the guarded ops have their blocked case in `typed_operation_result_tests` (its own
    // boards, its own reasons). Each is classified here as guarded-with-a-case, and no op has a
    // case in both lists.
    let typed_cases: std::collections::HashSet<std::mem::Discriminant<Op>> =
        super::typed_operation_result_tests::blocked_case_ops()
            .iter()
            .filter(|op| !matches!(op, crate::OpData::Simultaneous(_)))
            .map(std::mem::discriminant)
            .collect();
    for op in super::typed_operation_result_tests::blocked_case_ops() {
        assert!(
            matches!(&op, crate::OpData::Simultaneous(_))
                || matches!(blocking(&op), Blocking::GuardedWithACase),
            "{op:?}: has a typed result case, but the census says: {}",
            blocking(&op).detail()
        );
    }
    assert!(
        with_a_case.is_disjoint(&typed_cases),
        "an op has a blocked case in both lists"
    );
    with_a_case.extend(typed_cases);
    assert_eq!(
        with_a_case.len(),
        GUARDED_WITH_A_CASE,
        "the census promises {GUARDED_WITH_A_CASE} ops have a case; the two lists run {}",
        with_a_case.len()
    );
    // And the same ops on an UNSHIELDED target take effect — so the guard is checking blocks, not
    // a handler that says `Failed` for everything.
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELR"]));
    g.players[1]
        .battle
        .push(inst(10, &["T-FILL", "T-FILL", "T-PLAIN"]));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let applied = sim
        .apply_sequence(
            vec![
                crate::OpData::Suspend { iid: 10 },
                crate::OpData::TrashTopDigivolution { iid: 10, count: 1 },
                crate::OpData::Delete { iid: 10 },
            ],
            Some(source),
            0,
            0,
        )
        .expect("no pause");
    assert!(applied.took_effect(0), "suspend took");
    assert_eq!(applied.trashed_dv(10), 1);
    assert!(applied.took_effect(1), "the trash took (1 of 1)");
    assert!(applied.deleted(10), "the delete took");
    assert!(applied.cost_paid());
    assert!(
        sim.refusals.is_empty(),
        "nothing was blocked, so nothing refused: {:?}",
        sim.refusals
    );
}

/// The report itself is what `apply_sequence` returns — a plain batch of unblockable ops reads as
/// paid, and an empty batch is vacuously paid (the `Then` sugar relies on both).
#[test]
fn apply_sequence_reports_every_op_in_order() {
    let reg = Registry::new(vec![&FILL]);
    let mut g = p0_main();
    g.players[0].hand = vec!["T-FILL".into()];
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let applied = sim
        .apply_sequence(
            vec![
                crate::OpData::Draw { player: 0, n: 1 },
                crate::OpData::GainMemory {
                    player: 0,
                    delta: 1,
                },
                crate::OpData::TrashFromHand {
                    player: 0,
                    indices: vec![0],
                },
            ],
            None,
            0,
            0,
        )
        .expect("no pause");
    assert_eq!(applied.reports().len(), 3);
    assert!(applied.cost_paid());
    assert!(
        sim.apply_sequence(vec![], None, 0, 0)
            .expect("no pause")
            .cost_paid()
    );
}

// ═══════════════ : an op says what it did, and why it did not ═══════════════

/// Its DP can never be reduced (NEW-2 / BT3-105). A printed prohibition on the reduction itself,
/// NOT §15-15-5 immunity: nothing lands dormant, so there is nothing to become live later.
static DP_LOCKED: CardDef = CardDef {
    number: "T-DPLOCK",
    name: "Dplockmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Immune(Immunity::DpReduction)]),
    }],
    ..CardDef::EMPTY
};

/// A Tamer — no DP at all, so §2-5-3 refuses to modify it.
static NO_DP: CardDef = CardDef {
    number: "T-NODP",
    name: "Nodpmon",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// Whole-stack trash immunity against an opponent's effect (BT21-060 / Q4563).
static STACK_SHIELD: CardDef = CardDef {
    number: "T-STSH",
    name: "Stackshieldmon",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::DigivolutionTrashByEffects)]
        }),
    }],
    ..CardDef::EMPTY
};

/// One opponent-sourced op batch on a board holding `target` as p1's only Digimon. Returns the
/// op's own verdict, how many `DpChanged` facts the player was told about, and the settled board.
fn report_for(reg: &Registry, target: Instance, op: Op) -> (bool, usize, Game) {
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELR"]));
    g.players[1].battle.push(target);
    let (took, dp_events) = {
        let mut sim = Sim::new(&mut g, reg, &[]);
        let applied = sim
            .apply_sequence(
                vec![op],
                Some(EffectSource::effect("T-DELR", BoxIdx::Effect(0))),
                0,
                0,
            )
            .expect("no pause");
        let dp_events = sim
            .events
            .iter()
            .filter(|e| matches!(e, ClientEvent::DpChanged { .. }))
            .count();
        (applied.took_effect(0), dp_events)
    };
    (took, dp_events, g)
}

fn dp_op(iid: Iid, delta: i32) -> Op {
    crate::OpData::ModifyDp {
        iid,
        delta,
        duration: crate::DurationData::ThisTurn,
    }
}

/// `Op::ModifyDp` has three paths that change nothing, and reported `Took` on all of them — so
/// `crate::AppliedData::cost_paid()` was vacuously true for any effect that spends a DP change (§15-7-2).
#[test]
fn modify_dp_reports_failed_on_each_of_its_three_no_op_paths() {
    let reg = Registry::new(vec![&DELETER, &PLAIN, &DP_LOCKED, &NO_DP, &FILL]);

    // Each refusal is checked twice: the op's verdict to the ENGINE, and the `DpChanged` line to
    // the PLAYER. Both were unconditionally "it happened".

    // (a) §2-5-3: a card with no DP cannot be modified.
    let (took, dp_events, _) = report_for(&reg, inst(10, &["T-NODP"]), dp_op(10, -3000));
    assert!(!took, "(a) a Tamer has no DP to reduce");
    assert_eq!(dp_events, 0, "(a) and the player is told nothing changed");

    // The timed reduction is stored but does not affect DP during immunity.
    let (took, dp_events, g) = report_for(&reg, inst(10, &["T-DPLOCK"]), dp_op(10, -3000));
    assert!(!took, "(b) the printed prohibition blocked the reduction");
    assert_eq!(
        g.players[1].battle[0].buffs.len(),
        1,
        "the dormant reduction remains"
    );
    assert_eq!(dp_events, 0, "(b) and the log does not report a DP change");

    // (c) the target is not on the field at all.
    let (took, dp_events, _) = report_for(&reg, inst(10, &["T-PLAIN"]), dp_op(99, -3000));
    assert!(!took, "(c) no such instance");
    assert_eq!(dp_events, 0, "(c) nothing to report");

    // The controls: the same op on an ordinary target, and a GAIN on the DP-locked one (the
    // prohibition stops only a reduction) — a handler that answers `Failed` to everything, or one
    // that emits no event ever, would pass every assertion above.
    let (took, dp_events, g) = report_for(&reg, inst(10, &["T-PLAIN"]), dp_op(10, -3000));
    assert!(took, "an ordinary reduction still takes effect");
    assert_eq!(g.players[1].battle[0].buffs.len(), 1, "and lands its buff");
    assert_eq!(dp_events, 1, "and the player IS told about it");
    let (took, dp_events, _) = report_for(&reg, inst(10, &["T-DPLOCK"]), dp_op(10, 3000));
    assert!(
        took,
        "a GAIN is not a reduction (NEW-2 stops only `delta < 0`)"
    );
    assert_eq!(dp_events, 1, "and it is reported");
}

/// DP-specific immunity does not block original-information changes (§15-12-2).
#[test]
fn a_base_dp_override_reports_only_eligible_targets() {
    let reg = Registry::new(vec![&DELETER, &PLAIN, &DP_LOCKED, &NO_DP, &FILL]);
    let base_dp = |iid: Iid, value: i32| crate::OpData::SetBaseDp {
        iid,
        value,
        duration: crate::DurationData::ThisTurn,
    };
    let (took, dp_events, g) = report_for(&reg, inst(10, &["T-DPLOCK"]), base_dp(10, 1000));
    assert!(took);
    assert_eq!(g.players[1].battle[0].buffs.len(), 1);
    assert_eq!(crate::effective_dp(&g, &reg, 10), 1000);
    assert_eq!(dp_events, 1);

    // (b) §2-5-3: a card with no DP has no base to override.
    let (_, dp_events, g) = report_for(&reg, inst(10, &["T-NODP"]), base_dp(10, 1000));
    assert!(
        g.players[1].battle[0].buffs.is_empty(),
        "(b) nothing landed"
    );
    assert_eq!(dp_events, 0, "(b) and nothing is announced");

    // (c) the target is not on the field at all.
    let (_, dp_events, _) = report_for(&reg, inst(10, &["T-PLAIN"]), base_dp(99, 1000));
    assert_eq!(dp_events, 0, "(c) nothing to report");

    // The controls, both ways: a RAISE on the locked card is not a reduction and is announced, and
    // so is an ordinary override — a handler that never emitted would pass everything above.
    let (_, dp_events, g) = report_for(&reg, inst(10, &["T-DPLOCK"]), base_dp(10, 9000));
    assert_eq!(g.players[1].battle[0].buffs.len(), 1, "a raise lands");
    assert_eq!(dp_events, 1, "and the player IS told");
    let (_, dp_events, _) = report_for(&reg, inst(10, &["T-PLAIN"]), base_dp(10, 1000));
    assert_eq!(dp_events, 1, "an ordinary override is announced too");
}

/// The seventh stack-trash handler could not ask whose effect was trashing — its signature carried
/// no `source`, so `immune_to_stack_trash` (an opponent-scoped question) was unreachable from it,
/// and it trashed regardless while six siblings asked. No handler asks now: the checkpoint does,
/// which is why this passes with a handler that takes neither a `source` nor a `controller`.
#[test]
fn the_face_down_digivolution_trash_asks_whose_effect_is_trashing() {
    let reg = Registry::new(vec![&DELETER, &PLAIN, &STACK_SHIELD, &FILL]);

    let mut shielded = inst(10, &["T-STSH"]);
    shielded.set_facedown_digivolution(vec!["T-FILL".into()]);
    let (took, _, g) = report_for(
        &reg,
        shielded,
        crate::OpData::TrashBottomFacedownDigivolution { iid: 10 },
    );
    assert!(!took, "an opponent's effect can't trash the shielded stack");
    assert_eq!(
        g.players[1].battle[0].facedown_digivolution().len(),
        1,
        "and the card is still there"
    );

    // The control: an unshielded target still loses its bottom face-down card.
    let mut plain = inst(10, &["T-PLAIN"]);
    plain.set_facedown_digivolution(vec!["T-FILL".into()]);
    let (took, _, g) = report_for(
        &reg,
        plain,
        crate::OpData::TrashBottomFacedownDigivolution { iid: 10 },
    );
    assert!(took, "an unshielded stack is trashed as before");
    assert!(g.players[1].battle[0].facedown_digivolution().is_empty());
}

// ═══════════ : the refusal channel — what it carries, and what it may not touch ═══════════

/// Apply `ops` as p0's `T-DELR` effect on a board `setup` prepared, and hand back every
/// [`Refusal`] the run recorded plus the settled board. The `Sim` field is read directly on
/// purpose: the channel must be observable exactly where it is written, so a test cannot pass by
/// agreeing with a second copy of the same derivation.
fn refusals_of(
    reg: &Registry,
    setup: impl Fn(&mut Game),
    ops: Vec<Op>,
    answers: &[Answer],
) -> (Vec<Refusal>, Game) {
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELR"]));
    setup(&mut g);
    let recorded = {
        let mut sim = Sim::new(&mut g, reg, answers);
        sim.apply_sequence(
            ops,
            Some(EffectSource::effect("T-DELR", BoxIdx::Effect(0))),
            0,
            0,
        )
        .expect("no pause");
        sim.refusals.clone()
    };
    (recorded, g)
}

/// A `T-PLAIN` on p1's field as iid 10 — the ordinary target most cases refuse over.
fn plain_target(g: &mut Game) {
    g.players[1].battle.push(inst(10, &["T-PLAIN"]));
}

/// Every [`FailReason`] is reached by a real refusal, and each one names the case it belongs to.
/// The list is the type's whole membership: a variant nothing here produces is a variant no line
/// distinguishes, which is the shape this channel exists to keep out.
///
/// Completeness is checked against [`FailReason::ALL`], which is GENERATED from the declaration.
/// It used to be checked against a hand-written count compared with this test's own hand-written
/// case list — two numbers that agreed with each other and with nothing else, so
/// `LevelFloor` was added to the type while the test went on reporting "one case per variant".
/// A test that promises a membership must read that membership from the type.
#[test]
fn every_fail_reason_names_a_refusal_that_really_happens() {
    let reg = Registry::new(vec![&DELETER, &PLAIN, &DP_LOCKED, &NO_DP, &EVADER, &FILL]);
    type Setup = Box<dyn Fn(&mut Game)>;
    /// A name, the board it needs, the ops to run, the answers they will ask for, and the one
    /// refusal the run must record.
    type Case = (&'static str, Setup, Vec<Op>, &'static [Answer], Refusal);
    let cases: Vec<Case> = vec![
        (
            "Immune — a printed \"can't have its DP reduced\" (NEW-2 / BT3-105)",
            Box::new(|g| g.players[1].battle.push(inst(10, &["T-DPLOCK"]))),
            vec![dp_op(10, -3000)],
            &[],
            Refusal::new(Some(10), FailReason::Immune),
        ),
        (
            "Prohibited — a `Restriction::Suspend` on the target (§15-1-3)",
            Box::new(|g| {
                let mut i = inst(10, &["T-PLAIN"]);
                i.buffs.push(Buff::rule(
                    BuffKind::Restrict(Restriction::Suspend),
                    crate::DurationData::ThisTurn,
                ));
                g.players[1].battle.push(i);
            }),
            vec![crate::OpData::Suspend { iid: 10 }],
            &[],
            Refusal::new(Some(10), FailReason::Prohibited),
        ),
        (
            "Prevented — the owner pays ＜Evade＞ to keep it (§16-22)",
            Box::new(|g| g.players[1].battle.push(inst(10, &["T-EVA"]))),
            vec![crate::OpData::Delete { iid: 10 }],
            &[Answer::Bool(true)],
            Refusal::new(Some(10), FailReason::Prevented),
        ),
        (
            "PlayerLocked — the ADDER can't put cards into security (BT9-103, Q1908)",
            Box::new(|g| {
                g.no_effect_security_adds_for = Some(0);
                g.players[0].battle.push(inst(2, &["T-FILL", "T-PLAIN"]));
            }),
            vec![{
                let card = crate::SelectedUnderCardData::test_selected(2, 0);
                crate::OpData::Simultaneous(
                    crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: card.host(),
                        cards: vec![card],
                        bottom: false,
                    },
                )
            }],
            &[],
            Refusal::new(None, FailReason::PlayerLocked),
        ),
        (
            // NOT `Op::ModifyDp`: its §2-5-3 gate answers first for an iid that is not on the
            // board at all, so its own "target gone" arm is shadowed (see `op_modify_dp`).
            "Gone — no such instance on the board",
            Box::new(plain_target),
            vec![crate::OpData::Suspend { iid: 99 }],
            &[],
            Refusal::new(Some(99), FailReason::Gone),
        ),
        (
            "NothingToActOn — the face-down digivolution pile is empty",
            Box::new(plain_target),
            vec![crate::OpData::TrashBottomFacedownDigivolution { iid: 10 }],
            &[],
            Refusal::new(Some(10), FailReason::NothingToActOn),
        ),
        (
            // Two cards, so this is not "nothing to give up": the walk stops on the TOP card's
            // level, the half of §16-12 the player has to be told about separately.
            "LevelFloor — §16-12, a 2-card stack whose top is already Lv.3",
            Box::new(|g| g.players[1].battle.push(inst(10, &["T-PLAIN", "T-FILL"]))),
            vec![crate::OpData::DeDigivolve { iid: 10, max: 1 }],
            &[],
            Refusal::new(Some(10), FailReason::LevelFloor),
        ),
        (
            // The host is on the board and holds its stack; what is empty is its OWNER's hand.
            "NothingToPlace — the blind place-under has no card to take",
            Box::new(plain_target),
            vec![crate::OpData::BlindPlaceOpponentHandCardUnder { host: 10 }],
            &[],
            Refusal::new(Some(10), FailReason::NothingToPlace),
        ),
        (
            "NoChange — it is already suspended",
            Box::new(|g| {
                let mut i = inst(10, &["T-PLAIN"]);
                i.suspended = true;
                g.players[1].battle.push(i);
            }),
            vec![crate::OpData::Suspend { iid: 10 }],
            &[],
            Refusal::new(Some(10), FailReason::NoChange),
        ),
        (
            "NotEligible — §2-5-3, a Tamer has no DP to modify",
            Box::new(|g| g.players[1].battle.push(inst(10, &["T-NODP"]))),
            vec![dp_op(10, -3000)],
            &[],
            Refusal::new(Some(10), FailReason::NotEligible),
        ),
        (
            "NoContext — nothing is attacking, so there is no target to switch",
            Box::new(plain_target),
            vec![crate::OpData::SwitchAttackTarget {
                target: crate::AttackTargetData::Player,
            }],
            &[],
            Refusal::new(None, FailReason::NoContext),
        ),
        (
            "Malformed — an out-of-range player id (a B1 guard, not a rule)",
            Box::new(plain_target),
            vec![crate::OpData::PlayCardFromZone {
                player: 5,
                zone: Zone::Hand,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: false,
                then_grant: None,
                enters_suspended: false,
            }],
            &[],
            Refusal::new(None, FailReason::Malformed),
        ),
    ];
    let mut seen: Vec<FailReason> = Vec::new();
    for (name, setup, ops, answers, want) in cases {
        let (got, _) = refusals_of(&reg, setup, ops, answers);
        assert_eq!(got, vec![want], "{name}");
        seen.push(want.reason);
    }
    // The control: an op that DOES what it says records nothing, so none of the above passed by
    // a channel that fires on every op.
    let (got, g) = refusals_of(&reg, plain_target, vec![dp_op(10, -3000)], &[]);
    assert!(got.is_empty(), "a reduction that landed refuses nothing");
    assert_eq!(g.players[1].battle[0].buffs.len(), 1, "and it did land");
    for reason in FailReason::ALL {
        assert!(
            seen.contains(reason),
            "no case above produces {reason:?} — a variant this test cannot reach is a refusal \
             nothing in the engine distinguishes"
        );
    }
    assert_eq!(
        seen.len(),
        FailReason::ALL.len(),
        "one case per variant, and none of them covered twice"
    );
}

/// A refusal may only wear a player-facing sentence that means what the refusing line meant.
///
/// The blind place-under refuses when the HOST OWNER's HAND is empty — a fact about that hand,
/// not about the host's digivolution cards. While it recorded `NothingToActOn` it inherited that
/// variant's display mapping, so the sentence the probe would have drawn on the target
/// was "No digivolution cards" — about a Digimon whose stack the op never looked at. No shipped
/// card reached it (their authors pre-guard the empty hand), which is why it stayed invisible.
#[test]
fn an_empty_hand_is_never_reported_as_a_missing_digivolution_card() {
    let reg = Registry::new(vec![&DELETER, &PLAIN, &FILL]);
    // A host carrying a digivolution card, so the old sentence would not merely be off-target —
    // it would be false about this board.
    let (got, _) = refusals_of(
        &reg,
        |g| {
            assert!(g.players[1].hand.is_empty(), "the HAND is what is empty");
            g.players[1].battle.push(inst(10, &["T-FILL", "T-PLAIN"]));
        },
        vec![crate::OpData::BlindPlaceOpponentHandCardUnder { host: 10 }],
        &[],
    );
    assert_eq!(
        got,
        vec![Refusal::new(Some(10), FailReason::NothingToPlace)],
        "the empty hand is recorded as its own reason"
    );
    assert_eq!(
        NoEffectReason::from_fail(FailReason::NothingToPlace),
        None,
        "which carries no player-facing sentence at all — an unmapped refusal shows nothing, \
         and showing nothing is the honest answer"
    );
    // The control: the mapping still says what it says for the refusal that really does mean
    // "this target holds no digivolution card". The fix is about which refusals reach that
    // sentence, not about the sentence.
    assert_eq!(
        NoEffectReason::from_fail(FailReason::NothingToActOn),
        Some(NoEffectReason::NothingToPeel)
    );
}

/// The channel is display-only, and that is checked in the two directions it could fail.
///
/// (1) Nothing in a [`Continuation`] carries a refusal, and a run restored from one re-derives the
///     identical list — so a resumed action can neither read the earlier pass's refusals nor
///     notice that they are missing.
/// (2) Emptying the channel MID-RUN leaves the rest of the run byte-identical. That is the
///     "populated or not" comparison: the second half of the second run resolves with the first
///     half's refusals gone, and reaches the same board and the same events.
#[test]
fn the_refusal_channel_cannot_influence_what_happens() {
    let reg = Registry::new(vec![&DEL_THEN, &DELETER, &IMMUNE, &PLAIN, &FILL]);

    // ── (1) not in the continuation, and re-derived identically on replay ──
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELTHEN"]));
    g.players[1].battle.push(inst(10, &["T-IMM"]));
    let (mut e, r) = engine_main(&reg, g, 1);
    assert_eq!(r, StepResult::AwaitDecision, "paused on the target pick");
    let cont = serde_json::to_string(&e.snapshot()).expect("continuation serializes");
    for absent in [
        "reason",
        "refusal",
        "Immune",
        "NothingToActOn",
        "NotEligible",
        "PlayerLocked",
    ] {
        assert!(
            !cont.contains(absent),
            "a Continuation must carry no refusal — found {absent:?}"
        );
    }
    let mut restored = Engine::restore(
        serde_json::from_str(&cont).expect("continuation round-trips"),
        &reg,
    );
    restored.answer_choice(Answer::Iids(vec![10]));
    e.answer_choice(Answer::Iids(vec![10]));
    assert!(
        e.refusals()
            .contains(&Refusal::new(Some(10), FailReason::Immune)),
        "the immune target refused the deletion: {:?}",
        e.refusals()
    );
    assert_eq!(
        serde_json::to_string(e.committed()).expect("board"),
        serde_json::to_string(restored.committed()).expect("board"),
        "the replayed board is byte-identical"
    );
    assert_eq!(e.events(), restored.events(), "and so are its events");
    assert_eq!(
        e.refusals(),
        restored.refusals(),
        "and the refusals are re-derived, not carried"
    );

    // ── (2) the same run with the channel emptied halfway ──
    let board = || {
        let mut g = p0_main();
        g.players[0].battle.push(inst(1, &["T-DELR"]));
        g.players[1].battle.push(inst(10, &["T-IMM"]));
        g.players[1].battle.push(inst(11, &["T-PLAIN"]));
        g
    };
    // Batch 1 refuses three different ways; batch 2 changes the board in three visible ones.
    let refusing = vec![
        crate::OpData::Delete { iid: 10 },
        dp_op(99, -3000),
        crate::OpData::TrashBottomFacedownDigivolution { iid: 11 },
    ];
    let acting = vec![
        crate::OpData::Suspend { iid: 11 },
        dp_op(11, -1000),
        crate::OpData::Draw { player: 0, n: 1 },
    ];
    let src = Some(EffectSource::effect("T-DELR", BoxIdx::Effect(0)));
    let run = |drain: bool| {
        let mut g = board();
        let (events, drained) = {
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_sequence(refusing.clone(), src, 0, 0)
                .expect("no pause");
            let drained = if drain {
                sim.take_refusals()
            } else {
                Vec::new()
            };
            sim.apply_sequence(acting.clone(), src, 0, 0)
                .expect("no pause");
            (sim.events.clone(), drained)
        };
        (serde_json::to_string(&g).expect("board"), events, drained)
    };
    let (kept_board, kept_events, _) = run(false);
    let (drained_board, drained_events, drained) = run(true);
    assert_eq!(drained.len(), 3, "batch 1 really did fill the channel");
    assert_eq!(
        kept_board, drained_board,
        "the board does not depend on the channel still holding batch 1's refusals"
    );
    assert_eq!(kept_events, drained_events, "nor do the events");
}

/// The reason reaches the dry-run probe by the route the probe uses: clone the paused engine,
/// answer it with one candidate, read the TAIL past the mark. `refusals()` is the third list it
/// can now read, and the only one that can say WHY picking the immune candidate will do nothing.
///
/// The hand-rolled tail below is only valid because this board's answer commits and STOPS: a run
/// that commits and then pauses again moves its refusals to `completed_steps()` and empties the
/// accessor, which is why the real probe spans both (`Engine::whole_run`,).
#[test]
fn a_probe_run_can_read_why_a_candidate_would_do_nothing() {
    let reg = Registry::new(vec![&DELETER, &IMMUNE, &PLAIN, &FILL]);
    let mut g = p0_main();
    g.players[0].battle.push(inst(1, &["T-DELR"]));
    g.players[1].battle.push(inst(10, &["T-IMM"]));
    g.players[1].battle.push(inst(11, &["T-PLAIN"]));
    let (e, r) = engine_main(&reg, g, 1);
    assert_eq!(r, StepResult::AwaitDecision);
    let options = match e.decision().expect("paused").kind.selection_kind() {
        DecisionKind::ChooseDigimon { options, .. } => options.clone(),
        other => panic!("expected the target pick, got {other:?}"),
    };
    assert_eq!(options.len(), 2, "both opponents are legal targets");
    // The probe's own bookkeeping: everything past this mark is what the candidate caused.
    let mark = e.refusals().len();
    let mut why = Vec::new();
    for opt in &options {
        let mut probe = Engine::restore_without_frames(e.snapshot(), &reg);
        probe.answer_choice(Answer::Iids(vec![*opt]));
        why.push(probe.refusals().get(mark..).unwrap_or(&[]).to_vec());
    }
    assert_eq!(
        why[0],
        vec![Refusal::new(Some(10), FailReason::Immune)],
        "picking the immune one does nothing, and the probe can say why"
    );
    assert!(
        why[1].is_empty(),
        "picking the ordinary one deletes it — nothing refused: {:?}",
        why[1]
    );
    // Is what connected the two: the probe reads exactly the refusals gathered above and
    // turns the one naming the immune candidate into the marker a player sees. It stated the
    // reason ONLY where a refusal named the option — the ordinary target refuses nothing, so it
    // carries no marker.
    let warnings = e.probe_choice_warnings();
    assert_eq!(
        warnings
            .iter()
            .filter_map(|w| match w.kind {
                WarningKind::NoEffect(r) => Some((w.option, r)),
                _ => None,
            })
            .collect::<Vec<_>>(),
        vec![(Some(0), NoEffectReason::Immune)],
    );
}

#[test]
fn deletion_facts_follow_immediate_reactions_and_exclude_nested_sacrifices() {
    fn read_deletion(ctx: &Ctx, read: DeletedFactKind) -> RunResult {
        Ok(crate::OutcomeData::then_sequence(
            vec![crate::OpData::DeleteWithFacts {
                iid: ctx.game.test_reference(10),
                read,
            }],
            move |ctx, applied| {
                // This sentinel must precede the outer receipt's early return.
                if applied.deleted(ctx.game.test_reference(11))
                    || applied.deleted_facts(ctx.game.test_reference(11)).is_some()
                {
                    return Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: 0,
                        n: 3,
                    }]));
                }
                let Some(facts) = applied.deleted_facts(ctx.game.test_reference(10)) else {
                    return Ok(
                        if applied.deleted(ctx.game.test_reference(10))
                            || applied.took_effect(0)
                            || applied.count(0) != 0
                        {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                player: 0,
                                n: 4,
                            }])
                        } else {
                            crate::OutcomeData::Nothing
                        },
                    );
                };
                let card = applied
                    .departed_card(ctx.game.test_reference(10))
                    .expect("actual deleted card");
                assert!(card.is_digimon);
                assert_eq!(card.owner, 1);
                match facts.fact {
                    DeletedFact::Level(level) => assert_eq!(card.level, level),
                    DeletedFact::PlayCost(cost) => assert_eq!(card.play_cost, cost),
                }
                assert!(
                    applied.departed_card(ctx.game.test_reference(11)).is_none(),
                    "nested sacrifice belongs to its own receipt"
                );
                let amount = match (read, facts.fact) {
                    (DeletedFactKind::Level, DeletedFact::Level(level)) => level.map(i32::from),
                    (DeletedFactKind::PlayCost, DeletedFact::PlayCost(cost)) => cost,
                    _ => {
                        return Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: 0,
                            n: 5,
                        }]));
                    }
                };
                let mut ops = Vec::new();
                if applied.deleted(ctx.game.test_reference(10))
                    && applied.deleted_count() == 1
                    && applied.count(0) == 1
                    && applied.cost_paid()
                {
                    ops.push(crate::OpData::Draw {
                        player: 0,
                        n: if amount.is_some() { 1 } else { 2 },
                    });
                }
                if let Some(delta) = amount {
                    ops.push(crate::OpData::GainMemory { player: 0, delta });
                }
                Ok(crate::OutcomeData::Sequence(ops))
            },
        ))
    }
    static LEVEL_READER: CardDef = CardDef {
        number: "T-LEVEL-READER",
        name: "Level reader",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| read_deletion(ctx, DeletedFactKind::Level),
            },
        )],
        ..CardDef::EMPTY
    };
    static COST_READER: CardDef = CardDef {
        number: "T-COST-READER",
        name: "Cost reader",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| read_deletion(ctx, DeletedFactKind::PlayCost),
            },
        )],
        ..CardDef::EMPTY
    };
    static MISSING: CardDef = CardDef {
        number: "T-FACT-MISSING",
        card_type: CardType::Digimon,
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static CHANGING: CardDef = CardDef {
        number: "T-FACT-CHANGING",
        name: "Changing",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        effects: &[Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyPlayCost {
                            iid: ctx.self_iid.clone().expect("subject"),
                            delta: 3,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![
        &LEVEL_READER,
        &COST_READER,
        &CHANGING,
        &MISSING,
        &PREVENT_BY_SAC,
        &IMMUNE,
        &MOVER,
        &PLAIN,
        &FILL,
    ]);
    for reader in [&LEVEL_READER, &COST_READER] {
        for target in [
            "T-FACT-CHANGING",
            "T-PLAIN",
            "T-FACT-MISSING",
            "T-PREVSAC",
            "T-IMM",
            "T-MOVER",
        ] {
            let mut g = p0_main();
            g.memory = 1;
            g.players[0].battle.push(inst(1, &[reader.number]));
            g.players[1].battle.push(inst(10, &[target]));
            g.players[1].battle.push(inst(11, &["T-PLAIN"]));
            let (mut e, r) = engine_main(&reg, g, 1);
            drive(&mut e, r, true, |o| vec![o[0]]);
            let deleted = matches!(target, "T-FACT-CHANGING" | "T-PLAIN" | "T-FACT-MISSING");
            let amount = match target {
                "T-FACT-CHANGING" if reader.number == COST_READER.number => 7,
                "T-FACT-CHANGING" | "T-PLAIN" => 4,
                _ => 0,
            };
            assert_eq!(
                e.committed().memory,
                1 + amount,
                "{}, {target}",
                reader.number
            );
            assert_eq!(
                e.committed().players[0].hand.len(),
                if target == MISSING.number {
                    2
                } else {
                    usize::from(deleted)
                },
                "{}, {target}",
                reader.number
            );
            assert_eq!(
                e.events()
                    .iter()
                    .filter(|event| matches!(event,
                ClientEvent::Deleted { card, .. } if card.iid == Some(10)))
                    .count(),
                usize::from(deleted)
            );
            if target == "T-PREVSAC" {
                assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
                assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 11));
            }
        }
    }
}

#[test]
fn owned_play_payment_shortfall_retains_the_slot_for_remainder() {
    static CARD: CardDef = CardDef {
        number: "T-OWNED-PAID",
        name: "Owned paid card",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&CARD]);
    for payment in [Payment::PrintedCost { discount: 5 }, Payment::WithoutPaying] {
        let mut game = Game::new();
        game.memory = -8;
        game.next_iid = 10;
        game.players[0].deck = vec![CARD.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let begin = sim
            .apply_sequence(
                vec![crate::OpData::BeginReveal { player: 0, n: 1 }],
                None,
                0,
                0,
            )
            .unwrap();
        let batch = begin.reveal_batch(0).expect("owned reveal");
        let result = sim
            .apply_sequence(
                vec![crate::OpData::PlayRevealedCardWithPayment {
                    batch,
                    offset: DeckOffset(0),
                    payment,
                    trigger_on_play: true,
                    enters_suspended: false,
                }],
                None,
                0,
                0,
            )
            .unwrap();
        let free = payment == Payment::WithoutPaying;
        assert_eq!(result.played(), if free { vec![10] } else { Vec::new() });
        assert_eq!(result.cost_paid(), free);
        assert_eq!(
            sim.game.memory, -8,
            "neither a failed nor a waived payment moves memory"
        );
        assert_eq!(sim.game.players[0].battle.len(), usize::from(free));
        sim.apply_sequence(vec![crate::OpData::TrashRevealed { batch }], None, 0, 0)
            .unwrap();
        assert_eq!(sim.game.players[0].trash.len(), usize::from(!free));
        assert!(sim.game.players[0].deck.is_empty());
        assert!(sim.game.players[0].hand.is_empty());
        assert!(sim.game.owned_reveals.is_empty());
    }
}

#[test]
fn declared_payment_quantity_controls_the_runner_and_keeps_components_separate() {
    static PICK: PromptRef = PromptRef::new("Return", "戻す", "返回", "返回");
    const RETURN_EXACT: CostPart = CostPart::ReturnDigivolutionToDeck {
        host: CostPlacementHost::This,
        accept: |_| true,
        count: CostCardCount::Exact(2),
        distinct_names: false,
        auto_all: false,
        prompt: &PICK,
    };
    const RETURN_UP_TO: CostPart = CostPart::ReturnDigivolutionToDeck {
        host: CostPlacementHost::This,
        accept: |_| true,
        count: CostCardCount::UpTo(2),
        distinct_names: false,
        auto_all: false,
        prompt: &PICK,
    };
    static BENEFIT: EffectStage = EffectStage::Process(|ctx, input| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::GainMemory {
                player: ctx.controller,
                delta: input.paid().unwrap().applied().count(0) as i32,
            },
        ]))
    });
    static EXACT: EffectStage = EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(RETURN_EXACT),
        benefit: &BENEFIT,
    });
    static UP_TO: EffectStage = EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(RETURN_UP_TO),
        benefit: &BENEFIT,
    });
    static TWO_PARTS: EffectStage = EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::Prepared(IndependentCosts::test_pair(
            RETURN_UP_TO,
            CostPart::PayMemory { amount: 1 },
        )),
        benefit: &BENEFIT,
    });
    static CARD: CardDef = CardDef {
        number: "T-COUNTED-PAYMENT",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[
            Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &EXACT,
                },
            ),
            Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &UP_TO,
                },
            ),
            Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &TWO_PARTS,
                },
            ),
        ],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&CARD]);
    for (effect, actual, other_cost, expected) in [
        (0, 1, None, 0),
        (1, 1, None, 0),
        (1, 2, None, 2),
        (1, 0, None, 0),
        (2, 2, Some(false), 0),
        (2, 1, Some(true), 0),
        (2, 2, Some(true), 2),
    ] {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(inst(1, &[CARD.number, CARD.number, CARD.number]));
        let answers = [Answer::Indices(vec![0, 1])];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        let site = crate::sim::RunSite::new(
            &CARD.effects[effect],
            Some(1),
            Some(CARD.number.into()),
            0,
            crate::LiveEvent::TurnEnded,
        );
        let outcome = sim.run_at(&site).unwrap();
        let mut reports = vec![crate::OpReportData::dv_removed(1, 2, actual)];
        if let Some(paid) = other_cost {
            reports.push(if paid {
                crate::OpReportData::Took
            } else {
                crate::OpReportData::Failed
            });
        }
        let applied = crate::AppliedData::from_reports(reports);
        let mut calls = 0;
        let mut received = 0;
        sim.resolve_body(outcome, &site, |_, ops| {
            calls += 1;
            if calls == 1 {
                return Ok(applied.clone());
            }
            let [crate::OpData::GainMemory { delta, .. }] = ops.as_slice() else {
                panic!("expected the benefit, got {ops:?}");
            };
            received += *delta;
            Ok(crate::AppliedData::from_reports(vec![
                crate::OpReportData::Took,
            ]))
        })
        .unwrap();
        assert_eq!(
            received, expected,
            "effect {effect}, actual {actual}, other cost {other_cost:?}"
        );
        assert_eq!(calls, if expected > 0 { 2 } else { 1 });
    }
}
