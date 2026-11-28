//! (BT4) — engine-level mechanism tests for M1–M13. Each builds throwaway `CardDef`
//! statics with the new declarative fields and drives them through the public `Engine` surface
//! (or, where it tests a pure board read, the shared helpers directly).

use super::Reader;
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

fn stack(iid: Iid, cards: &[&str]) -> Instance {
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
    g.turn_count = 1;
    g.memory = 3;
    g
}

// ════════════════════════════════════ M1: Form ════════════════════════════════════

static HYBRID_L4: CardDef = CardDef {
    form: Form::Hybrid,
    ..dgm("HYB4", &[Color::Red], 4, 5000)
};
static ROOKIE_L3: CardDef = CardDef {
    form: Form::Rookie,
    ..dgm("RKE3", &[Color::Red], 3, 2000)
};

#[test]
fn m1_form_filter_matches_only_hybrid() {
    // `Filter::form(Hybrid)` matches the Hybrid Digimon, not the Rookie — and a ＜Hybrid＞ spans
    // levels, so this is NOT a level proxy (both are different levels here).
    let reg = Registry::new(vec![&HYBRID_L4, &ROOKIE_L3]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "HYB4"));
    g.players[0].battle.push(on_field(2, "RKE3"));
    let f = crate::FilterData::your_digimon().form(Form::Hybrid);
    let hits = f.legal(&g, &reg, 0);
    assert_eq!(hits, vec![1], "only the Hybrid-form Digimon matches");
}

#[test]
fn m1_is_hybrid_predicate_and_cardfilter() {
    assert!(crate::card_def::base_traits(&HYBRID_L4).any(|t| t == "ハイブリッド体"));
    assert!(!crate::card_def::base_traits(&ROOKIE_L3).any(|t| t == "ハイブリッド体"));
    // CardFilter (zone tutor) form dimension.
    assert!(
        CardFilter::any()
            .form(Form::Hybrid)
            .matches(Some(LiveCard::loose(&HYBRID_L4)))
    );
    assert!(
        !CardFilter::any()
            .form(Form::Hybrid)
            .matches(Some(LiveCard::loose(&ROOKIE_L3)))
    );
}

// ═══════════════════════════ M3: Property::DigiBurst detection ═══════════════════════════

static BURST_ICON: CardDef = CardDef {
    properties: &[Property::DigiBurst(2)],
    ..dgm("BRST", &[Color::Green], 4, 5000)
};

#[test]
fn m3_digiburst_detectable_bare_and_via_has_keyword() {
    // Bare-def detection (reveal-add / digivolve-window predicates).
    assert!(crate::has_digiburst(&BURST_ICON));
    assert!(!crate::has_digiburst(&ROOKIE_L3));
    // Field instance detection via the single `has_keyword` read (persistent gates).
    let reg = Registry::new(vec![&BURST_ICON]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "BRST"));
    assert!(crate::has_keyword(&g, &reg, 1, Property::DigiBurst(2)));
    // Detection only — it grants no behaviour: a different burst count is a distinct property.
    assert!(!crate::has_keyword(&g, &reg, 1, Property::DigiBurst(3)));
}

// ═════════════════════ M5: Op::ReturnTrashToDeck / M6: ReturnTrashToDeck ═════════════════════
// M11: owned reveal routing to_deck_top — all three driven through a [Main] test card returning the op.

static M5_CARD: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                        order: PlacementOrder::Choose,
                        selections: vec![(ctx.controller, vec![0, 2])],
                        bottom: false,
                    }),
                ]))
            },
        },
    )],
    ..dgm("M5C", &[Color::Black], 6, 11000)
};

