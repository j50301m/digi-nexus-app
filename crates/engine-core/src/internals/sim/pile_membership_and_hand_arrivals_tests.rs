//! The engine facts the second read-source round of rests on: a face-down digivolution
//! card still counts (§4-3-2), a play event names the card as it entered (Q737/Q738, Q2342), a
//! Digimon returning to hand is broadcast (BT14-030), and a security search can ask for a card type.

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

static A3: CardDef = dgm("S464-A3", 3);
static B4: CardDef = dgm("S464-B4", 4);
static OPT: CardDef = CardDef {
    number: "S464-OPT",
    name: "S464-OPT",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};
static LISTENER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenCardReturnedToHand,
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
    ..dgm("S464-LISTEN", 3)
};
static PLAY_LISTENER: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenPlayedByEffect,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        },
    )],
    ..dgm("S464-PLISTEN", 3)
};
static TAMER: CardDef = CardDef {
    number: "S464-TAMER",
    name: "S464-TAMER",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
static PICK: PromptRef = PromptRef::new("pick", "pick", "pick", "pick");

fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
}

fn main_game() -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 50;
    g
}

fn ctx_for<'a>(g: &'a Game, reg: &'a Registry) -> Ctx<'a> {
    Ctx::new(
        g,
        reg,
        Some(1),
        Some(A3.number.into()),
        0,
        crate::LiveEvent::TurnEnded,
        When::EndOfTurn,
        None,
        None,
        None,
        &[],
        0,
    )
}

#[test]
fn a_face_down_digivolution_card_still_counts_for_no_digivolution_cards() {
    let reg = Registry::new(vec![&A3, &B4]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[A3.number]));
    g.players[1]
        .battle
        .push(inst(10, &[B4.number]).with_facedown_digivolution(vec![A3.number.into()]));
    g.players[1].battle.push(inst(11, &[B4.number]));
    let ctx = ctx_for(&g, &reg);
    assert_eq!(
        ctx.all_digimons(crate::FilterData::opponent_digimon().max_digivolution_cards(0)),
        vec![ctx.game.test_reference(11)],
        "§4-3-2: the face-down card is a digivolution card, so 10 is not bare"
    );
}

#[test]
fn a_play_event_names_the_card_as_it_entered() {
    let reg = Registry::new(vec![&A3, &B4, &PLAY_LISTENER]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[PLAY_LISTENER.number]));
    g.players[0].trash = vec![B4.number.into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: 0,
            zone: Zone::Trash,
            index: 0,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    let named = sim
        .game
        .pending
        .iter()
        .any(|pe| pe.event.digimon_plays().any(|play| play.card == B4.number));
    drop(sim);
    assert!(
        named,
        "the queued play event carries the played card's number"
    );
}

#[test]
fn a_digimon_returned_to_hand_is_broadcast_to_the_other_field() {
    let reg = Registry::new(vec![&A3, &B4, &LISTENER]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[A3.number]));
    g.players[0].battle.push(inst(10, &[LISTENER.number])); // the listener is on the OTHER field
    g.players[1].battle.push(inst(11, &[B4.number]));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(vec![crate::OpData::ReturnToHand { iid: 11 }], None, 0, 0)
        .expect("no pause");
    let fired = sim.game.pending.iter().find(|pe| {
        pe.iid == Some(10)
            && matches!(&pe.event, crate::LiveEvent::CardReturnedToHand { members } if members.len() == 1 && members[0].iid == 11 && members[0].owner == 1 && members[0].card == B4.number)
    });
    // §15-4-5: the trigger is derived inside the window that returned the card, so it must carry
    // a queue identity — an unqueued (zero) sequence is invisible to that window's batch.
    let sequence = fired.map(|pe| pe.sequence);
    drop(sim);
    assert!(
        sequence.is_some_and(|s| s > 0),
        "the listener on the other field was offered the return with a queue identity: {sequence:?}"
    );
    assert_eq!(g.players[1].hand, vec![B4.number.to_string()]);
}

