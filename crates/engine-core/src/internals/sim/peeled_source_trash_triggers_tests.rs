//! ＜De-Digivolve＞ removes cards stacked ABOVE, so it is not a digivolution-card
//! trash. Q4563 (BT21-060) separates the two categories in one answer: 「≪退化≫などで**上に重ね
//! られている**カードが破棄されず、進化元を破棄する効果などで**下に重ねられている**カードが破棄
//! されなくなる効果です」. Two consequences, both pinned here:
//!
//! * a peel raises NEITHER the `When::DigivolutionCardTrashed` broadcast NOR the buried
//!   `When::ThisDigivolutionCardTrashed` self-reactor, at any peel depth (it used to hand
//!   `trashed[1..]` to the choke, so every ＜De-Digivolve x≥2＞ fired them);
//! * the §15-8-5 "would trash digivolution cards" replacement window (BT10-084 Tactimon, whose
//!   printed line replaces an effect that would trash **digivolution cards** — Q2002) never opens
//!   for a peel, whether it would take 0 cards or 3.
//!
//! The other side of Q4563 is the control group and must keep firing: Q1920/Q3521 rule that a
//! ＜Digi-Burst＞ trash IS an effect trash of digivolution cards, each card counting separately, and
//! the positional trash ops are the same category. Every peel assertion below has a ＜Digi-Burst＞
//! or positional twin on the same board shape.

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

static LV3: CardDef = dgm("S424-LV3", 3);
static LV5: CardDef = dgm("S424-LV5", 5);
static LV6: CardDef = dgm("S424-LV6", 6);

/// The M1 self-reactor: buried, it draws 1 for its OWNER when an effect trashes it from
/// digivolution cards. Level 4, so §16-12 lets a peel take it off the top.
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
    ..dgm("S424-REACT", 4)
};

/// The N2 broadcast listener (BT2-085 Joe Kido shape): draws 1 whenever ANY digivolution card of
/// its owner is trashed. Stands on its owner's field as a lone top.
static LISTENER: CardDef = CardDef {
    effects: &[Effect::new(
        When::DigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::DigivolutionCardTrashed { ref hosts } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !hosts.iter().any(|(_, facts)| facts.owner == ctx.controller) {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..dgm("S424-LISTEN", 4)
};

static TARGET_PICK: PromptRef = PromptRef::new("t", "t", "t", "t");
static REDIRECT_GATE: PromptRef = PromptRef::new("r", "r", "r", "r");

/// `[Main]`: ＜De-Digivolve 3＞ 1 of the opponent's Digimon.
static DEDIG3: CardDef = CardDef {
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
                        &TARGET_PICK,
                    )? {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::DeDigivolve {
                                iid,
                                max: 3,
                            }])
                        }
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("S424-DEDIG", 4)
};

/// `[Main]`: trash the top 2 digivolution cards of 1 opponent Digimon — the POSITIONAL sibling of
/// the peel, and squarely inside Q4563's "cards stacked below" category.
static TOPTRASH2: CardDef = CardDef {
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
                        &TARGET_PICK,
                    )? {
                        Some(iid) => crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashTopDigivolution { iid, count: 2 },
                        ]),
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("S424-TOP2", 4)
};

/// `[Main]`: trash the bottom digivolution card of 1 opponent Digimon — the shape BT10-084 really
/// does replace.
static BOTTOMTRASH1: CardDef = CardDef {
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
                        &TARGET_PICK,
                    )? {
                        Some(iid) => crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid,
                                count: Declared::Fixed(1),
                            },
                        ]),
                        None => crate::OutcomeData::Nothing,
                    },
                )
            },
        },
    )],
    ..dgm("S424-BOT1", 4)
};

/// `[Main]` ＜Digi-Burst 2＞-shaped: trash 2 of THIS Digimon's own digivolution cards as the cost
/// (Q1920/Q3521 — an effect trash of digivolution cards, each card counted separately).
static DIGIBURST2: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashChosenDigivolution {
                        iid: me.clone(),
                        count: Declared::Fixed(2),
                        digiburst: true,
                        selected: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("S424-BURST", 6)
};

/// The BT10-084 Tactimon shape: when an effect would trash one of your OTHER Digimon's
/// digivolution cards, take the trash on THIS Digimon's own stack instead. Reproduces every shape
/// the engine can still hand it.
static TACTIMON: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldTrashDigivolution,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                let crate::LiveEvent::WouldTrashDigivolution { shape, .. } = ctx.event else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                if !ctx.pick_yesno_prompt(&REDIRECT_GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                let redirect = match shape {
                    TrashDigivolutionShape::Bottom(n) => {
                        crate::OpData::TrashBottomDigivolution { iid: me, count: n }
                    }
                    TrashDigivolutionShape::Top(n) => {
                        crate::OpData::TrashTopDigivolution { iid: me, count: n }
                    }
                    TrashDigivolutionShape::Choose(n) => {
                        crate::OpData::TrashBottomDigivolution { iid: me, count: n }
                    }
                };
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![redirect],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..dgm("S424-TACT", 6)
};