#[test]
fn m5_return_trash_to_deck_top() {
    let reg = Registry::new(vec![&M5_CARD]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M5C"));
    g.players[0].trash = vec!["A".into(), "B".into(), "C".into()];
    g.players[0].deck = vec!["TOP".into()]; // existing deck top (Vec tail)
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    let c = e.committed();
    // A (idx 0) and C (idx 2) left the trash; B (idx 1) stays.
    assert_eq!(c.players[0].trash, vec!["B".to_string()]);
    // Deck top is the Vec tail. Removed high→low: C then A pushed — so the very top is A.
    assert_eq!(
        c.players[0].deck,
        vec!["TOP".to_string(), "C".to_string(), "A".to_string()]
    );
}

static M6_CARD: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                        order: PlacementOrder::Choose,
                        selections: vec![(ctx.controller, vec![1])],
                        bottom: true,
                    }),
                ]))
            },
        },
    )],
    ..dgm("M6C", &[Color::Green], 3, 2000)
};

#[test]
fn m6_trash_to_egg_deck_bottom() {
    static EGG: CardDef = CardDef {
        number: "EGG",
        card_type: CardType::DigiEgg,
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&M6_CARD, &EGG]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M6C"));
    g.players[0].trash = vec!["X".into(), "EGG".into(), "Y".into()];
    g.players[0].egg_deck = vec!["E0".into()]; // bottom = index 0
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert_eq!(c.players[0].trash, vec!["X".to_string(), "Y".to_string()]);
    // EGG inserted at the egg-deck bottom (index 0).
    assert_eq!(
        c.players[0].egg_deck,
        vec!["EGG".to_string(), "E0".to_string()]
    );
}

static M11_CARD: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                // Reveal top 3, take none, rest back to deck TOP (Izzy 096 shape).
                Ok(crate::OutcomeData::reveal(
                    ctx.controller,
                    3,
                    RevealRemainder::DeckTop,
                    move |_ctx, batch| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::RouteRevealed {
                                batch,
                                routes: vec![],
                                rest: RevealRemainder::DeckTop,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..dgm("M11C", &[Color::Black], 4, 4000)
};

#[test]
fn m11_reveal_rest_to_deck_top_preserves_order() {
    let reg = Registry::new(vec![&M11_CARD]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M11C"));
    // Deck top = Vec tail. Top 3 (offset 0..2) = T0, T1, T2 (T0 the very top).
    g.players[0].deck = vec!["BOT".into(), "T2".into(), "T1".into(), "T0".into()];
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        crate::cards::common::act_with_reveal_order(&mut e, Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    let c = e.committed();
    // Nothing taken — all 3 return to the deck TOP in revealed top→bottom order (T0 stays the top).
    assert_eq!(
        c.players[0].deck,
        vec![
            "BOT".to_string(),
            "T2".to_string(),
            "T1".to_string(),
            "T0".to_string()
        ],
        "rest-to-deck-top preserves the original top→bottom order"
    );
}

// ═══════════════════════════ M9: When::WhenTamerPlayed broadcast ═══════════════════════════

static M9_REACTOR: CardDef = CardDef {
    // A Digimon that reacts to the OPPONENT playing a Tamer by gaining memory.
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx
                    .event
                    .tamer_plays()
                    .any(|play| play.player != ctx.controller)
                {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 3,
                    },
                ]))
            },
        },
    )],
    ..dgm("M9R", &[Color::Purple], 5, 7000)
};

static A_TAMER: CardDef = CardDef {
    number: "TMR",
    name: "TMR",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};

#[test]
fn m9_tamer_played_broadcasts_to_opponent_reactor() {
    let reg = Registry::new(vec![&M9_REACTOR, &A_TAMER]);
    let mut g = main_game();
    g.next_iid = 10;
    g.turn = 1; // player 1's turn — they play the Tamer
    g.memory = -3; // 3 on player 1's side
    // Player 0 has the reactor; player 1 (the turn player) plays a Tamer from hand.
    g.players[0].battle.push(on_field(1, "M9R"));
    g.players[1].hand = vec!["TMR".into()];
    let before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::PlayFromHand { player: 1, idx: 0 }),
        StepResult::Idle
    );
    let after = crate::memory_from(e.committed(), 0);
    assert_eq!(
        after - before,
        3,
        "reactor gained 3 memory on opponent's Tamer play"
    );
}

// ═══════════════════ M4: Digi-Burst-cost trash → inherited self-return trigger ═══════════════════

