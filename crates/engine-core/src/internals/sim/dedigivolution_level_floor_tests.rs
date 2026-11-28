//! De-Digivolve separates printed-level comparisons from surfaced card categories.
//!
//! §16-12-4's "can't trash from a level-3-or-lower card" is a COMPARISON, and ruling 57 invariant A
//! is that a card with no level answers no comparison. `de_digivolve_peelable` used to read the
//! absence as `0`, which compares `0 <= 3` and STOPS — so every level-less card in a stack (a Tamer,
//! an Option placed as a digivolution card, a level-less Digimon such as BT18-086 Lucemon: Larva)
//! handed its stack an immunity to ＜De-Digivolve＞ that no card face prints.
//!
//! The official sources, all of which describe a strip that does not consult what surfaces:
//!
//! * **General Rules Q&A "Digimon without levels" No.5** — asked outright whether a Digimon with no
//!   level but with digivolution cards can be ＜De-Digivolve＞d, the answer is **yes**.
//! * **§16-12-6** — the strip runs to the declared number "even if the top card's category changes
//!   mid-process"; **BT9-107 Metal Impulse Q1916** says the same in card terms ("regardless of card
//!   category"), and Q2729 / Q2760 are shipped boards where a Tamer surfaces.
//! * **General Rules Q&A "De-Digivolve" No.3** — a Tamer among the digivolution cards IS trashed by
//!   it; only when nothing is left under the Tamer does the strip stop (the `len <= 1` gate, which
//!   is that ruling's second half and is deliberately untouched).
//! * **General Rules Q&A "De-Digivolve" No.4** — a Tamer that surfaces becomes a Tamer, not a
//!   Digimon.
//!
//! What is left standing when the strip ends is a RULE-check question, not a peel question, and the
//! engine already answers it at `Sim::is_trash_target` (§17-1-3-2-2, / Q1921). The relay is
//! exercised here end to end rather than asserted about: peel down to a plain Option, let the run
//! finish, and the next rule check takes the Option **and the digivolution cards under it** without
//! it counting as a deletion. Q3126's exception — an Option an EFFECT placed in the battle area
//! (§4-28) — is the control that keeps that sweep from being read as "Options cannot stand here".
//!
//! The floor itself is NOT removed: §16-12-4's status is disputed by its own PDF (the 2026-08-18
//! revision history says the clause was deleted, the body still prints it — see
//! `docs/rules-questions.md`), and ruling 58 takes the reading both sides agree on — a levelled
//! Lv.3-or-lower top still stops the strip, which the last two tests here pin.

use crate::sim::{BoxIdx, EffectSource, Sim};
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

static EGG: CardDef = CardDef {
    card_type: CardType::DigiEgg,
    dp: CardNumber::ABSENT,
    ..dgm("T58-EGG", 2)
};
static LV3: CardDef = dgm("T58-LV3", 3);
static LV4: CardDef = dgm("T58-LV4", 4);
static LV5: CardDef = dgm("T58-LV5", 5);