fn reg() -> Registry {
    Registry::new(vec![
        &LV3,
        &LV5,
        &LV6,
        &REACTOR,
        &LISTENER,
        &DEDIG3,
        &TOPTRASH2,
        &BOTTOMTRASH1,
        &DIGIBURST2,
        &TACTIMON,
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

/// p0 is the turn player and the acting side; p1 owns the victim. Both decks are stocked so a
/// reactor's ＜Draw 1＞ is observable in the hand count.
fn board() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = 5;
    g.next_iid = 100;
    g.players[0].deck = vec![("S424-LV3".to_string()).into(); 10];
    g.players[1].deck = vec![("S424-LV3".to_string()).into(); 10];
    g
}

/// The victim: a level-3 base with the buried reactor and two higher tops above it, so a
/// ＜De-Digivolve 3＞ takes all three and the reactor is among them.
fn victim() -> Instance {
    inst(10, &["S424-LV3", "S424-REACT", "S424-LV5", "S424-LV6"])
}

/// One decision the driver walked past.
#[derive(Debug)]
struct Seen {
    yesno: bool,
}

/// Drive to Idle, declaring the full peel and saying YES to every yes/no (so a redirect window,
/// if one opened, would be taken). Records the decisions seen.
fn drive(e: &mut Engine, action: Action) -> Vec<Seen> {
    let mut seen = Vec::new();
    let mut r = e.act(action);
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 30 {
        guard += 1;
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        seen.push(Seen {
            yesno: matches!(kind, DecisionKind::YesNo),
        });
        r = match kind {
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
    assert_eq!(r, StepResult::Idle, "the drive never settled: {seen:?}");
    seen
}

fn hand(g: &Game, p: usize) -> usize {
    g.players[p].hand.len()
}

fn stack_of(g: &Game, p: usize, iid: Iid) -> Option<Vec<String>> {
    g.players[p]
        .battle
        .iter()
        .find(|i| i.iid == iid)
        .map(|i| i.stack().clone())
}

// ───────────────── (a) the peel raises no digivolution-card-trash trigger ─────────────────

#[test]
fn a_multi_card_peel_never_fires_the_buried_self_reactor() {
    // Q4563: the three cards a ＜De-Digivolve 3＞ takes all came from ABOVE, so not one of them was
    // trashed "from digivolution cards" — including the reactor, which was a digivolution card
    // until the peel above it made it the top.
    let reg = reg();
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S424-DEDIG"]));
    g.players[1].battle.push(victim());
    let before = hand(&g, 1);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1, 10),
        Some(vec!["S424-LV3".to_string()]),
        "the peel itself still took all three cards off the top"
    );
    assert!(
        c.players[1].trash.iter().any(|x| x == "S424-REACT"),
        "the reactor card really is in the trash — it just did not get there as a digivolution card"
    );
    assert_eq!(
        hand(c, 1),
        before,
        "no ＜Draw 1＞: a peel is not an effect trashing this digivolution card (Q4563)"
    );
}

#[test]
fn a_multi_card_peel_never_fires_the_broadcast_listener() {
    // The N2 broadcast is the other half of the same choke: one `Event::DigivolutionCardTrashed`
    // per trashing event. A peel raises none.
    let reg = reg();
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S424-DEDIG"]));
    g.players[1].battle.push(victim());
    g.players[1].battle.push(inst(11, &["S424-LISTEN"]));
    let before = hand(&g, 1);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1, 10),
        Some(vec!["S424-LV3".to_string()]),
        "the peel happened"
    );
    assert_eq!(
        hand(c, 1),
        before,
        "no broadcast: nothing the peel took was a digivolution card (Q4563)"
    );
}

#[test]
fn the_digi_burst_trash_still_fires_both() {
    // Q1920/Q3521 — the control group. Same reactor, same listener, a ＜Digi-Burst 2＞ cost paid off
    // the burster's OWN stack: 2 digivolution cards trashed ⇒ the buried reactor draws and the
    // broadcast listener draws.
    let reg = reg();
    let mut g = board();
    // The burster's own stack: two digivolution cards under the top, the reactor among them.
    g.players[0]
        .battle
        .push(inst(1, &["S424-REACT", "S424-LV5", "S424-BURST"]));
    g.players[0].battle.push(inst(2, &["S424-LISTEN"]));
    let before = hand(&g, 0);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert_eq!(
        stack_of(c, 0, 1),
        Some(vec!["S424-BURST".to_string()]),
        "the ＜Digi-Burst 2＞ cost took both digivolution cards"
    );
    assert_eq!(
        hand(c, 0),
        before + 2,
        "both the buried self-reactor and the broadcast listener fired (Q1920/Q3521)"
    );
}