// The ＜Digi-Burst 1＞ Digimon: [Main] trash 1 bottom digivolution card as the burst cost, then
// gain 1 memory (the "effect", which must resolve BEFORE the return per Q1155).
static M4_BURST: CardDef = CardDef {
    properties: &[Property::DigiBurst(1)],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid.clone().is_some_and(|me| {
                    crate::cards::common::digivolution_card_count(ctx.game, me) >= 1
                })
            })),
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashChosenDigivolution {
                        iid: me.clone(),
                        count: Declared::Fixed(1),
                        digiburst: true,
                        selected: None,
                    },
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("M4B", &[Color::Red], 4, 5000)
};

// The under-card with the inherited ＜Digi-Burst＞-cost self-return reactor (Agumon 008 shape).
static M4_RETURNER: CardDef = CardDef {
    effects: &[Effect::new(
        When::TrashedAsDigiBurstCost,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| crate::cards::common::digiburst_return_self_to_hand(ctx),
        },
    )],
    ..dgm("M4RET", &[Color::Red], 3, 2000)
};

#[test]
fn m4_digiburst_cost_card_returns_to_hand_after_effect() {
    let reg = Registry::new(vec![&M4_BURST, &M4_RETURNER]);
    let mut g = main_game();
    g.memory = 3;
    // M4B over one digivolution card (the returner) ⇒ ＜Digi-Burst 1＞ payable.
    g.players[0].battle.push(stack(1, &["M4RET", "M4B"]));
    let mem_before = crate::memory_from(&g, 0);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    // The burst trashed the under-card, then the effect gained memory, then the returner came back
    // to the hand (not left in the trash) — the pending fires after the burst effect (Q1155).
    assert_eq!(c.players[0].battle[0].stack(), vec!["M4B".to_string()]);
    assert!(
        c.players[0].hand.iter().any(|x| x == "M4RET"),
        "the burst-cost card returned to the hand"
    );
    assert!(
        !c.players[0].trash.iter().any(|x| x == "M4RET"),
        "it did not stay in the trash"
    );
    assert_eq!(
        crate::memory_from(c, 0) - mem_before,
        1,
        "the burst effect (gain 1) still resolved"
    );
}

#[test]
fn m4_non_digiburst_trash_does_not_return() {
    // A plain `digiburst: false` trash of the same card must NOT open the return window.
    static PLAIN_TRASH: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let me = ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0));
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashBottomDigivolution {
                            iid: me,
                            count: Declared::Fixed(1),
                        },
                    ]))
                },
            },
        )],
        ..dgm("PLN", &[Color::Red], 4, 5000)
    };
    let reg = Registry::new(vec![&PLAIN_TRASH, &M4_RETURNER]);
    let mut g = main_game();
    g.players[0].battle.push(stack(1, &["M4RET", "PLN"]));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let c = e.committed();
    assert!(
        c.players[0].trash.iter().any(|x| x == "M4RET"),
        "a non-Digi-Burst trash leaves the card in the trash"
    );
    assert!(!c.players[0].hand.iter().any(|x| x == "M4RET"));
}

// ═════════════════════════ M2: Hybrid Spirit Evolution onto a Tamer ═════════════════════════

// The Hybrid Lv.4 card: a normal Lv.3-red digivolve line (cost 3) AND the Spirit-Evolution
// declaration onto a red Tamer.
static SPIRIT: CardDef = CardDef {
    form: Form::Hybrid,
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Red),

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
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
        },
    )],
    ..dgm("SPRT", &[Color::Red], 4, 5000)
};

static RED_TAMER: CardDef = CardDef {
    number: "RTMR",
    name: "RTMR",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};