// §15-12-1-4: a Tamer an effect treats as a Digimon is a Digimon, so its return is
// 「デジモンが手札に戻った」.
#[test]
fn a_tamer_treated_as_a_digimon_returning_is_broadcast() {
    let reg = Registry::new(vec![&A3, &LISTENER, &TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[A3.number]));
    g.players[1].battle.push(inst(10, &[LISTENER.number]));
    g.players[1].battle.push(inst(11, &[TAMER.number]));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![
            crate::OpData::TreatTamerAsDigimon {
                iid: 11,
                dp: 3000,
                duration: crate::DurationData::ThisTurn,
            },
            crate::OpData::ReturnToHand { iid: 11 },
        ],
        None,
        0,
        0,
    )
    .expect("no pause");
    let fired = sim
        .game
        .pending
        .iter()
        .any(|pe| matches!(&pe.event, crate::LiveEvent::CardReturnedToHand { members } if members.iter().any(|m| m.iid == 11)));
    drop(sim);
    assert!(
        fired,
        "a Tamer treated as a Digimon returning is a Digimon returning"
    );
    assert_eq!(g.players[1].hand, vec![TAMER.number.to_string()]);
}

#[test]
fn a_security_search_can_ask_for_a_card_type() {
    let reg = Registry::new(vec![&A3, &B4, &OPT]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[A3.number]));
    g.players[0].security = vec![
        SecCard::down(OPT.number.into()),
        SecCard::down(B4.number.into()),
    ];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    let paused = sim.apply_sequence(
        vec![crate::OpData::SearchSecurityToHand {
            player: 0,
            any_traits: Vec::new(),
            card_type: Some(CardType::Digimon),
            prompt: PICK.clone(),
        }],
        None,
        0,
        0,
    );
    let Err(need) = paused else {
        panic!("the search pauses on the pick");
    };
    let DecisionKind::ChooseCards { options, .. } = &need.0.kind else {
        panic!("a card pick, got {:?}", need.0.kind);
    };
    assert_eq!(
        options,
        &vec![B4.number.to_string()],
        "only the Digimon card is offered"
    );
}

#[test]
fn a_tamer_returned_to_hand_keeps_its_event_kind() {
    let reg = Registry::new(vec![&A3, &LISTENER, &TAMER]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[A3.number]));
    g.players[1].battle.push(inst(10, &[LISTENER.number]));
    g.players[1].battle.push(inst(11, &[TAMER.number]));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(vec![crate::OpData::ReturnToHand { iid: 11 }], None, 0, 0)
        .expect("no pause");
    let event = &sim
        .game
        .pending
        .iter()
        .find(|pe| matches!(pe.event, crate::LiveEvent::CardReturnedToHand { .. }))
        .expect("actual hand return")
        .event;
    let crate::LiveEvent::CardReturnedToHand { members } = event else {
        unreachable!()
    };
    let facts = members[0].facts.as_ref().unwrap();
    assert!(facts.is_tamer);
    assert!(!facts.is_digimon);
    assert_eq!(sim.game.players[1].hand, vec![TAMER.number.to_string()]);
}

#[test]
fn simultaneous_rule_redirects_return_all_members_but_add_only_real_hand_cards() {
    static HAND: CardDef = CardDef {
        number: "S464-HAND-WATCHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::CardAddedToHand,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    let mother = crate::cards::card("EX2-007").unwrap();
    let token = crate::cards::card("BT19-TaomonToken").unwrap();
    let marine = crate::cards::card("BT14-030").unwrap();
    let registry = Registry::new(vec![mother, token, marine, &HAND, &A3]);
    let mut game = main_game();
    game.players[0].battle = vec![
        inst(1, &[marine.number]),
        inst(2, &[mother.number]),
        inst(3, &[token.number]),
        inst(4, &[A3.number]),
        inst(5, &[HAND.number]),
    ];
    let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
    let source = Some(crate::sim::EffectSource::effect(
        marine.number,
        crate::sim::BoxIdx::Effect(0),
    ));
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::ReturnToHand {
                targets: vec![2, 3, 4],
            }
            .into_ops(),
            source,
            0,
            0,
        )
        .unwrap();
    assert!(applied.cost_paid());
    let returned = sim
        .game
        .pending
        .iter()
        .find_map(|pending| match &pending.event {
            crate::LiveEvent::CardReturnedToHand { members } => Some(members),
            _ => None,
        })
        .unwrap();
    assert_eq!(returned.len(), 3);
    assert!(
        returned
            .iter()
            .all(|m| m.facts.as_ref().is_some_and(|f| f.is_digimon))
    );
    assert!(sim.game.pending.iter().any(|pending| matches!(
        pending.event,
        crate::LiveEvent::CardAddedToHand {
            player: 0,
            count: 1
        }
    )));
    assert_eq!(sim.game.pending.len(), 2);
    assert_eq!(sim.game.players[0].hand, [A3.number]);
    assert_eq!(sim.game.players[0].egg_deck, [mother.number]);
}