#[test]
fn the_positional_top_trash_still_fires_both() {
    // The same two triggers off `Op::TrashTopDigivolution` — cards from BELOW the active top,
    // which is exactly the category Q4563 keeps.
    let reg = reg();
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S424-TOP2"]));
    g.players[0].battle.push(inst(2, &["S424-LISTEN"]));
    g.players[1].battle.push(victim());
    let before = hand(&g, 1);
    let mut e = Engine::new(g, &reg);
    drive(&mut e, Action::ActivateMain { iid: 1 });
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1, 10),
        Some(vec!["S424-LV3".to_string(), "S424-LV6".to_string()]),
        "the top 2 digivolution cards under the active top went, the top stayed"
    );
    assert_eq!(
        hand(c, 1),
        before + 1,
        "the buried reactor drew for its owner — a positional trash IS a digivolution-card trash"
    );
}

// ───────────────── (b) the peel never opens the §15-8-5 replacement window ─────────────────

#[test]
fn a_de_digivolve_never_opens_the_redirect_window() {
    // Q2002 + Q4563: BT10-084 replaces an effect that would trash **digivolution cards**, and a
    // peel is not one — not for a peel that really takes 3 cards. The driver answers YES to every
    // yes/no, so an opened window would be taken and would be visible in both stacks.
    let reg = reg();
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S424-DEDIG"]));
    g.players[1].battle.push(victim());
    g.players[1]
        .battle
        .push(inst(11, &["S424-LV3", "S424-LV5", "S424-TACT"]));
    let mut e = Engine::new(g, &reg);
    let seen = drive(&mut e, Action::ActivateMain { iid: 1 });
    assert!(
        !seen.iter().any(|s| s.yesno),
        "no replacement window was offered at all: {seen:?}"
    );
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1, 10),
        Some(vec!["S424-LV3".to_string()]),
        "the peel landed on its own target"
    );
    assert_eq!(
        stack_of(c, 1, 11),
        Some(vec![
            "S424-LV3".to_string(),
            "S424-LV5".to_string(),
            "S424-TACT".to_string()
        ]),
        "the responder's stack was never touched"
    );
}

#[test]
fn a_peel_that_can_take_nothing_opens_no_window_either() {
    // The zero case: a level-3 lone top has nothing to give, and a non-happening trash was never a
    // "would trash" to begin with.
    let reg = reg();
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S424-DEDIG"]));
    g.players[1].battle.push(inst(10, &["S424-LV3"]));
    g.players[1]
        .battle
        .push(inst(11, &["S424-LV3", "S424-LV5", "S424-TACT"]));
    let mut e = Engine::new(g, &reg);
    let seen = drive(&mut e, Action::ActivateMain { iid: 1 });
    assert!(
        !seen.iter().any(|s| s.yesno),
        "nothing to trash ⇒ nothing to replace: {seen:?}"
    );
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1, 11),
        Some(vec![
            "S424-LV3".to_string(),
            "S424-LV5".to_string(),
            "S424-TACT".to_string()
        ]),
        "the responder's stack was never touched"
    );
}

#[test]
fn a_real_digivolution_card_trash_still_reaches_the_responder() {
    // The control group for (b): the very same responder on the very same board still takes a
    // BOTTOM trash onto itself (Q2003/Q2002), so the window is intact — only the peel left it.
    let reg = reg();
    let mut g = board();
    g.players[0].battle.push(inst(1, &["S424-BOT1"]));
    g.players[1].battle.push(victim());
    g.players[1]
        .battle
        .push(inst(11, &["S424-LV3", "S424-LV5", "S424-TACT"]));
    let mut e = Engine::new(g, &reg);
    let seen = drive(&mut e, Action::ActivateMain { iid: 1 });
    assert!(
        seen.iter().any(|s| s.yesno),
        "the replacement window opened for a digivolution-card trash: {seen:?}"
    );
    let c = e.committed();
    assert_eq!(
        stack_of(c, 1, 10),
        Some(vec![
            "S424-LV3".to_string(),
            "S424-REACT".to_string(),
            "S424-LV5".to_string(),
            "S424-LV6".to_string()
        ]),
        "the victim kept everything — the responder took the trash"
    );
    assert_eq!(
        stack_of(c, 1, 11),
        Some(vec!["S424-LV5".to_string(), "S424-TACT".to_string()]),
        "the responder trashed its own bottom digivolution card instead"
    );
}