#[test]
fn m2_spirit_evolution_digivolves_hybrid_onto_red_tamer() {
    let reg = Registry::new(vec![&SPIRIT, &RED_TAMER]);
    let mut g = main_game();
    g.memory = 5;
    // A pre-existing red Tamer (entered last turn) + the Hybrid in hand.
    g.players[0].battle.push(on_field(1, "RTMR"));
    g.players[0].hand = vec!["SPRT".into()];
    let mut e = Engine::new(g, &reg);
    // Digivolve the hand Hybrid (idx 0) onto the Tamer (iid 1). Single line ⇒ forced mode pick.
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    // One distinct cost ⇒ the engine still prompts a (forced) mode pick.
    let r = if r == StepResult::AwaitDecision {
        e.answer_choice(Answer::Number(0))
    } else {
        r
    };
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // The Tamer's instance is now the Hybrid Digimon (Tamer became a digivolution card under it),
    // keeping its iid (Q1161/1162 — orientation/summoning-sickness carry over from the Tamer).
    let inst = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
    assert_eq!(inst.stack(), vec!["RTMR".to_string(), "SPRT".to_string()]);
    // The standard digivolve path ran end-to-end: 5 memory − 3 cost = 2, then [When Digivolving]
    // gained 1 = 3 (the §8-1-3 draw is a no-op on the empty test deck). Proves the SAME machinery
    // (pay cost / stack-merge / draw / [When Digivolving] emit) is reused for Spirit Evolution.
    assert_eq!(
        crate::memory_from(c, 0),
        3,
        "cost paid + [When Digivolving] gained 1"
    );
}

#[test]
fn m2_spirit_evolution_inherits_summoning_sickness() {
    // Q1162: when the Tamer WAS played this turn (summoning sickness), the resulting Hybrid
    // Digimon CANNOT attack (it inherits the Tamer's played_this_turn flag). Contrast: Q1161
    // states that an EXISTING (pre-played) Tamer can attack after Spirit Evolution — only the
    // played-this-turn flag blocks it (the m2_spirit_evolution_digivolves_hybrid_onto_red_tamer
    // test uses a Tamer entered last turn, so it IS attackable after evolution).
    //
    // Load-bearing: if we flip the Tamer's `played_this_turn` to `false` the merged Digimon
    // becomes attackable and the `!can_attack` assertion here would fail. We keep it `true`.
    let reg = Registry::new(vec![&SPIRIT, &RED_TAMER, &ROOKIE_L3]);
    let mut g = main_game();
    g.memory = 5;
    // A red Tamer that was played THIS turn — summoning sickness (played_this_turn=true).
    let mut tamer = on_field(1, "RTMR");
    tamer.played_this_turn = true;
    g.players[0].battle.push(tamer);
    // The Hybrid hand card to Spirit-Evolve.
    g.players[0].hand = vec!["SPRT".into()];
    // An opponent Digimon must be present so a Digimon-target attack would otherwise be legal
    // (this confirms the absence from legal_actions is NOT due to "no targets").
    let mut opp = on_field(10, "RKE3");
    opp.suspended = true; // suspended → attackable target
    g.players[1].battle.push(opp);

    let mut e = Engine::new(g, &reg);
    // Spirit-Evolve the Hybrid (hand idx 0) onto the Tamer (iid 1). One cost line → forced mode.
    let r = e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let r = if r == StepResult::AwaitDecision {
        e.answer_choice(Answer::Number(0)) // forced mode pick (single cost line)
    } else {
        r
    };
    assert_eq!(r, StepResult::Idle);

    let c = e.committed();
    let inst = c.players[0]
        .battle
        .iter()
        .find(|i| i.iid == 1)
        .expect("iid 1 must remain on field after Spirit Evolution");
    // The Tamer is now a digivolution card under the Hybrid (same stack, iid kept).
    assert_eq!(inst.stack(), vec!["RTMR".to_string(), "SPRT".to_string()]);
    // The Tamer's played_this_turn carries over to the merged Digimon (Q1162).
    assert!(
        inst.played_this_turn,
        "played_this_turn must be inherited from the Tamer (Q1162)"
    );

    // The resulting Digimon must NOT be able to attack (§7-1-2-1 summoning sickness).
    // Use the same `Reader::can_attack` predicate that `legal_actions` calls.
    let sim = Reader::new(c, &reg);
    assert!(
        !sim.can_attack(1, crate::AttackTargetData::Player),
        "a Digimon formed by Spirit Evolution onto a played-this-turn Tamer cannot attack (Q1162)"
    );
    // Also verify it does not appear as Action::Attack in legal_actions.
    let legal = crate::legal_actions(c, &reg).expect("board query settles");
    assert!(
        !legal
            .iter()
            .any(|a| matches!(a, Action::Attack { attacker: 1, .. })),
        "no Attack action from iid 1 must appear in legal_actions (summoning sickness)"
    );
}