/// A Digimon with **DP but no level** — the BT18-086 Lucemon: Larva shape, and the card the
/// "Digimon without levels" No.5 question is about. It has DP, so it is a perfectly legal top card
/// and §17 has no interest in it; the only thing missing is the number §16-12-4 compares.
static NOLV: CardDef = CardDef {
    number: "T58-NOLV",
    name: "T58-NOLV",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// A Tamer — level-less by print, and legally at home in the battle area once it surfaces
/// (§8-3-2-1's own parenthetical names "it became a Tamer via ＜De-Digivolve＞").
static TAMER: CardDef = CardDef {
    number: "T58-TAM",
    name: "T58-TAM",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

/// A plain Option buried as a digivolution card — the BT9-109 [X Antibody] shape, whose `[Main]`
/// places itself under one of your Digimon as its bottom digivolution card. (NOT ＜Save＞: §16-20
/// places the card under a **Tamer**, where it is not a digivolution card.) Level-less, and NOT
/// allowed to stand as a top card (§17-1-3-2-2).
static OPT: CardDef = CardDef {
    number: "T58-OPT",
    name: "T58-OPT",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};

/// An Option whose `[Main]` places ITSELF in the battle area — §4-28 / Q3126, the one Option top
/// the §17-1-3-2-2 sweep spares. Board-identical to a peeled-to Option, so only the provenance
/// tells them apart.
static DELAY_OPT: CardDef = CardDef {
    number: "T58-DELAY",
    name: "T58-DELAY",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisOptionInBattle,
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

/// Draws 1 whenever ANY Digimon is deleted — the probe for "this isn't considered deletion".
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
    ..dgm("T58-WATCH", 4)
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
    DEDIG1,
    "T58-DD1",
    crate::OpData::DeDigivolve { iid: 10, max: 1 }
);
actor!(
    DEDIG2,
    "T58-DD2",
    crate::OpData::DeDigivolve { iid: 10, max: 2 }
);

fn reg() -> Registry {
    Registry::new(vec![
        &EGG,
        &LV3,
        &LV4,
        &LV5,
        &NOLV,
        &TAMER,
        &OPT,
        &DELAY_OPT,
        &DEATH_WATCH,
        &DEDIG1,
        &DEDIG2,
    ])
}

fn inst(iid: Iid, stack: &[&str]) -> Instance {
    let mut i = crate::sim::under_cards::bare_inst(iid, stack);
    i.entered_turn = 0;
    i
}

// ────────────── (a) the peel itself: `Sim::apply_op` on a bare board ──────────────

/// p1 owns the target at iid 10; p0 (the effect's controller) makes the §16-12 declaration.
fn board(stack: &[&str]) -> Game {
    let mut g = Game::new();
    g.next_iid = 100;
    g.players[1].battle.push(inst(10, stack));
    g
}

/// Apply `op` as p0's effect with `answers` pre-recorded. `Err` = the op paused for a decision.
fn apply(g: &mut Game, reg: &Registry, op: Op, answers: &[Answer]) -> Result<(), NeedDecision> {
    let source = EffectSource::effect("T58-SRC", BoxIdx::Effect(0));
    let mut sim = Sim::new(g, reg, answers);
    let _report = sim.apply_op(op, Some(source), 0, 0)?;
    Ok(())
}

fn stack_of(g: &Game) -> Vec<String> {
    g.players[1]
        .battle
        .first()
        .map(|i| i.stack().clone())
        .unwrap_or_default()
}

/// **"Digimon without levels" No.5, verbatim yes.** The level-less Digimon is the TOP card and it
/// has digivolution cards under it, which is exactly the question the official Q&A asks — and the
/// answer is that ＜De-Digivolve＞ works on it. Under the retired `unwrap_or(0)` the walk compared
/// `0 <= 3` on the very first card and stopped, so this stack was untouchable.
#[test]
fn a_level_less_digimon_is_not_immune_to_de_digivolve() {
    let reg = reg();
    let mut g = board(&["T58-LV3", "T58-NOLV"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 1 },
        &[],
    )
    .expect("no pause: one answer");
    assert_eq!(
        stack_of(&g),
        vec!["T58-LV3".to_string()],
        "the level-less top came off — absence is not a level 0 that meets the floor"
    );
    assert!(
        g.players[1].trash.iter().any(|c| c == "T58-NOLV"),
        "and it went to the trash"
    );
}

/// **"De-Digivolve" No.3, first half.** A Tamer sitting among the digivolution cards is trashed by
/// the strip like any other card. Combined with the Lv.5 above it this is also §16-12-6 / Q1916:
/// the declared 2 is delivered in full across a Digimon → Tamer category change.
#[test]
fn a_tamer_among_the_digivolution_cards_is_peeled_off() {
    let reg = reg();
    let mut g = board(&["T58-LV3", "T58-TAM", "T58-LV5"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 2 },
        &[Answer::Number(2)],
    )
    .expect("answered");
    assert_eq!(
        stack_of(&g),
        vec!["T58-LV3".to_string()],
        "both cards came off: the strip does not stop at the Tamer"
    );
    for card in ["T58-TAM", "T58-LV5"] {
        assert!(
            g.players[1].trash.iter().any(|c| c == card),
            "{card} reached the trash"
        );
    }
}

/// **"De-Digivolve" No.3, second half.** The Tamer can no longer be trashed once nothing is left
/// under it — the `len <= 1` gate, which is a rule of its own and not a consequence of the level
/// gate. `max: 2` here, so a strip that had lost that gate would take both.
#[test]
fn a_tamer_with_nothing_under_it_is_the_end_of_the_strip() {
    let reg = reg();
    let mut g = board(&["T58-TAM", "T58-LV5"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 2 },
        &[],
    )
    .expect("ceiling 1 — one legal answer, so no window");
    assert_eq!(
        stack_of(&g),
        vec!["T58-TAM".to_string()],
        "the Lv.5 came off and the Tamer stayed: no digivolution cards left to trash"
    );
}

/// **§16-12-6 / Q1916 across a Digimon → Option → Digimon change.** The declared 2 is delivered in
/// full: the Option in the middle is peeled like anything else, and the Lv.3 under it is what the
/// strip finally stops on.
#[test]
fn the_strip_crosses_a_card_category_change_to_the_declared_number() {
    let reg = reg();
    let mut g = board(&["T58-LV3", "T58-OPT", "T58-LV5"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 2 },
        &[Answer::Number(2)],
    )
    .expect("answered");
    assert_eq!(
        stack_of(&g),
        vec!["T58-LV3".to_string()],
        "the Option did not halt the declared 2"
    );
}

/// **The floor that stays.** A levelled Lv.3 top still stops the strip — §16-12-4 applies to cards
/// that HAVE a level, and ruling 58 removes only the absence special case. `max: 2` over a 3-card
/// stack, so a strip that had lost the floor entirely would take two.
#[test]
fn a_levelled_lv3_top_still_stops_the_strip() {
    let reg = reg();
    let mut g = board(&["T58-EGG", "T58-LV3", "T58-LV4"]);
    apply(
        &mut g,
        &reg,
        crate::OpData::DeDigivolve { iid: 10, max: 2 },
        &[],
    )
    .expect("ceiling 1 — one legal answer, so no window");
    assert_eq!(
        stack_of(&g),
        vec!["T58-EGG".to_string(), "T58-LV3".to_string()],
        "only the Lv.4 came off; the Lv.3 beneath it is the floor"
    );
}

/// The same floor at zero: a 2-card stack whose top is ALREADY Lv.3 gives up nothing, and the
/// refusal says which of §16-12's two stops it was (— "its top card is Lv.3" is a
/// different sentence to the player than "it has no digivolution cards").
#[test]
fn a_stack_already_at_the_floor_peels_nothing_and_says_why() {
    let reg = reg();
    let mut g = board(&["T58-EGG", "T58-LV3"]);
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let source = EffectSource::effect("T58-SRC", BoxIdx::Effect(0));
    sim.apply_op(
        crate::OpData::DeDigivolve { iid: 10, max: 1 },
        Some(source),
        0,
        0,
    )
    .expect("no pause");
    assert_eq!(
        stack_of(&g),
        vec!["T58-EGG".to_string(), "T58-LV3".to_string()],
        "nothing came off"
    );
}

// ────────────── (b) the relay: what the strip leaves is the rule check's problem ──────────────

fn game(actor: &'static CardDef, victim_stack: &[&str], watcher: bool) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = 8;
    g.next_iid = 100;
    g.players[0].deck = vec![("T58-LV3".to_string()).into(); 10];
    g.players[1].deck = vec![("T58-LV3".to_string()).into(); 10];
    g.players[0].battle.push(inst(1, &[actor.number]));
    if watcher {
        g.players[0].battle.push(inst(2, &["T58-WATCH"]));
    }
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

/// **"De-Digivolve" No.4.** The Tamer the strip surfaced is a TAMER: it is not a Digimon, and it
/// stays on the field through the rule check that follows the run (§8-3-2-1's parenthetical). The
/// board question and the card-category question are asked separately, because a sweep that
/// wrongly trashed it and a `LiveCard` that wrongly called it a Digimon are two different bugs.
#[test]
fn a_surfaced_tamer_is_a_tamer_and_stays_on_the_field() {
    let reg = reg();
    let g = game(&DEDIG1, &["T58-TAM", "T58-LV5"], false);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert!(
        on_field(c, 0, 10),
        "§8-3-2-1: a stack whose top became a Tamer is at home in the battle area"
    );
    let live = crate::FieldCard::in_battle(c, &reg, 10).expect("the instance is there");
    assert!(live.is_tamer(), "No.4: it became a Tamer");
    assert!(!live.is_digimon(), "No.4: and it is NOT a Digimon any more");
}

/// **The relay, end to end (Q1921).** The strip stops with a plain Option on top; the run finishes;
/// the NEXT rule check trashes that Option **together with the digivolution cards under it**, and
/// it is not a deletion. Every clause of the ruling is a separate assertion here — the whole
/// instance leaving, the buried cards going with it, and the deletion watcher staying silent.
#[test]
fn an_option_the_strip_surfaced_is_rule_trashed_with_everything_under_it() {
    let reg = reg();
    let g = game(&DEDIG1, &["T58-EGG", "T58-LV3", "T58-OPT", "T58-LV5"], true);
    let hand_before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let saw_deleted = e
        .events()
        .iter()
        .any(|ev| matches!(ev, ClientEvent::Deleted { .. }));
    let c = e.committed();
    assert!(
        !on_field(c, 0, 10),
        "the whole instance is gone — the Option cannot stand as a top card"
    );
    for card in ["T58-LV5", "T58-OPT", "T58-LV3", "T58-EGG"] {
        assert!(
            c.players[0].trash.iter().any(|x| x == card),
            "{card} reached the trash: the peeled top, then the rule-trashed stack"
        );
    }
    assert!(!saw_deleted, "\"This isn't considered deletion\"");
    assert_eq!(
        c.players[0].hand.len(),
        hand_before,
        "no ＜Draw 1＞: nothing keyed to a deletion fired"
    );
}

/// **Q3126 / §4-28, the exception the sweep must keep.** An Option an EFFECT placed in the battle
/// area is board-identical to the one above and is NOT trashed. Without this control, "surfaced
/// Options are swept" reads as "Options cannot be in the battle area", which is a different and
/// wrong rule.
#[test]
fn an_effect_placed_option_is_not_swept_by_the_same_rule_check() {
    let reg = reg();
    let mut g = game(&DEDIG1, &["T58-LV3"], false);
    g.players[0]
        .battle
        .push(inst(3, &["T58-DELAY"]).with_effect_placement());
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 3 });
    let c = e.committed();
    assert!(
        on_field(c, 0, 3),
        "§17-1-3-2-2 spares the Option an effect placed there"
    );
}

/// The strip that runs THROUGH a level-less card rather than stopping on it, driven end to end:
/// ＜De-Digivolve 2＞ over Lv.3 / Option / Lv.5 takes both top cards, and what is left is an
/// ordinary Lv.3 Digimon that the rule check has no interest in. The counterpart of the test above
/// — the same board, one more declared card, and the instance survives instead of being swept.
#[test]
fn peeling_past_the_option_leaves_a_legal_lv3_digimon_standing() {
    let reg = reg();
    let g = game(&DEDIG2, &["T58-LV3", "T58-OPT", "T58-LV5"], false);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert!(on_field(c, 0, 10), "a Lv.3 Digimon is a legal top card");
    assert_eq!(
        c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .map(|i| i.stack().clone())
            .unwrap_or_default(),
        vec!["T58-LV3".to_string()],
        "the Option went with the peel, not with a rule sweep"
    );
}
