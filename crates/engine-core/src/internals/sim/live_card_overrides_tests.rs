//! (BT11 "Dimensional Phase") — engine-mechanism tests: M1–M5. Each builds throwaway
//! `CardDef` statics and drives them through the public `Engine` surface (or the shared `Sim`
//! helpers / pure board reads). Mirrors `attack_and_digivolution_effects_tests.rs`.
//!
//! M1  `Op::OverrideCardInfo` + `BuffKind::OverrideCardInfo` — change a Digimon into a white
//!     [Sukamon] with 3000 DP (BT11-043 KingSukamon, Q2080/2083/2084): the override REPLACES the
//!     original name (all name matching), colour (the single `effective_colors`), and base DP
//!     (reusing `BaseDp`, +DP buffs still stack), surviving until it ages out; a DP-less top
//!     (Tamer/Egg) keeps name/colour but gains no DP. Emits `ClientEvent::CardInfoChanged`.
//! M2  `Op::ActivateEffectBox` over an `[On Deletion]` / `[On Play]` (Tamer) box — the resolver is
//!     `when`-generic and reaches Tamer top-boxes; the synthetic carrier event matches the `when`.
//! M3  `When::DigivolutionCardReturnedToDeckBottom` — the host whose under-card returned to the deck
//!     bottom reacts (BT11-065 Snatchmon, gating on the returned card's name).
//! M4  `When::WhenOpponentDigivolvesOrStackAdded` — a board observer (BT11-088 Bagramon) reacts to an
//!     OPPONENT's Digimon digivolving OR gaining digivolution cards by an effect.
//! M5  `Op::SearchSecurityToHand` — a private security tutor: pick a matching card, reveal + add to
//!     hand, then shuffle security (BT11-042 Angewomon, Q2077).

use crate::*;

// ───────────────────────────── shared test-card builders ─────────────────────────────

fn on_field(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards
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

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 50;
    g
}

static PROMPT: PromptRef = PromptRef::new("pick", "pick", "pick", "pick");

// ════════════════════════════════════ M1 ════════════════════════════════════
// `Op::OverrideCardInfo` — change 1 opponent Digimon into a white [Sukamon] with 3000 DP.

// A vanilla opponent target (blue Lv4 8000 DP, original name "BlueGuy").
static TARGET: CardDef = CardDef {
    number: "T-TGT",
    name: "BlueGuy",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    ..CardDef::EMPTY
};

// A DP-less Tamer target (Q2084: stays white/[Sukamon] but DP can't be granted).
static TAMER_TGT: CardDef = CardDef {
    number: "T-TAMTGT",
    name: "SomeTamer",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    ..CardDef::EMPTY
};

// A [Main] source that overrides 1 opponent Digimon → white [Sukamon] 3000 DP until opp turn end.
fn kingsukamon_override(ctx: &Ctx) -> RunResult {
    let target = ctx
        .all_digimons(crate::FilterData::opponent_digimon())
        .into_iter()
        .next();
    if let Some(t) = target {
        return Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::OverrideCardInfo {
                targets: vec![t],
                name: Some(crate::NameOverride::test_name("スカモン")),
                colors: vec![Color::White],
                base_dp: Some(3000),
                duration: crate::DurationData::UntilEndOfOpponentsNextTurn,
            },
        ]));
    }
    Ok(crate::OutcomeData::Nothing)
}

static KING: CardDef = CardDef {
    number: "T-KING",
    name: "Kingスカモンish",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| kingsukamon_override(ctx),
        },
    )],
    ..CardDef::EMPTY
};