#[test]
fn m2_spirit_evolution_blocked_on_wrong_color_tamer() {
    static BLUE_TAMER: CardDef = CardDef {
        number: "BTMR",
        name: "BTMR",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&SPIRIT, &BLUE_TAMER]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, "BTMR"));
    g.players[0].hand = vec!["SPRT".into()];
    let sim = Reader::new(&g, &reg);
    assert!(
        !sim.can_digivolve(0, 0, 1),
        "a red Hybrid can't Spirit-Evolve onto a BLUE Tamer"
    );
}

// ═══════════════════════ M10: digivolve-INTO-target restriction (Lucemon) ═══════════════════════

fn into_lucemon(d: &CardDef) -> bool {
    crate::card_def::name_contains(d, "ルーチェモン")
}

static LUCEMON_BASE: CardDef = CardDef {
    digivolve_into: Some(DigivolveIntoRestriction {
        turn: TurnScope::Always,
        accept: |card| into_lucemon(card.definition()),
    }),
    ..dgm("LUCE", &[Color::Yellow], 3, 10000)
};
// A non-Lucemon Lv.4 that digivolves from a Lv.3 yellow.
static NOT_LUCEMON: CardDef = CardDef {
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    ..dgm("OTHER", &[Color::Yellow], 4, 4000)
};
static LUCEMON_NEXT: CardDef = CardDef {
    number: "LUCEX",
    name: "ルーチェモン X",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    ..CardDef::EMPTY
};

#[test]
fn m10_digivolve_into_restriction() {
    let reg = Registry::new(vec![&LUCEMON_BASE, &NOT_LUCEMON, &LUCEMON_NEXT]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, "LUCE"));
    g.players[0].hand = vec!["OTHER".into(), "LUCEX".into()];
    let sim = Reader::new(&g, &reg);
    // Can't digivolve into a non-Lucemon (idx 0), CAN into the Lucemon-named one (idx 1).
    assert!(
        !sim.can_digivolve(0, 0, 1),
        "Lucemon can only digivolve INTO a [Lucemon]-named Digimon"
    );
    assert!(
        sim.can_digivolve(0, 1, 1),
        "into a [Lucemon]-named Digimon is allowed"
    );
}

// ═══════════════════════ M12: multi-colour digivolve requirement (Chaosmon) ═══════════════════════

// A Lv.7 that needs a single source with BOTH green AND black (not DNA).
static MULTI: CardDef = CardDef {
    number: "MULTI",
    name: "MULTI",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(15),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green, Color::Black],
        level: Some(6),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    ..CardDef::EMPTY
};
static GREEN_BLACK_L6: CardDef = CardDef {
    ..dgm("GBL6", &[Color::Green, Color::Black], 6, 12000)
};
static GREEN_ONLY_L6: CardDef = CardDef {
    ..dgm("GOL6", &[Color::Green], 6, 12000)
};

#[test]
fn m12_multi_color_requires_all_colors() {
    let reg = Registry::new(vec![&MULTI, &GREEN_BLACK_L6, &GREEN_ONLY_L6]);
    let mut g = main_game();
    g.memory = 5;
    g.players[0].battle.push(on_field(1, "GBL6")); // green+black ⇒ qualifies
    g.players[0].battle.push(on_field(2, "GOL6")); // green only ⇒ no
    g.players[0].hand = vec!["MULTI".into()];
    let sim = Reader::new(&g, &reg);
    assert!(
        sim.can_digivolve(0, 0, 1),
        "a single green+black source satisfies the multi-colour line"
    );
    assert!(
        !sim.can_digivolve(0, 0, 2),
        "a green-only source does NOT satisfy green+black"
    );
}

