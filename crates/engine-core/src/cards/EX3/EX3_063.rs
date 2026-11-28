//! EX3-063 Imperialdramon: Dragon Mode（インペリアルドラモン：ドラゴンモード） — Purple/Red Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Ancient Dragon], Virus, rarity SR.
//! Digivolve: Purple/Red Lv.5, cost 4 (§4-24 dual-colour = two single-colour OR lines).
//! Effect: [Special Digivolution Condition] [DNA Digivolve]0 from purple Lv.5 + red Lv.5
//!         [When Digivolving] When DNA digivolving, your opponent chooses 1 of their Digimon. Delete
//!         all of their other Digimon. Then, ＜Blitz＞.
//!         [When Attacking][Once Per Turn] This Digimon gets +2000 DP for the turn. Then, this Digimon
//!         may digivolve into [Imperialdramon: Fighter Mode] in your hand for the digivolution cost.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::ex3_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_063::DV_TARGET;
use crate::decision::prompt::catalog::ex3_063::OPP_KEEP;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Event::Digivolved { dna, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opp = 1 - ctx.controller;
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    let mut ops: Vec<Op> = Vec::new();
    if dna && !opp_digimon.is_empty() {
        let chosen = ctx
            .pick_from_iids_for_prompt(opp, opp_digimon.clone(), 1, 1, &OPP_KEEP)?
            .into_iter()
            .next();
        let mut batch_targets = Vec::new();
        for iid in opp_digimon {
            if Some(iid.clone()) == chosen {
                continue;
            }
            batch_targets.push(iid);
        }
        ops.extend(
            Simultaneous::Delete {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        return blitz(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| blitz(ctx, me)))
}

fn blitz(ctx: &Ctx, me: Iid) -> RunResult {
    Ok(if ctx.game.turn() == ctx.controller {
        Outcome::Sequence(vec![Op::Blitz { attacker: me }])
    } else {
        Outcome::Nothing
    })
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: me.clone(),
            delta: 2000,
            duration: Duration::ThisTurn,
        }],
        move |ctx, _| digivolve_fighter_mode(ctx, me),
    ))
}

