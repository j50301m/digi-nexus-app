//! BT15-012 Shoutmon X2（シャウトモンX2） — Digimon / Red,Green / Lv.4 / DP 5000 / play 5 / digivolve Red,Green 3
//!   from Lv.3 / Champion / Data / [Enhancement].
//! Effect: ＜Material Save 2＞
//!         [Start of Your Turn] By deleting this Digimon, gain 1 memory.
//!         [On Play] Suspend 1 of your opponent's Digimon. If DigiXrosing with 2 cards, that Digimon
//!           can't unsuspend during your opponent's next unsuspend phase.
//!         ＜Rule＞ Name: Also treated as [Shoutmon]/[Ballistamon].
//! Special Play Condition: DigiXros -1: [Shoutmon] × [Ballistamon].
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the printed Red,Green cost-3 line is a 2-COLOUR requirement = TWO single-colour OR
//!   lines (Red Lv.3 cost 3 / Green Lv.3 cost 3).
//!
//! References: §15-7, §15-7-2.

use crate::cards::prelude::*;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt15_012::DELETE_SELF_GATE;
use crate::decision::prompt::catalog::bt15_012::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt15_012::MAT_SAVE_PROMPT;
use crate::decision::prompt::catalog::bt15_012::SUSPEND_PICK;

fn material_save_2(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 2, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

static START_OF_TURN_DELETE_SELF_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELETE_SELF_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

fn on_play_suspend(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend {
            iid: target.clone(),
        }],
        move |ctx, _| {
            if ctx.event.digixros_material_count() == Some(2) {
                Ok(Outcome::Sequence(vec![Op::SkipNextUnsuspend {
                    iid: target,
                }]))
            } else {
                Ok(Outcome::Nothing)
            }
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-012",
    name: "シャウトモンX2",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ENHANCEMENT],
    also_named: &["シャウトモン", "バリスタモン"],
    properties: &[Property::MaterialSave(2)],
    // DigiXros -1: [Shoutmon] × [Ballistamon] — two name slots, each max 1.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バリスタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] By deleting this Digimon, gain 1 memory.",
                "【自分のターン開始時】このデジモンを消滅させることで、メモリー+1。",
                "【我方回合開始時】消滅此數碼寶貝，記憶體+1。",
                "【我方的回合开始时】可消灭此数码宝贝，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Suspend 1 of your opponent's Digimon. If DigiXrosing with 2 cards, that Digimon can't unsuspend during your opponent's next unsuspend phase.＜Rule＞ Name: Also treated as [Shoutmon]/[Ballistamon].",
                "【登場時】相手のデジモン1体をレストさせる。2枚デジクロスしていたなら、そのデジモンは次の相手のアクティブフェイズではアクティブにならない。",
                "【登場時】使對方1隻數碼寶貝休息。若2張卡片數碼合體，該數碼寶貝在對方下一個活動階段無法為活動狀態。",
                "【登场时】将对方的1只数码宝贝转换为休息状态。若进行了2张卡牌的数码合体，则该数码宝贝在下个对方的激活阶段中无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 2＞",
                "≪マテリアルセーブ2≫",
                "《儲存資料2》",
                "《素材保存2》",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_2(ctx),
            },
        ),
        Effect::staged(
            When::StartOf(Phase::Unsuspend),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_TURN_DELETE_SELF_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUT: CardDef = CardDef {
        number: "T-SH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BALLISTA: CardDef = CardDef {
        number: "T-BA",
        name: "バリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn rule_name_alias_and_digixros_shape() {
        assert!(
            test_name_is(&CARD, "シャウトモン"),
            "(Rule) also [Shoutmon]"
        );
        assert!(
            test_name_is(&CARD, "バリスタモン"),
            "(Rule) also [Ballistamon]"
        );
        assert!(
            test_name_is(&CARD, "シャウトモンX2"),
            "still its own printed name"
        );
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 1);
        assert!(CARD.properties.contains(&Property::MaterialSave(2)));
    }

    // DigiXros with 2 cards → On Play suspends an opponent AND locks its unsuspend.
    #[test]
    fn digixros_two_suspends_and_locks_unsuspend() {
        let reg = Registry::new(vec![&CARD, &SHOUT, &BALLISTA, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT15-012".into()];
        g.players[0].battle = vec![inst(1, &["T-SH"]), inst(2, &["T-BA"])];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(opp.suspended, "opponent suspended");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "DigiXros-with-2 locked the opponent's unsuspend"
        );
    }

    // Hard-played (not DigiXrosed, 0 under-cards) → suspend only, NO unsuspend lock.
    #[test]
    fn hard_play_suspends_without_lock() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT15-012".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "suspended"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "hard-play (0 materials) → no unsuspend lock"
        );
    }

    // [Start of Your Turn]: opt into "delete this Digimon" → gain 1 memory.
    #[test]
    fn start_of_turn_self_delete_gains_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT15-012"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shoutmon X2 deleted itself"
        );
        assert!(crate::memory_from(c, 0) >= 1, "gained 1 memory");
    }

    // §15-7-2: this Digimon can't be deleted by effects ⇒ the "by deleting this Digimon"
    // cost was not executed ⇒ NO memory is gained.
    #[test]
    fn an_undeletable_self_withholds_the_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        let mut me = inst(1, &["BT15-012"]);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(me);
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 15, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the self-delete cost was blocked"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before,
            "§15-7-2: the cost was not executed ⇒ no memory"
        );
    }

    // ＜Material Save 2＞: deleting Shoutmon X2 (over a [Shoutmon] material) with a Tamer in play saves
    // the material under the Tamer; the deletion still happens.
    #[test]
    fn material_save_saves_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SHOUT, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SH", "BT15-012"])); // material [Shoutmon] under it
        g.players[0].battle.push(inst(2, &["T-TM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the self-delete
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // save the [Shoutmon]
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // under the Tamer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shoutmon X2 deleted (non-preventing)"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SH"),
            "[Shoutmon] saved under the Tamer"
        );
    }
    /// Synthetic OnPlay prefix changes actual sources before the real card body runs.
    /// The receipt still comes from an Engine DigiXros/ordinary Play, never a forged Event.
    #[test]
    fn receipt_survives_source_changes_and_lock_only_skips_the_next_phase() {
        static WRAPPED: CardDef = CardDef {
            number: "T-XROS82-X2",
            name: "Receipt wrapper",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            digixros: CARD.digixros,
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let me = ctx.self_iid.clone().unwrap();
                        let ops = if ctx.event.digixros_material_count().is_some() {
                            vec![crate::OpData::TrashDigivolutionAt {
                                iid: me.clone(),
                                stack_indices: vec![0, 1]
                                    .into_iter()
                                    .map(|position| {
                                        crate::SelectedUnderCardData::test_selected(
                                            me.clone(),
                                            position,
                                        )
                                    })
                                    .collect(),
                                count: None,
                            }]
                        } else {
                            vec![
                                crate::OpData::PlaceHandCardUnderAsDigivolution {
                                    host: me.clone(),
                                    hand_index: 1,
                                    bottom: true,
                                },
                                crate::OpData::PlaceHandCardUnderAsDigivolution {
                                    host: me,
                                    hand_index: 0,
                                    bottom: true,
                                },
                            ]
                        };
                        Ok(crate::OutcomeData::then_sequence(ops, |ctx, _| {
                            on_play_suspend(ctx)
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static UNTAPPER: CardDef = CardDef {
            number: "T-XROS82-UP",
            name: "Effect untapper",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Unsuspend {
                                iid: ctx.game.test_reference(10),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for xros in [true, false] {
            let reg = Registry::new(vec![&WRAPPED, &UNTAPPER, &SHOUT, &BALLISTA, &OPP]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.turn_count = 4;
            g.next_iid = 30;
            g.players[0].battle.push(inst(20, &[UNTAPPER.number]));
            g.players[1].battle.push(inst(10, &[OPP.number]));
            g.players[0].hand = vec![
                WRAPPED.number.into(),
                SHOUT.number.into(),
                BALLISTA.number.into(),
            ];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(if xros {
                Action::DigiXros {
                    player: 0,
                    hand_idx: 0,
                    materials: vec![
                        crate::XrosMaterialData::Hand(1),
                        crate::XrosMaterialData::Hand(2),
                    ],
                }
            } else {
                Action::PlayFromHand { player: 0, idx: 0 }
            });
            for _ in 0..12 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected question {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(digivolution_card_count(c, 30), if xros { 0 } else { 2 });
            let target = &c.players[1].battle[0];
            assert!(target.suspended);
            assert_eq!(
                target
                    .buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
                xros
            );
            // An actual unsuspend phase consumes the marker and skips at most this phase.
            let mut phase = c.clone();
            phase.turn = 1;
            phase.turn_count += 1;
            phase.phase = Phase::Unsuspend;
            phase.memory = -5;
            phase.players[1].deck = vec![OPP.number.into(); 2];
            let mut next = Engine::new(phase, &reg);
            assert_eq!(next.act(Action::AdvancePhase), StepResult::Idle);
            assert_eq!(next.committed().players[1].battle[0].suspended, xros);
            assert!(
                !next.committed().players[1].battle[0]
                    .buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
            );
            // This marker never prevents an ordinary effect from unsuspending the target.
            assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
            assert!(!e.committed().players[1].battle[0].suspended);
        }
    }
}