// ═══════════════════════ M13: sourceless timed keyword aura ═══════════════════════

static M13_GRANTER: CardDef = CardDef {
    // [Main] grant all my Digimon ＜Blocker＞ until my next turn ends (sourceless aura).
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::AddTimedAura {
                        suspended: None,
                        recipient: None,
                        controller: ctx.controller,
                        dp: 0,
                        keyword: Some(Kw::Blocker),
                        requires_keyword: None,
                        attack_unsuspended_scope: None,
                        restriction: None,
                        max_digivolution_cards: None,
                        min_level: None,
                        max_level: None,
                        required_trait: None,
                        effect: None,
                        side: AuraSide::Own,
                        duration: crate::DurationData::UntilEndOfYourNextTurn,
                        immunity: None,
                    },
                ]))
            },
        },
    )],
    ..dgm("M13G", &[Color::Red], 4, 4000)
};

#[test]
fn m13_timed_aura_grants_to_existing_and_later_digimon() {
    static EGG: CardDef = CardDef {
        number: "M13-EGG",
        card_type: CardType::DigiEgg,
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "M13-TAMER",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&M13_GRANTER, &ROOKIE_L3, &EGG, &TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M13G"));
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    {
        let c = e.committed();
        // The granter itself gains ＜Blocker＞ via the aura (no per-instance buff).
        assert!(crate::has_keyword(c, &reg, 1, Property::Blocker));
        assert!(!c.players[0].battle[0].buffs.iter().any(|_| true));
        assert_eq!(c.timed_auras.len(), 1);
    }
    // A Digimon entering LATER also gets the aura keyword (the Q1255 property).
    {
        // Inject a later instance directly onto the committed game and re-read.
        let c = e.committed();
        let mut g2 = c.clone();
        g2.players[0].battle.push(on_field(2, "RKE3"));
        g2.players[0].battle.push(on_field(3, EGG.number));
        g2.players[0].battle.push(on_field(4, TAMER.number));
        assert!(crate::has_keyword(&g2, &reg, 3, Property::Blocker));
        assert!(!crate::has_keyword(&g2, &reg, 4, Property::Blocker));
        g2.players[0].battle[3].buffs.push(Buff::rule(
            BuffKind::TreatTamerAsDigimon { dp: 3000 },
            crate::DurationData::ThisTurn,
        ));
        assert!(crate::has_keyword(&g2, &reg, 4, Property::Blocker));
        assert!(
            crate::has_keyword(&g2, &reg, 2, Property::Blocker),
            "a later-entering Digimon also gains the aura keyword"
        );
    }
}

#[test]
fn m13_timed_aura_ages_out_at_end_of_next_turn() {
    // Proof: `UntilEndOfYourNextTurn` applied on the holder's own turn resolves to
    // `UntilEndOfTurnCount(turn_count + 2)`. With main_game() turn_count=1 that is 3, so the
    // aura lives through end-of-tc-1 and end-of-tc-2, and finally expires at end-of-tc-3.
    //
    // Load-bearing: reverting `clear_expiring_buffs` so it does NOT age `timed_auras` causes this
    // test to FAIL (the third-pass assertion `timed_auras.is_empty()` holds false).
    //
    // Turn cycle:
    //   tc=1, p0 Main  → ActivateMain → aura UntilEndOfTurnCount(3) applied
    //   Pass 1         → end tc=1, clear_expiring_buffs(1) → 1 < 3 → survives → p1 Main tc=2
    //   [assert still present at p1's Main — intermediate handover #1]
    //   Pass 2         → end tc=2, clear_expiring_buffs(2) → 2 < 3 → survives → p0 Main tc=3
    //   [assert still present at p0's Main tc=3 — intermediate handover #2]
    //   Pass 3         → end tc=3, clear_expiring_buffs(3) → 3 >= 3 → EXPIRES → p1 Main tc=4
    //   [assert gone: no keyword + timed_auras.is_empty()]
    //
    // Exact handover count: 2 intermediate handovers (after Pass 1 and Pass 2); aura gone after
    // Pass 3 (the 3rd pass total, the 2nd after the initial existing assertion).
    let reg = Registry::new(vec![&M13_GRANTER]);
    let mut g = main_game();
    g.players[0].battle.push(on_field(1, "M13G"));
    // Give each player enough deck cards to survive every draw (p1 draws at tc=2, p0 at tc=3).
    g.players[0].deck = vec!["M13G".into(); 3];
    g.players[1].deck = vec!["M13G".into(); 3];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    assert!(
        crate::has_keyword(e.committed(), &reg, 1, Property::Blocker),
        "aura immediately in effect after granting"
    );

    // Helper: advance from current Main to the next player's Main by passing.
    // In this test setup no decisions arise (empty hand, no breeding, no effects on pass).
    fn hand_over(e: &mut Engine) {
        let r = e.act(Action::Pass);
        // No decisions should arise in this test (empty breeding, no triggers on pass).
        assert_eq!(
            r,
            StepResult::Idle,
            "hand_over: unexpected decision during Pass"
        );
    }

    // Pass 1: end of tc=1 → aura survives → now at p1's Main (tc=2).
    hand_over(&mut e);
    assert!(
        crate::has_keyword(e.committed(), &reg, 1, Property::Blocker),
        "intermediate handover 1: aura still alive at opponent's Main (tc=2)"
    );
    assert_eq!(
        e.committed().turn_count,
        2,
        "engine is now at tc=2 (opponent's turn)"
    );

    // Pass 2: end of tc=2 → aura survives (2 < 3) → now at p0's Main (tc=3).
    hand_over(&mut e);
    assert!(
        crate::has_keyword(e.committed(), &reg, 1, Property::Blocker),
        "intermediate handover 2: aura still alive at holder's Main (tc=3, before their turn ends)"
    );
    assert_eq!(
        e.committed().turn_count,
        3,
        "engine is now at tc=3 (holder's next turn)"
    );
    assert!(
        !e.committed().timed_auras.is_empty(),
        "aura still registered"
    );

    // Pass 3: end of tc=3 → clear_expiring_buffs(3) → 3 >= 3 → aura EXPIRES → p1's Main tc=4.
    hand_over(&mut e);
    let c = e.committed();
    assert!(
        !crate::has_keyword(c, &reg, 1, Property::Blocker),
        "after end-of-tc-3 the aura must have expired: Blocker is gone"
    );
    assert!(
        c.timed_auras.is_empty(),
        "timed_auras vec must be empty after expiry"
    );
}

// ═══════════════════ M7: opponent-chooser field-Digimon pick + SwitchAttackTarget ═══════════════════

static M7_SWITCH_PROMPT: PromptRef = PromptRef::new("switch?", "switch?", "switch?", "switch?");

// [When Attacking] the OPPONENT may switch the attack to 1 of their OWN unsuspended Digimon
// (BT4-075 Blastmon shape, Q1224-27).
static M7_ATTACKER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let opp = 1 - ctx.controller;
                // The opponent's own UNSUSPENDED field Digimon are the redirect options.
                let opts: Vec<crate::InstanceRef> =
                    ctx.all_digimons(crate::FilterData::opponent_digimon().suspended(false));
                // The OPPONENT chooses (0-or-1, optional).
                let chosen = ctx.pick_from_iids_for_prompt(opp, opts, 0, 1, &M7_SWITCH_PROMPT)?;
                match chosen.first() {
                    Some(iid) => Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::SwitchAttackTarget {
                            target: crate::AttackTargetData::Digimon(iid.clone()),
                        },
                    ])),
                    None => Ok(crate::OutcomeData::Nothing),
                }
            },
        },
    )],
    ..dgm("M7A", &[Color::Black], 6, 13000)
};