#[test]
fn a_token_returned_to_hand_satisfies_return_timing_without_growing_hand() {
    static TOKEN: CardDef = CardDef {
        token: true,
        ..dgm("S464-TOKEN", 3)
    };
    let reg = Registry::new(vec![&A3, &LISTENER, &TOKEN]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[A3.number]));
    g.players[1].battle.push(inst(10, &[LISTENER.number]));
    g.players[1].battle.push(inst(11, &[TOKEN.number]));
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(vec![crate::OpData::ReturnToHand { iid: 11 }], None, 0, 0)
        .expect("no pause");
    let fired = sim
        .game
        .pending
        .iter()
        .any(|pe| matches!(pe.event, crate::LiveEvent::CardReturnedToHand { .. }));
    drop(sim);
    assert!(
        fired,
        "§15-1-9: leaving the game still satisfies the requested return condition"
    );
    assert!(g.players[1].hand.is_empty());
}

// §8-1-2-1: a `[Special Digivolution Condition]` line the `DigivolveReq` form cannot express
// (EX12-076 "Multicolor 6 from Lv.6") is a printed requirement, so the trash-origin digivolution
// respects it like the hand origin does.
#[test]
fn a_special_condition_line_is_offered_from_the_trash_too() {
    fn lv6(c: &crate::LiveCard<'_>) -> bool {
        c.is_level(6)
    }
    static INTO: CardDef = CardDef {
        conditional_digivolve_from: &[ConditionalDigivolveFrom {
            from_pred: Some(lv6),
            cost: 6,
            condition: |_| true,
            ..ConditionalDigivolveFrom::CONDITION
        }],
        ..dgm("S464-INTO", 7)
    };
    static SRC6: CardDef = dgm("S464-SRC6", 6);
    let reg = Registry::new(vec![&INTO, &SRC6]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[SRC6.number]));
    g.players[0].trash = vec![(INTO.number.to_string()).into()];
    g.players[0].deck = vec![(SRC6.number.to_string()).into()];
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::EffectDigivolveFromTrash {
            controller: 0,
            target: 1,
            trash_index: 0,
            payment: Payment::WithoutPaying,
            requirements: RequirementMode::RESPECT,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    drop(sim);
    assert_eq!(
        g.players[0].battle[0].stack_top().map(String::as_str),
        Some(INTO.number),
        "the special-condition line accepted the Lv.6 source from the trash"
    );
}

