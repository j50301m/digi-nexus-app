//! BT20-037 Chaosmon: Valdur Arm（カオスモン：ヴァロドゥルアーム） — Digimon / Yellow·Green (DUAL) / Lv.7 / DP 15000 / play cost 15 /
//!   Mega / Vaccine / [Unique].
//! Digivolve: Yellow·Green Lv.6: Cost 5.
//! [Effect]
//!   [Special Digivolution Condition] [DNA Digivolve] Yellow Lv.6 + green/black Lv.6: Cost 0
//!   ＜Security A.+1＞
//!   ＜Partition (Yellow Lv.6 & Green/Black Lv.6)＞ (When this Digimon with each of the specified
//!     digivolution cards would leave the battle area other than by your effects or a battle, you may
//!     play 1 each of the specified cards without paying the costs.)
//!   [When Digivolving] For each of this Digimon's level 6 digivolution cards, suspend 1 of your
//!     opponent's Digimon or Tamers and gain 1 memory. Then, none of their Digimon or Tamers can
//!     activate [On Play] effects or unsuspend until the end of their turn.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4347, Q4348, Q4718, §4-24, §8-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_037::SUSPEND_PICK;

fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            ctx.game
                .live_top(ctx.registry, &i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// Q4347: scale one resolution by the initial Lv.6 source count.
fn level6_under_card_count(ctx: &Ctx, me: Iid) -> usize {
    let Some(inst) = ctx.game.instance(&me) else {
        return 0;
    };
    inst.under_cards(ctx.registry)
        .filter(|(_, d)| d.printed_level().equal_to(6))
        .count()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let count = level6_under_card_count(ctx, me);
    let candidates = opponent_digimon_or_tamers(ctx);
    let n = count.min(candidates.len()).min(u8::MAX as usize) as u8;
    if n == 0 {
        return gain_then_lock(ctx, count);
    }
    let ops = Simultaneous::Suspend {
        targets: ctx.pick_from_iids_prompt(candidates, n, n, &SUSPEND_PICK)?,
    }
    .into_ops();
    if ops.is_empty() {
        gain_then_lock(ctx, count)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            gain_then_lock(ctx, count)
        }))
    }
}

fn gain_then_lock(ctx: &Ctx, count: usize) -> RunResult {
    if count == 0 {
        lock_opponents(ctx)
    } else {
        Ok(Outcome::then_sequence(
            vec![Op::GainMemory {
                player: ctx.controller,
                delta: count as i32,
            }],
            |ctx, _| lock_opponents(ctx),
        ))
    }
}