#[test]
fn m7_opponent_chooser_switches_attack_target() {
    let reg = Registry::new(vec![&M7_ATTACKER, &ROOKIE_L3]);
    let mut g = main_game();
    // Attacker (p0) attacks the PLAYER; the defender (p1) then redirects onto their own Digimon.
    g.players[0].battle.push(on_field(1, "M7A"));
    let mut def = on_field(10, "RKE3");
    def.suspended = false; // an unsuspended defender Digimon (the redirect option)
    g.players[1].battle.push(def);
    g.players[1].security = vec!["RKE3".into(), "RKE3".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    // The [When Attacking] effect pauses for the OPPONENT's switch decision.
    assert_eq!(r, StepResult::AwaitDecision);
    // The defender redirects onto their own Digimon (iid 10).
    let r = e.answer_choice(Answer::Iids(vec![10]));
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    // The 13000 attacker beat the 2000 defender in battle (target switched to the Digimon), so the
    // defender is deleted and NO security was checked (the attack no longer targets the player).
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the redirected-to Digimon lost the battle and was deleted"
    );
    assert_eq!(
        c.players[1].security.len(),
        2,
        "security untouched — the attack was redirected away from the player"
    );
}

// ═══════════════════ M8: optional Digimon-only granted attack (Chaosmon) ═══════════════════