// §8-1-2-2: "can't ignore digivolution requirements" (BT8-059) voids an effect-box alternate line,
// which ignores the printed requirements — not a `[Special Digivolution Condition]` line, which IS
// a printed requirement (EX12-076 "Multicolor 6", BT23-101 "[Erika Mishima]: Cost 3").
#[test]
fn the_ignore_requirements_lock_voids_effect_box_lines_but_not_special_conditions() {
    fn lv6(c: &crate::LiveCard<'_>) -> bool {
        c.is_level(6)
    }
    static LOCK: CardDef = CardDef {
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::IgnoreDigivolveRequirements,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..dgm("S464-LOCK", 3)
    };
    static COND: CardDef = CardDef {
        conditional_digivolve_from: &[ConditionalDigivolveFrom {
            from_pred: Some(lv6),
            cost: 6,
            condition: |_| true,
            ..ConditionalDigivolveFrom::CONDITION
        }],
        ..dgm("S464-COND", 7)
    };
    static EFFECT_BOX: CardDef = CardDef {
        conditional_digivolve_from: &[ConditionalDigivolveFrom {
            from_pred: Some(lv6),
            cost: 6,
            condition: |_| true,
            ..ConditionalDigivolveFrom::EFFECT_BOX
        }],
        ..dgm("S464-EBOX", 7)
    };
    static SRC6: CardDef = dgm("S464-SRC6", 6);
    let reg = Registry::new(vec![&LOCK, &COND, &EFFECT_BOX, &SRC6]);
    let run = |into: &'static str, from_trash: bool| -> bool {
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &[SRC6.number]));
        g.players[1].battle.push(inst(10, &[LOCK.number])); // the opponent's lock binds both players
        if from_trash {
            g.players[0].trash = vec![(into.to_string()).into()];
        } else {
            g.players[0].hand = vec![(into.to_string()).into()];
        }
        g.players[0].deck = vec![(SRC6.number.to_string()).into()];
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        let op = if from_trash {
            crate::OpData::EffectDigivolveFromTrash {
                controller: 0,
                target: 1,
                trash_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }
        } else {
            crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 1,
                hand_index: 0,
                payment: Payment::WithoutPaying,
                requirements: RequirementMode::RESPECT,
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            }
        };
        sim.apply_sequence(vec![op], None, 0, 0).expect("no pause");
        drop(sim);
        g.players[0].battle[0].stack_top().map(String::as_str) == Some(into)
    };
    assert!(
        run(COND.number, false),
        "a special-condition line from the hand survives the lock"
    );
    assert!(
        run(COND.number, true),
        "a special-condition line from the trash survives the lock"
    );
    assert!(
        !run(EFFECT_BOX.number, false),
        "an effect-box line from the hand is voided by the lock"
    );
}

// §8-1-2-1: a source that meets a `[Special Digivolution Condition]` line ignores nothing, so an
// "ignore requirements" digivolution onto it is not a real ignore — the BT8-059 lock does not
// bite, and the "can this card digivolve normally" question answers yes.
#[test]
fn a_met_special_condition_line_is_not_an_ignored_requirement() {
    fn lv6(c: &crate::LiveCard<'_>) -> bool {
        c.is_level(6)
    }
    static LOCK: CardDef = CardDef {
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::IgnoreDigivolveRequirements,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..dgm("S464-LOCK2", 3)
    };
    static COND: CardDef = CardDef {
        conditional_digivolve_from: &[ConditionalDigivolveFrom {
            from_pred: Some(lv6),
            cost: 6,
            condition: |_| true,
            ..ConditionalDigivolveFrom::CONDITION
        }],
        ..dgm("S464-COND2", 7)
    };
    static SRC6: CardDef = dgm("S464-SRC6B", 6);
    static SRC5: CardDef = dgm("S464-SRC5B", 5);
    let reg = Registry::new(vec![&LOCK, &COND, &SRC6, &SRC5]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[SRC6.number]));
    g.players[0].battle.push(inst(2, &[SRC5.number]));
    g.players[1].battle.push(inst(10, &[LOCK.number]));
    g.players[0].hand = vec![(COND.number.to_string()).into()];
    g.players[0].deck = vec![(SRC6.number.to_string()).into()];
    let (accepts6, accepts5) = {
        let ctx = Ctx::new(
            &g,
            &reg,
            None,
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &[],
            0,
        );
        (
            ctx.digivolve_line_accepts(1, COND.number),
            ctx.digivolve_line_accepts(2, COND.number),
        )
    };
    assert!(accepts6, "the Lv.6 meets the special condition");
    assert!(!accepts5, "the Lv.5 does not");
    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
    sim.apply_sequence(
        vec![crate::OpData::EffectDigivolveFromHand {
            target: 1,
            hand_index: 0,
            payment: Payment::Specified(0),
            controller: 0,
            requirements: RequirementMode::IGNORE_ALL,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }],
        None,
        0,
        0,
    )
    .expect("no pause");
    drop(sim);
    assert_eq!(
        g.players[0].battle[0].stack_top().map(String::as_str),
        Some(COND.number),
        "meeting the printed condition is not ignoring it: the lock does not bite"
    );
}