fn digivolve_fighter_mode(ctx: &Ctx, me: Iid) -> RunResult {
    let p = ctx.controller;
    // "Then, this Digimon may digivolve into [Imperialdramon: Fighter Mode] in your hand for the
    // digivolution cost." Hand cards named exactly [Imperialdramon: Fighter Mode] whose printed line
    // accepts self.
    let hand_cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex3_063::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_1.matches(&d),
    );
    if !hand_cands.is_empty() {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        if let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &DV_TARGET)?.first()
            && let Some(&hand_index) = hand_cands.get(pos)
        {
            return Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: me,
                hand_index,
                payment: Payment::FULL,
                requirements: crate::effect_evolution::catalog::ex3_063::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]));
        }
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "EX3-063",
    name: "インペリアルドラモン：ドラゴンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(5),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(5),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::ANCIENT_DRAGON],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] When DNA digivolving, your opponent chooses 1 of their Digimon. Delete all of their other Digimon. Then, ＜Blitz＞.",
                "【進化時】ジョグレス進化していたとき、相手は相手のデジモン1体を選び、選んだデジモン以外の相手のデジモン全てを消滅させる。その後、《進撃》。",
                "【進化時】合體進化時，對方選擇1隻對方的數碼寶貝，除了選擇的數碼寶貝以外，消滅對方全數數碼寶貝。之後，《進擊》。",
                "【进化时】当进行了合步进化时，对方选择其1只数码宝贝，消灭对方所有除被选中的数码宝贝以外的数码宝贝。此后，《进击》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] This Digimon gets +2000 DP for the turn. Then, this Digimon may digivolve into [Imperialdramon: Fighter Mode] in your hand for the digivolution cost.",
                "【アタック時】［ターンに1回］このターンの間、このデジモンをDP+2000。その後、このデジモンを手札の「インペリアルドラモン：ファイターモード」1枚に進化コストを支払って進化できる。",
                "【攻擊時】［每回合1次］此回合內，此數碼寶貝的DP值+2000。之後，此數碼寶貝可以耗費進化消耗值進化成手牌中1張「帝皇龍甲獸：戰鬥型態」。",
                "【攻击时】[每回合1次]本回合中，此数码宝贝的DP+2000。此后，可以支付进化费用将此数码宝贝进化成手牌中的1张“帝皇龙甲兽：战士形态”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A hand [Imperialdramon: Fighter Mode] with a "name contains [Dragon Mode]" line (cost 2).
    static FIGHTER_MODE: CardDef = CardDef {
        number: "T-IFFM",
        name: "インペリアルドラモン：ファイターモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            cost: 2,
            name: Some("ドラゴンモード"),
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Positive memory: DNA deletes all but the opponent choice and offers no Blitz attack.
    #[test]
    fn dna_digivolving_keeps_one_and_positive_memory_does_not_blitz() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &RED5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-P5"])); // purple Lv.5 source
        g.players[0].battle.push(inst(2, &["T-R5"])); // red Lv.5 source
        g.players[0].hand = vec!["EX3-063".into()];
        g.players[0].deck = vec!["T-P5".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // opponent keeps this
        g.players[1].battle.push(inst(11, &["T-OPP"])); // deleted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // opponent keeps iid 10
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the kept opponent Digimon survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the other opponent Digimon deleted"
        );
        let dragon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|card| card == CARD.number))
            .expect("the DNA result remains in battle");
        assert!(crate::has_keyword(c, &reg, dragon.iid, Property::Blitz));
        assert!(!dragon.suspended);
    }

    // [When Attacking][OPT]: +2000 DP, then digivolve into [Imperialdramon: Fighter Mode] in hand for
    // the digivolution cost (2, via the [Dragon Mode] special line).
    #[test]
    fn when_attacking_buffs_then_digivolves_into_fighter_mode() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &FIGHTER_MODE, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        // IDM:DM over a Lv.5 under-card (so it's a real stack, not summoning-sick).
        g.players[0].battle.push(inst(1, &["T-P5", "EX3-063"]));
        g.players[0].hand = vec!["T-IFFM".into()];
        g.players[0].deck = vec!["T-P5".into(); 2]; // §8-1-3 draw for the digivolve
        g.players[1].security = vec!["T-LOW".into()]; // weak security ⇒ the attacker survives
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 1),
                        14000,
                        "DP applied before the digivolution gate"
                    );
                    assert_eq!(e.game().memory, mem_before);
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stack_top().map(String::as_str) == Some("T-IFFM")),
            "IDM:DM digivolved into Imperialdramon: Fighter Mode"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 2,
            "paid the [Dragon Mode] line cost 2"
        );
    }
    #[test]
    fn normal_and_dna_blitz_cross_zero_accept_or_decline() {
        static DNA_STARTER: CardDef = CardDef {
            number: "T-DNA-STARTER",
            name: "DNA starter",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::DnaDigivolve {
                                hand_idx: 0,
                                sources: [ctx.game.test_reference(1), ctx.game.test_reference(2)],
                                then: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static PENDING_OPP: CardDef = CardDef {
            number: "T-PENDING-OPP",
            name: "Deletion observer",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            effects: &[Effect::new(
                When::OnDeletion,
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
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PURPLE5,
            &RED5,
            &PENDING_OPP,
            &LOW,
            &DNA_STARTER,
        ]);
        for dna in [false, true] {
            for enemies in [false, true] {
                for attack in [false, true] {
                    let mut g = Game::new();
                    g.phase = Phase::Main;
                    g.turn_count = 8;
                    g.memory = 1;
                    g.next_iid = 40;
                    g.players[0].battle.push(inst(1, &[PURPLE5.number]));
                    g.players[0].hand = vec![CARD.number.into()];
                    let action = if dna {
                        g.players[0].battle.push(inst(2, &[RED5.number]));
                        g.players[0].hand.insert(0, DNA_STARTER.number.into());
                        Action::PlayFromHand { player: 0, idx: 0 }
                    } else {
                        Action::Digivolve {
                            player: 0,
                            hand_idx: 0,
                            target: 1,
                        }
                    };
                    g.players[0].deck = vec![LOW.number.into(); 3];
                    g.players[1].deck = vec![LOW.number.into(); 3];
                    g.players[1].security = vec![LOW.number.into(); 3];
                    if enemies {
                        g.players[1].battle.push(inst(10, &[PENDING_OPP.number]));
                        g.players[1].battle.push(inst(11, &[PENDING_OPP.number]));
                    }
                    assert!(
                        crate::legal_actions(&g, &reg)
                            .expect("board query settles")
                            .contains(&action)
                    );
                    let mut e = Engine::new(g, &reg);
                    let mut r = e.act(action);
                    let mut saw_keep = false;
                    let mut saw_blitz = false;
                    for _ in 0..25 {
                        if r != StepResult::AwaitDecision {
                            break;
                        }
                        let d = e.decision().unwrap().clone();
                        r = match d.kind.selection_kind().clone() {
                            DecisionKind::ChooseDigimon { options, .. } => {
                                assert!(dna && enemies);
                                assert_eq!(d.chooser, 1);
                                assert_eq!(options, [10, 11]);
                                saw_keep = true;
                                e.answer_choice(Answer::Iids(vec![10]))
                            }
                            DecisionKind::ChooseMode { labels, .. } => {
                                assert_eq!(
                                    labels
                                        .iter()
                                        .map(|label| label.en.as_ref())
                                        .collect::<Vec<_>>(),
                                    ["decline", "player"]
                                );
                                assert_eq!(d.chooser, 0);
                                assert_eq!(e.game().memory, if dna { -2 } else { -3 });
                                assert_eq!(
                                    e.game().players[1].battle.len(),
                                    if enemies { if dna { 1 } else { 2 } } else { 0 }
                                );
                                if dna && enemies {
                                    assert_eq!(e.game().players[1].trash, [PENDING_OPP.number]);
                                }
                                assert!(
                                    !e.events().iter().any(|event| matches!(
                                        event,
                                        ClientEvent::EffectActivated {
                                            timing: Some(EffectTiming::OnDeletion),
                                            ..
                                        }
                                    )),
                                    "ordinary OnDeletion stays pending until the complete effect finishes"
                                );
                                saw_blitz = true;
                                e = Engine::restore(e.snapshot(), &reg);
                                e.answer_choice(Answer::Number(i32::from(attack)))
                            }
                            DecisionKind::ChoosePendingEffect { options } => {
                                e.answer_choice(Answer::Number(options.len() as i32))
                            }
                            _ => panic!("unexpected decision: {d:?}"),
                        };
                    }
                    assert_eq!(r, StepResult::Idle);
                    assert_eq!(saw_keep, dna && enemies);
                    assert!(saw_blitz);
                    assert_eq!(
                        e.committed().players[1].security.len(),
                        3 - usize::from(attack)
                    );
                    let host = e.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                        .unwrap();
                    assert!(crate::has_keyword(
                        e.committed(),
                        &reg,
                        host.iid,
                        Property::Blitz
                    ));
                }
            }
        }
    }

    #[test]
    fn attack_decline_keeps_dp_and_normal_cost_keeps_requirement_choice() {
        static TWO_LINES: CardDef = CardDef {
            number: "T-TWO-LINES",
            name: "インペリアルドラモン：ファイターモード",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            digivolve: &[
                DigivolveReq {
                    name: Some("ドラゴンモード"),
                    cost: 2,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Purple],
                    level: Some(6),
                    cost: 3,
                    ..DigivolveReq::EMPTY
                },
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE5, &TWO_LINES, &LOW]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 5;
            g.next_iid = 40;
            g.players[0]
                .battle
                .push(inst(1, &[PURPLE5.number, CARD.number]));
            g.players[0].hand = vec![TWO_LINES.number.into()];
            g.players[0].deck = vec![LOW.number.into(); 2];
            g.players[1].security = vec![LOW.number.into(); 2];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseCards { min: 0, .. }
            ));
            assert_eq!(crate::effective_dp(e.game(), &reg, 1), 14000);
            let mut r = e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }));
            let mut saw_line = false;
            for _ in 0..15 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { options, .. } => {
                        assert_eq!(options, [TWO_LINES.number]);
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChooseMode { labels, .. } => {
                        assert_eq!(labels.len(), 2);
                        assert_eq!(crate::effective_dp(e.game(), &reg, 1), 14000);
                        saw_line = true;
                        e.answer_choice(Answer::Number(1))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(saw_line, accept);
            assert_eq!(e.committed().memory, if accept { 2 } else { 5 });
            assert_eq!(
                crate::effective_dp(e.committed(), &reg, 1),
                if accept { 15000 } else { 14000 }
            );
            assert_eq!(
                e.committed().players[0].hand.len(),
                1,
                "one bonus draw on success, original hand on decline"
            );
        }
    }
}