fn lock_opponents(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::AddTimedFieldRestriction {
            controller: ctx.controller,
            restriction: Restriction::OnPlayEffects,
            side: AuraSide::Opponent,
            recipient: crate::FieldRecipient::All,
            duration: until_their_turn_end(ctx),
        },
        Op::AddTimedFieldRestriction {
            controller: ctx.controller,
            restriction: Restriction::Unsuspend,
            side: AuraSide::Opponent,
            recipient: crate::FieldRecipient::All,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-037",
    name: "カオスモン：ヴァロドゥルアーム",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // Printed "Yellow/Green Lv.6 cost 5" = §4-24 OR → two single-colour lines (NOT one AND line).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Yellow Lv.6 + green/black Lv.6: Cost 0. The right slot is green OR black, which a
    // single `DnaSourceSpec.color` can't express → TWO `DnaReq` entries (the `dna` slice is OR'd).
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            cost: 0,
        },
    ],
    traits: &[crate::TypeTrait::UNIQUE],
    properties: &[
        Property::SecurityAttack(1),
        // N3 ＜Partition (Yellow Lv.6 & Green/Black Lv.6)＞ — a colour-OR-set + level matcher per slot.
        Property::Partition {
            specs: &[
                PartitionSpec {
                    colors: &[Color::Yellow],
                    level: Some(6),
                    name: None,
                },
                PartitionSpec {
                    colors: &[Color::Green, Color::Black],
                    level: Some(6),
                    name: None,
                },
            ],
        },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] For each of this Digimon's level 6 digivolution cards, suspend 1 of your opponent's Digimon or Tamers and gain 1 memory. Then, none of their Digimon or Tamers can activate [On Play] effects or unsuspend until the end of their turn.",
            "【進化時】このデジモンの進化元のLv.6のカード1枚ごとに、相手のデジモン/テイマー1体をレストさせ、メモリー+1。その後、相手のターン終了まで、相手のデジモン/テイマー全ての【登場時】効果は発揮せず、アクティブにならない。",
            "【進化時】此數碼寶貝的進化元中每有1張Lv.6的卡片，使對方1隻數碼寶貝/馴獸師休息、記憶體+1。之後，在對方回合結束前，對方全數數碼寶貝/馴獸師不會發揮【登場時】效果、無法為活動狀態。",
            "【进化时】此数码宝贝的进化源中每有1张Lv.6卡牌，将对方的1只数码宝贝/驯兽师转换为休息状态，且内存值+1。此后，直到对方的回合结束为止，对方的所有数码宝贝/驯兽师不发动【登场时】效果，且无法转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW6: CardDef = CardDef {
        number: "T-Y6",
        name: "Yellow6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BLACK6: CardDef = CardDef {
        number: "T-B6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    const OPP_D: CardDef = CardDef {
        number: "T-OD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Opponent Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with an [On Play] that gains them 2 memory — the OnPlayEffects-lock probe.
    static OPP_ONPLAY: CardDef = CardDef {
        number: "T-OPL",
        name: "OnPlaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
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
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn restore_engine<'r>(engine: &mut Engine<'r>, reg: &'r Registry) {
        let decision = engine.decision().cloned();
        let before = serde_json::to_value(player_view(engine.game(), 0, reg).unwrap()).unwrap();
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        *engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), reg);
        assert_eq!(engine.decision(), decision.as_ref());
        assert_eq!(
            serde_json::to_value(player_view(engine.game(), 0, reg).unwrap()).unwrap(),
            before
        );
    }

    fn assert_all_opponent_locks(engine: &Engine<'_>, reg: &Registry) {
        let view = player_view(engine.committed(), 0, reg).unwrap();
        assert_eq!(view.field_effects.len(), 2);
        for row in &view.field_effects {
            assert_eq!(row.subject, "field");
            assert_eq!(row.affected, vec![1]);
            assert_eq!(row.origin.as_ref().unwrap().card, CARD.number);
        }
        for card in &view.players[1].battle {
            for restriction in ["Unsuspend", "OnPlayEffects"] {
                assert!(
                    card.modifiers.iter().any(|modifier| matches!(
                        modifier,
                        crate::ModifierView::Restrict(value) if value == restriction
                    )),
                    "{restriction} on {}",
                    card.iid
                );
            }
        }
    }

    // The DNA lines + DUAL OR digivolve lines + printed icons are present.
    #[test]
    fn dna_lines_and_icons() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-037"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "printed ＜Security A.+1＞"
        );
        // Two DNA entries: Yellow+Green and Yellow+Black (the green/black OR).
        assert_eq!(CARD.dna.len(), 2);
        assert!(CARD
            .dna
            .iter()
            .any(|r| r.right.color == Some(Color::Green) && r.left.color == Some(Color::Yellow)));
        assert!(CARD
            .dna
            .iter()
            .any(|r| r.right.color == Some(Color::Black) && r.left.color == Some(Color::Yellow)));
        assert!(
            CARD.dna
                .iter()
                .all(|r| r.cost == 0 && r.left.level == Some(6) && r.right.level == Some(6))
        );
        // DUAL = two single-colour digivolve lines (never a &[Yellow, Green] AND line).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(6) && r.cost == 5)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(6) && r.cost == 5)
        );
        // N3 ＜Partition＞ specs.
        let part = CARD
            .properties
            .iter()
            .find_map(|p| match p {
                Property::Partition { specs } => Some(*specs),
                _ => None,
            })
            .expect("Partition icon");
        assert_eq!(part.len(), 2);
        assert_eq!(
            part[0],
            PartitionSpec {
                colors: &[Color::Yellow],
                level: Some(6),
                name: None
            }
        );
        assert_eq!(
            part[1],
            PartitionSpec {
                colors: &[Color::Green, Color::Black],
                level: Some(6),
                name: None
            }
        );
    }

    // DNA digivolve (Yellow Lv.6 + Black Lv.6, the green/black OR) — the two-source DNA line lands at
    // cost 0, then [When Digivolving] with TWO Lv.6 under-cards suspends 2 opponents + gains 2 memory.
    #[test]
    fn dna_digivolve_suspends_per_lv6_and_locks() {
        let reg = Registry::new(vec![&CARD, &YELLOW6, &BLACK6, &OPP_D, &OPP_ONPLAY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 100; // the DNA-merged instance must not reuse a source iid
        g.players[0].battle.push(inst(1, &["T-Y6"], false)); // yellow Lv.6 source
        g.players[0].battle.push(inst(2, &["T-B6"], false)); // black Lv.6 source (the green/black OR)
        g.players[0].hand = vec!["BT20-037".into()];
        g.players[0].deck = vec!["T-Y6".into(); 3]; // §8-2-3 draw
        g.players[1].battle.push(inst(10, &["T-OD"], false)); // opp Digimon (suspend target)
        g.players[1].battle.push(inst(20, &["T-OD"], false)); // a 2nd opp Digimon (suspend target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        let mut suspended: Vec<crate::Iid> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10, 20]);
                    assert_eq!(e.game().memory, 0);
                    assert!(e.game().players[1].battle.iter().all(|i| !i.suspended));
                    suspended = options.clone();
                    e.answer_choice(Answer::Iids(options))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Two Lv.6 under-cards (Yellow6 + Black6) → suspend 2 + gain 2 memory.
        assert_eq!(
            suspended.len(),
            2,
            "suspended one opponent per Lv.6 under-card"
        );
        assert!(
            c.players[1].battle.iter().filter(|i| i.suspended).count() >= 2,
            "both opponents suspended"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "gained 1 memory per Lv.6 under-card (2 total)"
        );
        // The board-wide lock: every opponent Digimon carries OnPlayEffects + Unsuspend.
        for &iid in &[10u32, 20] {
            assert!(
                crate::state::restriction_active(
                    c,
                    &reg,
                    iid as crate::Iid,
                    Restriction::OnPlayEffects
                ),
                "OnPlayEffects on {iid}"
            );
            assert!(
                crate::state::restriction_active(
                    c,
                    &reg,
                    iid as crate::Iid,
                    Restriction::Unsuspend
                ),
                "Unsuspend on {iid}"
            );
        }
        assert!(
            player_view(c, 0, &reg)
                .expect("board query settles")
                .field_effects
                .iter()
                .any(|e| {
                    e.affected == vec![1]
                && e.modifiers
                    .iter()
                    .any(|m| matches!(m, crate::ModifierView::Restrict(r) if r == "OnPlayEffects"))
                })
        );
    }

    // [When Digivolving] via a NORMAL (non-DNA) single-source digivolve from a Yellow Lv.6 → ONE Lv.6
    // under-card → suspend 1 + gain 1 memory + board-wide lock.
    #[test]
    fn normal_digivolve_one_lv6_suspends_one() {
        let reg = Registry::new(vec![&CARD, &YELLOW6, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        // Start at 5 so paying the yellow Lv.6 digivolve cost (5) lands memory at 0; the [When
        // Digivolving] +1 then makes the final memory exactly 1 (isolating the single-Lv.6-card gain).
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y6"], false)); // a single Yellow Lv.6 source
        g.players[0].hand = vec!["BT20-037".into()];
        g.players[0].deck = vec!["T-Y6".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OD"], false));
        let mut e = Engine::new(g, &reg);
        // Yellow Lv.6 satisfies ONLY the yellow line (cost 5) → no ChooseMode, one line.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("opp")
                .suspended,
            "1 opponent suspended"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            1,
            "gained 1 memory (one Lv.6 under-card): 5 − 5 cost + 1"
        );
        assert!(
            crate::state::restriction_active(c, &reg, 10, Restriction::OnPlayEffects),
            "OnPlayEffects lock applied"
        );
    }
    #[test]
    fn normal_digivolve_can_choose_an_already_suspended_digimon_or_tamer() {
        for target in [&OPP_D, &OPP_TAMER] {
            let reg = Registry::new(vec![&CARD, &YELLOW6, &OPP_D, &OPP_TAMER]);
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 8;
            game.memory = 5;
            game.ensure_next_iid(100);
            game.players[0]
                .battle
                .push(inst(1, &[YELLOW6.number], false));
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = vec![YELLOW6.number.into(); 3];
            game.players[1]
                .battle
                .push(inst(10, &[OPP_D.number], false));
            game.players[1]
                .battle
                .push(inst(20, &[target.number], true));
            game.players[1]
                .battle
                .push(inst(30, &[OPP_TAMER.number], false));
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(legal_actions(&game, &reg).unwrap().contains(&action));
            let mut engine = Engine::new(game, &reg);
            let mut step = engine.act(action);
            let mut picks = 0;
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                restore_engine(&mut engine, &reg);
                let decision = engine.decision().unwrap();
                let answer = match decision.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::ChooseDigimon {
                        options,
                        min,
                        max,
                        allow_none,
                    } => {
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(options, &vec![10, 20, 30]);
                        assert_eq!((*min, *max, *allow_none), (1, 1, false));
                        assert_eq!(engine.game().memory, 0);
                        picks += 1;
                        Answer::Iids(vec![20])
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
                step = engine.resume(answer);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(picks, 1);
            restore_engine(&mut engine, &reg);
            let view = player_view(engine.committed(), 0, &reg).unwrap();
            assert_eq!(view.memory, 1, "5 - 5 normal digivolution cost + 1 memory");
            for card in &view.players[1].battle {
                assert_eq!(card.suspended, card.iid == 20);
            }
            assert_all_opponent_locks(&engine, &reg);
        }
    }

    #[test]
    fn dna_digivolve_counts_a_real_dual_role_tamer_once() {
        let real = crate::card_registry();
        let marcus = real.get("BT17-087").unwrap();
        let reg = Registry::new(vec![&CARD, &YELLOW6, &BLACK6, marcus]);
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.turn_count = 7;
        game.memory = -5;
        game.ensure_next_iid(100);
        game.players[0]
            .battle
            .push(inst(1, &[YELLOW6.number], false));
        game.players[0]
            .battle
            .push(inst(2, &[BLACK6.number], false));
        game.players[0].hand = vec![CARD.number.into()];
        game.players[1].hand = vec![marcus.number.into()];
        for player in &mut game.players {
            player.deck = vec![YELLOW6.number.into(); 4];
        }
        let mut engine = Engine::new(game, &reg);
        let mut suspension_picks = 0;
        let mut marcus_picks = 0;
        for action in [
            Action::PlayFromHand { player: 1, idx: 0 },
            Action::Pass,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
        ] {
            assert!(
                legal_actions(engine.committed(), &reg)
                    .unwrap()
                    .contains(&action)
            );
            let mut step = engine.act(action);
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                restore_engine(&mut engine, &reg);
                let decision = engine.decision().unwrap();
                let answer = match decision.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::ChooseDigimon {
                        options,
                        min,
                        max,
                        allow_none,
                    } => {
                        assert_eq!(options, &vec![100]);
                        assert_eq!((*min, *max, *allow_none), (1, 1, false));
                        match decision.prompt.source.as_deref() {
                            Some("BT20-037") => {
                                assert_eq!(decision.chooser, 0);
                                assert_eq!(engine.game().memory, 3);
                                suspension_picks += 1;
                            }
                            Some("BT17-087") => {
                                assert_eq!(decision.chooser, 1);
                                marcus_picks += 1;
                            }
                            other => panic!("unexpected source: {other:?}"),
                        }
                        Answer::Iids(vec![100])
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
                step = engine.resume(answer);
            }
            assert_eq!(step, StepResult::Idle);
            restore_engine(&mut engine, &reg);
            let view = player_view(engine.committed(), 0, &reg).unwrap();
            assert_eq!(view.players[1].battle.len(), 1);
            assert_eq!(view.players[1].battle[0].iid, 100);
            if suspension_picks == 0 {
                assert!(!view.players[1].battle[0].suspended);
                assert_eq!(view.players[1].battle[0].effective_dp, Some(3000));
            }
        }
        assert_eq!(suspension_picks, 1);
        assert_eq!(
            marcus_picks, 2,
            "On Play treatment and When Suspended DP grant"
        );
        let view = player_view(engine.committed(), 0, &reg).unwrap();
        assert_eq!(view.turn, 0);
        assert_eq!(view.memory, 5, "3 after Pass + 2 for the two Lv.6 sources");
        assert!(view.players[1].battle[0].suspended);
        assert_eq!(view.players[1].battle[0].effective_dp, Some(6000));
        assert_all_opponent_locks(&engine, &reg);
    }

    #[test]
    fn empty_or_failed_suspend_still_gains_initial_count_and_locks() {
        static DRIVER: CardDef = CardDef {
            number: CARD.number,
            name: CARD.name,
            card_type: CARD.card_type,
            colors: CARD.colors,
            level: CARD.level,
            dp: CARD.dp,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| when_digivolving(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        static PROTECTED: CardDef = CardDef {
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Restrict(Restriction::Suspend)]
                }),
            }],
            ..OPP_D
        };
        for (count, already_suspended) in [(0, false), (2, false), (2, true)] {
            let reg = Registry::new(vec![&DRIVER, &YELLOW6, &PROTECTED]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 0;
            let mut stack = vec!["T-Y6"; count];
            stack.push("BT20-037");
            g.players[0].battle.push(inst(1, &stack, false));
            g.players[1]
                .battle
                .push(inst(10, &["T-OD"], already_suspended));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 1 });
            let mut picks = 0;
            for _ in 0..10 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        picks += 1;
                        assert_eq!(options, vec![10]);
                        assert_eq!(e.game().memory, 0);
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(picks, usize::from(count > 0));
            let c = e.committed();
            assert_eq!(c.memory, count as i32);
            assert_eq!(c.players[1].battle[0].suspended, already_suspended);
            assert!(crate::state::restriction_active(
                c,
                &reg,
                10,
                Restriction::Unsuspend
            ));
            assert!(crate::state::restriction_active(
                c,
                &reg,
                10,
                Restriction::OnPlayEffects
            ));
            assert_eq!(
                player_view(c, 0, &reg)
                    .expect("board query settles")
                    .field_effects
                    .len(),
                2
            );
        }
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PBT20037A1",
            name: "PartmonA1",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PBT20037A2",
            name: "PartmonA2",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PBT20037B",
            name: "Partmon7B",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PBT20037F",
            name: "Partmon7F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PBT20037BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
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
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &[
                "PBT20037F",
                "PBT20037A1",
                "PBT20037A2",
                "PBT20037B",
                "BT20-037",
            ],
        ));
        g.players[1].battle.push(mk(20, &["PBT20037BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PBT20037A1".to_string())
                    && options.contains(&"PBT20037A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| {
                            card.as_str() == "PBT20037A1" || card.as_str() == "PBT20037A2"
                        })
                        .cloned()
                        .collect();
                    let chosen = options
                        .iter()
                        .position(|card| card == "PBT20037A2")
                        .unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PBT20037A1".to_string(), "PBT20037A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT20037A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT20037A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT20037B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