// One answer to "which printed lines accept this source": a `[Special Digivolution Condition]`
// line counts for a breeding-area source (§3-4-7-3: a condition, not an effect), for "its
// digivolution cost", and for the ＜Blast Digivolve＞ source list (Q5191: EX10-074's SDC coexists
// with the keyword).
#[test]
fn a_special_condition_line_is_one_of_the_printed_lines_everywhere() {
    fn lv6(c: &crate::LiveCard<'_>) -> bool {
        c.is_level(6)
    }
    static COND: CardDef = CardDef {
        conditional_digivolve_from: &[ConditionalDigivolveFrom {
            from_pred: Some(lv6),
            cost: 6,
            condition: |_| true,
            ..ConditionalDigivolveFrom::CONDITION
        }],
        ..dgm("S464-COND3", 7)
    };
    static SRC6: CardDef = dgm("S464-SRC6C", 6);
    static SRC5: CardDef = dgm("S464-SRC5C", 5);
    let reg = Registry::new(vec![&COND, &SRC6, &SRC5]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[SRC6.number]));
    g.players[0].battle.push(inst(2, &[SRC5.number]));
    g.players[0].breeding.push(inst(3, &[SRC6.number]));
    g.players[0].hand = vec![(COND.number.to_string()).into()];
    let ctx = Ctx::new(
        &g,
        &reg,
        None,
        None,
        0,
        crate::LiveEvent::TurnEnded,
        When::EndOfTurn,
        None,
        None,
        None,
        &[],
        0,
    );
    assert!(
        ctx.digivolve_line_accepts(3, COND.number),
        "a breeding-area Lv.6 meets the condition"
    );
    assert_eq!(
        ctx.digivolve_line_cost(1, COND.number),
        Some(6),
        "its digivolution cost is the line's"
    );
    assert_eq!(ctx.digivolve_line_cost(2, COND.number), None);
    assert_eq!(
        ctx.blast_digivolve_sources(COND.number),
        vec![ctx.game.test_reference(1)],
        "the battle-area Lv.6 is a ＜Blast Digivolve＞ source through the condition line"
    );
}

// §8-1-2-1: a printed line's "[X] w/[Y] in digivolution cards" half (BT18-071) is part of the
// requirement, so a source without [Y] under it is not accepted by any of the three readers.
#[test]
fn a_line_needing_a_card_under_the_source_is_not_met_by_the_top_alone() {
    static INTO: CardDef = CardDef {
        digivolve: &[DigivolveReq {
            name_exact: Some("Sephmon"),
            under_name: Some("Mercmon"),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..dgm("S464-INTO2", 6)
    };
    static SEPH: CardDef = CardDef {
        name: "Sephmon",
        ..dgm("S464-SEPH", 4)
    };
    static MERC: CardDef = CardDef {
        name: "Mercmon",
        ..dgm("S464-MERC", 3)
    };
    let reg = Registry::new(vec![&INTO, &SEPH, &MERC]);
    let mut g = main_game();
    g.players[0].battle.push(inst(1, &[SEPH.number])); // bare: nothing under it
    g.players[0]
        .battle
        .push(inst(2, &[MERC.number, SEPH.number])); // [Mercmon] under it
    g.players[0].hand = vec![(INTO.number.to_string()).into()];
    let ctx = Ctx::new(
        &g,
        &reg,
        None,
        None,
        0,
        crate::LiveEvent::TurnEnded,
        When::EndOfTurn,
        None,
        None,
        None,
        &[],
        0,
    );
    assert!(!ctx.digivolve_line_accepts(1, INTO.number));
    assert!(ctx.digivolve_line_accepts(2, INTO.number));
    assert_eq!(ctx.digivolve_line_cost(1, INTO.number), None);
    assert_eq!(ctx.digivolve_line_cost(2, INTO.number), Some(4));
    assert_eq!(
        ctx.blast_digivolve_sources(INTO.number),
        vec![ctx.game.test_reference(2)]
    );
}