// A source that overrides instance iid 2 DIRECTLY (any card type) — used to exercise the op's
// DP-less-top branch (Q2084), since `Filter::opponent_digimon` would not target a Tamer.
static KING_DIRECT: CardDef = CardDef {
    number: "T-KINGD",
    name: "KingDirect",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::OverrideCardInfo {
                        targets: vec![_ctx.game.test_reference(2)],
                        name: Some(crate::NameOverride::test_name("スカモン")),
                        colors: vec![Color::White],
                        base_dp: Some(3000),
                        duration: crate::DurationData::UntilEndOfOpponentsNextTurn,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn m1_override_replaces_name_color_and_base_dp() {
    let reg = Registry::new(vec![&KING, &TARGET]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-KING"]));
    g.players[1].battle.push(on_field(2, &["T-TGT"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // NAME: the override REPLACES "BlueGuy" → matches "Sukamon", no longer matches "BlueGuy".
    assert!(
        crate::name_matches_is(c, &reg, 2, "スカモン"),
        "the target's effective name is overridden to [スカモン]"
    );
    assert!(
        !crate::name_matches_is(c, &reg, 2, "BlueGuy"),
        "the printed name no longer matches (REPLACE, not add)"
    );
    assert!(
        crate::name_matches_contains(c, &reg, 2, "スカモン"),
        "contains-match sees the override name"
    );
    // COLOUR: REPLACED with white (blue gone).
    let colors = crate::effective_colors(c, &reg, 2);
    assert_eq!(colors, vec![Color::White], "colour REPLACED with white");
    // DP: base overridden to 3000.
    assert_eq!(
        crate::effective_dp(c, &reg, 2),
        3000,
        "base DP overridden to 3000"
    );
}

#[test]
fn m1_plus_dp_buff_stacks_on_overridden_base() {
    // Q2083: +DP buffs still stack on top of the overridden base. Override → 3000, then +2000 = 5000.
    let reg = Registry::new(vec![&KING, &TARGET]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-KING"]));
    let mut tgt = on_field(2, &["T-TGT"]);
    tgt.buffs.push(Buff::rule(
        BuffKind::Dp(2000),
        crate::DurationData::ThisTurn,
    ));
    g.players[1].battle.push(tgt);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        crate::effective_dp(c, &reg, 2),
        5000,
        "overridden base 3000 + existing +2000 DP buff = 5000 (Q2083)"
    );
}

#[test]
fn m1_dp_override_on_dpless_tamer_grants_no_dp() {
    // Q2084: a DP-less top (Tamer) stays white/[Sukamon] but gets no DP (none to grant). The
    // override is applied directly to the Tamer instance to exercise the op's DP-less branch.
    let reg = Registry::new(vec![&KING_DIRECT, &TAMER_TGT]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-KINGD"]));
    g.players[1].battle.push(on_field(2, &["T-TAMTGT"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        crate::name_matches_is(c, &reg, 2, "スカモン"),
        "the DP-less target is still renamed to [スカモン]"
    );
    assert_eq!(
        crate::effective_colors(c, &reg, 2),
        vec![Color::White],
        "the DP-less target is still recoloured white"
    );
    assert_eq!(
        crate::effective_dp(c, &reg, 2),
        0,
        "a DP-less top stays at 0 — DP can't be granted where none exists (Q2084)"
    );
}

#[test]
fn m1_emits_card_info_changed_event() {
    let reg = Registry::new(vec![&KING, &TARGET]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-KING"]));
    g.players[1].battle.push(on_field(2, &["T-TGT"]));
    let mut e = Engine::new(g, &reg);
    e.act(Action::ActivateMain { iid: 1 });
    assert!(
        e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::CardInfoChanged { card, name, colors, dp }
                if card.iid == Some(2)
                    && name.as_deref() == Some("スカモン")
                    && colors == &vec![Color::White]
                    && *dp == Some(3000)
        )),
        "a rich CardInfoChanged carries the new name/colour/DP"
    );
}

#[test]
fn m1_override_filter_targeting_sees_new_name() {
    // A name-filtered pick ("an opponent Digimon named [Sukamon]") MATCHES the overridden target.
    let reg = Registry::new(vec![&KING, &TARGET]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-KING"]));
    g.players[1].battle.push(on_field(2, &["T-TGT"]));
    let mut e = Engine::new(g, &reg);
    e.act(Action::ActivateMain { iid: 1 });
    let c = e.committed();
    let by_name = crate::FilterData::opponent_digimon()
        .matches_name(const { &crate::NameRef::test_contains("スカモン") });
    assert_eq!(
        by_name.legal(c, &reg, 0),
        vec![2],
        "a [スカモン]-name filter now matches the overridden Digimon"
    );
}

// ════════════════════════════════════ M2 ════════════════════════════════════
// `Op::ActivateEffectBox` over an [On Deletion] box and an [On Play] (Tamer) box.

// A red [Vaccine] Digimon whose [On Deletion] DRAWS 1 (BT11-097 invokes it).
static DELETION_BOX: CardDef = CardDef {
    number: "T-DEL",
    name: "VaccineGuy",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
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

fn invoke_box(target_iid: InstanceRef, when: When) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::ActivateEffectBox {
            invocation: crate::EffectInvocationData::default(),
            target_iid,
            when,
            include_under: false,
            only_bottom: false,
            only_top_under: false,
        },
    ]))
}

// An Option-ish [Main] source that activates a chosen target's [On Deletion].
static M2_DEL_SRC: CardDef = CardDef {
    number: "T-M2DEL",
    name: "CrimsonFlareish",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let me = ctx.self_iid.clone();
                let t = ctx
                    .all_digimons(crate::FilterData::your_digimon())
                    .into_iter()
                    .find(|iid| Some(iid) != me.as_ref());
                match t {
                    Some(t) => invoke_box(t, When::OnDeletion),
                    None => Ok(crate::OutcomeData::Nothing),
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn m2_activates_on_deletion_box() {
    // BT11-097: invoke a red [Vaccine] Digimon's [On Deletion] → it draws 1 (the box is NOT actually
    // a deletion; the resolver is when-generic and the box runs through the normal pending path).
    let reg = Registry::new(vec![&M2_DEL_SRC, &DELETION_BOX]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-M2DEL"]));
    g.players[0].battle.push(on_field(2, &["T-DEL"]));
    g.players[0].deck = vec!["T-DEL".into(); 5];
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        before - c.players[0].deck.len(),
        1,
        "the invoked [On Deletion] box ran (drew 1)"
    );
}

// A Tamer whose [On Play] GAINS 1 memory (BT11-029 invokes Rina's [On Play]).
static TAMER_ONPLAY: CardDef = CardDef {
    number: "T-TONP",
    name: "RinaIsh",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                    n: 2,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

// A source that invokes a chosen Tamer's [On Play].
static M2_PLAY_SRC: CardDef = CardDef {
    number: "T-M2PLAY",
    name: "AeroVeeIsh",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_ctx| {
                // Target the Tamer instance (iid 2 in the test).
                invoke_box(_ctx.game.test_reference(2), When::OnPlay)
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn m2_activates_tamer_on_play_box() {
    // BT11-029: invoke a [Rina Shinomiya] TAMER's [On Play] (Tamers have a printed [On Play] box,
    // ActiveAt::Top, no inherited box). The box draws 2.
    let reg = Registry::new(vec![&M2_PLAY_SRC, &TAMER_ONPLAY]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-M2PLAY"]));
    g.players[0].battle.push(on_field(2, &["T-TONP"])); // the Tamer
    g.players[0].deck = vec!["T-TONP".into(); 5];
    let before = g.players[0].deck.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        before - c.players[0].deck.len(),
        2,
        "the invoked Tamer [On Play] box ran (drew 2)"
    );
}

// ════════════════════════════════════ M3 ════════════════════════════════════
// `When::DigivolutionCardReturnedToDeckBottom` — host reacts when a [Vemmon] under-card returns to
// the deck bottom.

// The reactor's inherited box: when a [Vemmon] under-card returns to deck bottom, gain 1 memory.
static SNATCH: CardDef = CardDef {
    number: "T-SNATCH",
    name: "スナッチモンish",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    effects: &[Effect::new(
        When::DigivolutionCardReturnedToDeckBottom,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::DigivolutionCardReturnedToDeckBottom {
                    card: Some(card), ..
                } = &ctx.event
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // Gate on the returned card's name containing "Vemmon".
                if ctx
                    .registry
                    .get(card.as_str())
                    .is_some_and(|d| crate::card_def::name_contains(d.definition(), "ベムモン"))
                {
                    return Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]));
                }
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..CardDef::EMPTY
};

static VEMMON: CardDef = CardDef {
    number: "T-VEMMON",
    name: "ベムモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

// A plain top card so Snatchmon sits BURIED (its inherited box is live only while buried).
static TOPPER: CardDef = CardDef {
    number: "T-TOPPER",
    name: "TopperGuy",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(8),
    ..CardDef::EMPTY
};

// A [Main] source that returns the host's bottom under-card (index 0) to the deck bottom.
static M3_SRC: CardDef = CardDef {
    number: "T-M3SRC",
    name: "ReturnerIsh",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let me = ctx.self_iid.clone();
                let host = ctx
                    .all_digimons(crate::FilterData::your_digimon())
                    .into_iter()
                    .find(|iid| Some(iid) != me.as_ref());
                match host {
                    Some(h) => Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                            order: PlacementOrder::Choose,
                            host: h.clone(),
                            cards: crate::UnderCardSetData::Chosen(
                                vec![0]
                                    .into_iter()
                                    .map(|position| {
                                        crate::SelectedUnderCardData::test_selected(
                                            h.clone(),
                                            position,
                                        )
                                    })
                                    .collect(),
                            ),
                        },
                    ])),
                    None => Ok(crate::OutcomeData::Nothing),
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn m3_returning_vemmon_under_card_fires_host_trigger() {
    // Host stack = [Vemmon (bottom under-card, idx 0), Snatchmon (BURIED → its inherited box is
    // live), Topper (top)]. Returning the [Vemmon] under-card (idx 0) to deck bottom fires
    // Snatchmon's own DigivolutionCardReturnedToDeckBottom inherited box (gain 1 memory).
    let reg = Registry::new(vec![&M3_SRC, &SNATCH, &VEMMON, &TOPPER]);
    let mut g = main_game();
    g.memory = 0; // start neutral so we can see the +1
    g.players[0].battle.push(on_field(1, &["T-M3SRC"]));
    g.players[0]
        .battle
        .push(on_field(2, &["T-VEMMON", "T-SNATCH", "T-TOPPER"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.memory, 1,
        "the host's trigger fired on the returned [ベムモン] (gained 1 memory, p0-signed)"
    );
    // The under-card actually went to the deck bottom.
    assert_eq!(
        c.players[0].deck.first().map(|s| s.as_str()),
        Some("T-VEMMON"),
        "the [ベムモン] under-card is now at the deck bottom"
    );
}

#[test]
fn m3_non_vemmon_under_card_does_not_fire() {
    // A non-[Vemmon] under-card returning does NOT fire the gated trigger.
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "OtherCard",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&M3_SRC, &SNATCH, &OTHER, &TOPPER]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0].battle.push(on_field(1, &["T-M3SRC"]));
    g.players[0]
        .battle
        .push(on_field(2, &["T-OTHER", "T-SNATCH", "T-TOPPER"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.memory, 0,
        "a non-[ベムモン] under-card return did not fire the [ベムモン]-gated trigger"
    );
}

// ════════════════════════════════════ M4 ════════════════════════════════════
// `When::WhenOpponentDigivolvesOrStackAdded` — Bagramon observes an opponent's Digimon digivolving.

// Bagramon's [All Turns] observer: when an opponent's Digimon digivolves / gains under-cards, gain
// 1 memory (the trigger canary). Scoped via the event's `owner != controller`.
static BAGRA: CardDef = CardDef {
    number: "T-BAGRA",
    name: "バグラモンish",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(14),
    effects: &[Effect::new(
        When::WhenOpponentDigivolvesOrStackAdded,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let crate::LiveEvent::OpponentDigivolvedOrStackAddedTo { owner, .. } = ctx.event
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                // "an OPPONENT's Digimon" — the affected Digimon's owner is not the reactor's controller.
                if owner != ctx.controller {
                    return Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]));
                }
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..CardDef::EMPTY
};

// A Lv3 source the opponent digivolves up from, and a Lv4 hand card to digivolve into.
static M4_LV3: CardDef = CardDef {
    number: "T-M4LV3",
    name: "Lv3Guy",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static M4_LV4: CardDef = CardDef {
    number: "T-M4LV4",
    name: "Lv4Guy",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    ..CardDef::EMPTY
};

#[test]
fn m4_opponent_digivolve_fires_observer() {
    // p0 controls Bagramon; p1 (the opponent, whose turn it is) digivolves their Lv3 → Lv4. The
    // observer on p0's board fires (gains 1 memory on p0's side → memory increases toward p0).
    let reg = Registry::new(vec![&BAGRA, &M4_LV3, &M4_LV4]);
    let mut g = main_game();
    g.turn = 1; // p1's turn (they digivolve)
    g.memory = 0;
    g.players[0].battle.push(on_field(1, &["T-BAGRA"])); // p0's observer
    g.players[1].battle.push(on_field(2, &["T-M4LV3"])); // p1's Lv3 source
    g.players[1].hand = vec!["T-M4LV4".into()];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Digivolve {
        player: 1,
        hand_idx: 0,
        target: 2,
    });
    // A single digivolve line still prompts a (forced) mode pick.
    if r == StepResult::AwaitDecision {
        r = e.answer_choice(Answer::Number(0));
    }
    assert_eq!(r, StepResult::Idle, "the digivolve resolved");
    let c = e.committed();
    // Bagramon (p0) gained 1 memory → memory moved toward p0 (positive). p1 digivolving means the
    // observer on p0's side fires.
    assert_eq!(
        c.memory, 1,
        "p0's バグラモン observed p1's digivolve and gained 1 memory (p0-signed)"
    );
}

// A purple "place-under" source on p0 that adds a card under an OPPONENT (p1) Digimon by an effect.
static M4_PLACER: CardDef = CardDef {
    number: "T-M4PLACE",
    name: "PlacerIsh",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // Place 1 trash card under the opponent's Digimon (iid 2 in the test).
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player: ctx.controller,
                        host: ctx.game.test_reference(2),
                        indices: vec![0],
                        below_top: false,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn m4_effect_adds_to_opponent_stack_fires_observer() {
    // p1 controls Bagramon. p0's effect adds a card under p1... wait: the observer fires on the
    // OPPONENT-of-the-affected-owner. Here the affected Digimon (iid 2) is on p1; the observer must
    // be on p0. Construct accordingly: p0 has Bagramon AND the placer; p1 owns the host Digimon.
    let reg = Registry::new(vec![&BAGRA, &M4_PLACER, &M4_LV3, &M4_LV4]);
    let mut g = main_game();
    g.memory = 0;
    g.players[0].battle.push(on_field(1, &["T-M4PLACE"])); // p0's placer
    g.players[0].battle.push(on_field(3, &["T-BAGRA"])); // p0's observer
    g.players[1]
        .battle
        .push(on_field(2, &["T-M4LV4", "T-M4LV3"])); // p1's host (2 cards)
    g.players[0].trash = vec!["T-M4LV3".into()]; // a card to place under
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.memory, 1,
        "p0's バグラモン observed an effect adding a card under p1's Digimon (gained 1 memory)"
    );
}

#[test]
fn m4_own_digivolve_does_not_fire_observer() {
    // Bagramon must NOT react to its OWN side's digivolve (only an OPPONENT's). p0 owns both the
    // observer and the digivolving Digimon.
    let reg = Registry::new(vec![&BAGRA, &M4_LV3, &M4_LV4]);
    let mut g = main_game();
    g.turn = 0; // p0's turn
    g.memory = 0;
    g.players[0].battle.push(on_field(1, &["T-BAGRA"])); // p0's observer
    g.players[0].battle.push(on_field(2, &["T-M4LV3"])); // p0's own Lv3
    g.players[0].hand = vec!["T-M4LV4".into()];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 2,
    });
    if r == StepResult::AwaitDecision {
        r = e.answer_choice(Answer::Number(0));
    }
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert_eq!(
        c.memory, 0,
        "バグラモン does not react to its OWN side's digivolve (observer scans the opponent only)"
    );
}

// ════════════════════════════════════ M5 ════════════════════════════════════
// `Op::SearchSecurityToHand` — private security tutor (reveal + add + shuffle).

static ANGEL: CardDef = CardDef {
    number: "T-ANGEL",
    name: "AngelCard",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::ANGEL],
    ..CardDef::EMPTY
};

static PLAIN: CardDef = CardDef {
    number: "T-PLAIN",
    name: "PlainCard",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};

// A [Main] source that searches its OWN security for an [Angel]-trait card.
static M5_SRC: CardDef = CardDef {
    number: "T-M5SRC",
    name: "エンジェウーモンish",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::SearchSecurityToHand {
                        player: ctx.controller,
                        any_traits: vec!["天使型".to_string()],
                        card_type: None,
                        prompt: PROMPT.clone(),
                    },
                    crate::OpData::ShuffleSecurity {
                        player: ctx.controller,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn sec(card: &str) -> SecCard {
    SecCard {
        card: (card.to_string()).into(),
        faceup: false,
    }
}

#[test]
fn m5_search_security_adds_matching_and_shuffles() {
    // Security = [PLAIN, ANGEL, PLAIN]; explicitly take the single [Angel] match into hand,
    // and the security is shuffled.
    let reg = Registry::new(vec![&M5_SRC, &ANGEL, &PLAIN]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-M5SRC"]));
    g.players[0].security = vec![sec("T-PLAIN"), sec("T-ANGEL"), sec("T-PLAIN")];
    let hand_before = g.players[0].hand.len();
    let sec_before = g.players[0].security.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert!(e.decision().unwrap().prompt.inspection.is_some());
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].hand.iter().any(|c| c == "T-ANGEL"),
        "the [Angel] card was added to hand"
    );
    assert_eq!(
        c.players[0].hand.len(),
        hand_before + 1,
        "exactly one card added to hand"
    );
    assert_eq!(
        c.players[0].security.len(),
        sec_before - 1,
        "the security stack shrank by the one searched card"
    );
    assert!(
        !c.players[0].security.iter().any(|s| s.card == "T-ANGEL"),
        "the [Angel] card left security"
    );
}

#[test]
fn m5_no_match_skips_add_but_still_shuffles() {
    // No [Angel] in security → nothing is added; the security shuffle still runs ("Then shuffle").
    let reg = Registry::new(vec![&M5_SRC, &PLAIN]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-M5SRC"]));
    g.players[0].security = vec![sec("T-PLAIN"), sec("T-PLAIN")];
    let hand_before = g.players[0].hand.len();
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert!(e.decision().unwrap().prompt.inspection.is_some());
    assert_eq!(
        e.answer_choice(Answer::Indices(Vec::new())),
        StepResult::Idle
    );
    let c = e.committed();
    assert_eq!(
        c.players[0].hand.len(),
        hand_before,
        "no matching card → nothing added to hand"
    );
    assert_eq!(c.players[0].security.len(), 2, "security unchanged in size");
    assert!(
        e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::SecurityShuffled { player: 0 })),
        "the security was still shuffled (Then shuffle your security)"
    );
}

#[test]
fn m5_multi_match_prompts_pick() {
    // TWO [Angel] cards in security → the search PROMPTS a pick (carries the per-card PromptText).
    let reg = Registry::new(vec![&M5_SRC, &ANGEL, &PLAIN]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, &["T-M5SRC"]));
    g.players[0].security = vec![sec("T-ANGEL"), sec("T-PLAIN"), sec("T-ANGEL")];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(
        r,
        StepResult::AwaitDecision,
        "two matches → the private security pick pauses"
    );
    let r2 = e.answer_choice(Answer::Indices(vec![0])); // take the first [Angel]
    assert_eq!(r2, StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].hand.iter().any(|c| c == "T-ANGEL"),
        "the chosen [Angel] was added to hand"
    );
}