// [Main] (stand-in for [When Digivolving]): unsuspend self, grant AttackUnsuspended, then optional
// Digimon-only attack — honouring AttackUnsuspended, normal summoning sickness (Q1241).
static M8_CHAOS: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let me = ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0));
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Unsuspend { iid: me.clone() },
                    crate::OpData::AllowAttackUnsuspended {
                        iid: me.clone(),
                        scope: AttackUnsuspendedScope::Any,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::OptionalDigimonAttack {
                        attacker: me,
                        scope: OptionalAttackScope::Digimon,
                        end_of_turn: false,
                    },
                ]))
            },
        },
    )],
    ..dgm("M8C", &[Color::White], 7, 14000)
};

#[test]
fn m8_optional_attack_hits_unsuspended_digimon_only() {
    let reg = Registry::new(vec![&M8_CHAOS, &ROOKIE_L3]);
    let mut g = main_game();
    // The attacker is NOT freshly played (entered an earlier turn ⇒ no summoning sickness).
    g.players[0].battle.push(on_field(1, "M8C"));
    // An UNSUSPENDED opponent Digimon — only reachable because of AttackUnsuspended.
    g.players[1].battle.push(on_field(10, "RKE3"));
    g.players[1].security = vec!["RKE3".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::ActivateMain { iid: 1 });
    // The optional attack offers the unsuspended opponent Digimon (decline + 1 target).
    assert_eq!(r, StepResult::AwaitDecision);
    let r = e.answer_choice(Answer::Iids(vec![10])); // attack it
    assert_eq!(r, StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[1].battle.iter().any(|i| i.iid == 10),
        "the 14000 attacker deleted the unsuspended opponent Digimon"
    );
    // Player-attack was never offered (Digimon-only, Q1243) — security stays full.
    assert_eq!(c.players[1].security.len(), 1);
}

#[test]
fn m8_optional_attack_respects_summoning_sickness() {
    // A freshly-PLAYED attacker (played_this_turn) can't attack — Q1241, sickness NOT waived.
    let reg = Registry::new(vec![&M8_CHAOS, &ROOKIE_L3]);
    let mut g = main_game();
    let mut atk = on_field(1, "M8C");
    atk.played_this_turn = true; // summoning sickness
    g.players[0].battle.push(atk);
    g.players[1].battle.push(on_field(10, "RKE3"));
    let mut e = Engine::new(g, &reg);
    // No legal attack ⇒ the optional attack offers nothing and resolves silently (unsuspend + grant
    // still apply, but no decision is raised).
    let r = e.act(Action::ActivateMain { iid: 1 });
    assert_eq!(r, StepResult::Idle, "a sick attacker is offered no attack");
    let c = e.committed();
    assert!(
        c.players[1].battle.iter().any(|i| i.iid == 10),
        "the opponent Digimon was not attacked (summoning sickness, Q1241)"
    );
}
