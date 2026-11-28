//! BT26-017 Zanbamon.
//! digimon; red, purple; play cost 12; level 6; DP 12000.
//! Traits: Wizard, Shambala, TB, TS.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! red/purple Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Shambala]/[TS] trait: Cost 3
//! ＜Blocker＞ ＜Retaliation＞[On Play] [When Digivolving] 1 of your Digimon with the [Shambala] trait gains ＜Security A. +1＞ and ＜Progress＞ for the turn.[On Deletion] You may play 1 [Shambala] or [TS] trait card with a play cost of 5 or less from your trash without paying the cost.
//! [Special Play Condition] Assembly -4: 2 Lv.5 or lower [Shambala] trait cards w/different levels
//! Inherited:
//! ー
//! Security:
//! None.

use crate::card_query::catalog::bt26_017::{
    ASSEMBLY_SHAMBALA, GRANT_SHAMBALA, PLAY_SHAMBALA, PLAY_TS,
};
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_017::{GRANT, PLAY};

fn grant(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::your_digimon().with_trait(&GRANT_SHAMBALA),
        false,
        &GRANT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::Progress,
            duration: Duration::ThisTurn,
        },
    ]))
}
const GRANT_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| grant(ctx),
};
pub static CARD: CardDef = CardDef {
    number: "BT26-017",
    name: "ザンバモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        TypeTrait::WIZARD,
        TypeTrait::SHAMBALA,
        TypeTrait::TB,
        TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["シャンバラ"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["TS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Blocker, Property::Retaliation],
    assembly: Some(AssemblyReq {
        discount: 4,
        distinct_names: false,
        materials: AssemblyMaterials::DifferentLevels {
            count: 2,
            is: |card| ASSEMBLY_SHAMBALA.matches(&card),
            max_level: Some(5),
        },
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your Digimon with the [Shambala] trait gains ＜Security A. +1＞ and ＜Progress＞ for the turn.",
                "【登場時】【進化時】ターン終了まで、特徴「シャンバラ」を持つ自分のデジモン1体は≪Sアタック+1≫と≪プログレス≫を得る。",
                "【登場時】【進化時】在回合結束前，我方1隻擁有「香巴拉」特徵的數碼寶貝獲得《S攻擊+1》和《提升》。",
                "【登场时】【进化时】直到回合结束为止，我方1只拥有“香巴拉”特征的数码宝贝获得《安防攻击+1》和《进程》效果。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Shambala] or [TS] trait card with a play cost of 5 or less from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴「シャンバラ」/「TS」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「香巴拉」/「TS」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“香巴拉”/“TS”特征且登场费用不高于5的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(When::OnPlay, GRANT_BOX),
        Effect::new(When::WhenDigivolving, GRANT_BOX),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(
                        ctx,
                        &[Zone::Trash],
                        |card| {
                            card.printed_play_cost().matches(|cost| cost <= 5)
                                && (PLAY_SHAMBALA.matches(&card) || PLAY_TS.matches(&card))
                        },
                        &PLAY,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card_test_choices::has_offered_selection;
    // Synthetic event sources exercise the printed card through the native engine.
    static TS_TAMER: CardDef = CardDef {
        number: "T548-TS-TAMER",
        name: "Synthetic TS Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T548-DELETE",
        name: "Synthetic deletion source",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PROGRESS_OPP: CardDef = CardDef {
        number: "T548-PROGRESS-OPP",
        name: "Synthetic opponent effects",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        },
                        crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(1),
                            delta: -13000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut definitions = crate::cards::all_cards();
        definitions.extend([&TS_TAMER, &DELETER, &PROGRESS_OPP]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec!["BT1-010".into(); 8];
            p.security = vec![SecCard::down("BT1-010".into()); 3];
        }
        g.players[0].hand = vec![CARD.number.into()];
        (g, Registry::new(definitions))
    }
    fn saved<'r>(e: &Engine<'r>, r: &'r Registry) -> Engine<'r> {
        let restored = Engine::restore(
            serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap(),
            r,
        );
        assert_eq!(restored.decision(), e.decision());
        restored
    }
    #[test]
    fn assembly_any_two_shambala_levels_and_both_orders_grant_the_chosen_digimon() {
        for order in [vec![0, 1], vec![1, 0]] {
            let (mut g, r) = setup();
            g.players[0].trash = vec!["EX12-006".into(), "EX12-063".into()];
            g.players[0]
                .battle
                .push(Instance::new(10, vec!["EX12-006".into()]));
            let original = g.clone();
            let mut e = Engine::new(g, &r);
            assert_eq!(
                e.act(Action::Assembly {
                    player: 0,
                    hand_idx: 0,
                    trash_indices: vec![]
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1]);
            e = saved(&e, &r);
            assert_eq!(
                e.answer_choice(Answer::Indices(order.clone())),
                StepResult::AwaitDecision
            );
            e = saved(&e, &r);
            assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
            assert_eq!(e.game().memory, 2);
            let stack = e.game().players[0].battle[1].stack();
            assert_eq!(
                stack,
                order
                    .iter()
                    .rev()
                    .map(|&i| original.players[0].trash[i].number().clone())
                    .chain(std::iter::once(CARD.number.to_owned()))
                    .collect::<Vec<_>>()
            );
            assert!(crate::has_keyword(e.game(), &r, 10, Property::Progress));
            assert!(crate::has_keyword(
                e.game(),
                &r,
                10,
                Property::SecurityAttack(1)
            ));
            assert!(!crate::has_keyword(e.game(), &r, 100, Property::Progress));
            let mut replay = Engine::new(original, &r);
            replay.act(Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![],
            });
            replay.answer_choice(Answer::Indices(order));
            replay.answer_choice(Answer::Iids(vec![10]));
            assert_eq!(
                serde_json::to_value(e.game()).unwrap(),
                serde_json::to_value(replay.game()).unwrap()
            );
            assert_eq!(e.events(), replay.events());
            e.act(Action::Pass);
            assert!(!crate::has_keyword(e.game(), &r, 10, Property::Progress));
            assert!(!crate::has_keyword(
                e.game(),
                &r,
                10,
                Property::SecurityAttack(1)
            ));
        }
    }
    #[test]
    fn assembly_refuses_same_levels_or_non_shambala_and_can_decline() {
        for trash in [vec!["EX12-006", "EX12-009"], vec!["EX12-006", "BT1-010"]] {
            let (mut g, r) = setup();
            g.players[0].trash = trash.into_iter().map(Into::into).collect();
            let mut e = Engine::new(g, &r);
            assert_eq!(
                e.act(Action::Assembly {
                    player: 0,
                    hand_idx: 0,
                    trash_indices: vec![0, 1]
                }),
                StepResult::Idle
            );
            assert!(e.game().players[0].battle.is_empty());
            assert_eq!(e.game().memory, 10);
        }
        let (mut g, r) = setup();
        g.players[0].trash = vec!["EX12-006".into(), "EX12-063".into()];
        let mut e = Engine::new(g, &r);
        e.act(Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: vec![],
        });
        e = saved(&e, &r);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        e.answer_choice(Answer::Iids(vec![100]));
        assert_eq!(e.game().players[0].battle[0].stack(), [CARD.number]);
        assert_eq!(e.game().players[0].trash.len(), 2);
        assert_eq!(e.game().memory, -2);
    }
    #[test]
    fn normal_play_can_grant_itself_and_printed_keywords_are_active() {
        let (mut g, r) = setup();
        g.memory = 12;
        let mut e = Engine::new(g, &r);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![100])), StepResult::Idle);
        for property in [
            Property::Blocker,
            Property::Retaliation,
            Property::Progress,
            Property::SecurityAttack(1),
        ] {
            assert!(crate::has_keyword(e.game(), &r, 100, property));
        }
        assert_eq!(e.game().memory, 0);
    }
    #[test]
    fn ordinary_and_special_evolution_lines_fire_the_shared_grant_box() {
        for (base, cost) in [("BT1-021", 4), ("EX12-063", 3), ("BT24-028", 3)] {
            let (mut g, r) = setup();
            g.players[0]
                .battle
                .push(Instance::new(1, vec![base.into()]));
            let mut e = Engine::new(g, &r);
            let mut step = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            if matches!(
                e.decision().map(|d| d.kind.selection_kind()),
                Some(DecisionKind::ChooseMode { .. })
            ) {
                step = e.answer_choice(Answer::Number(0));
            }
            assert_eq!(step, StepResult::AwaitDecision);
            e = saved(&e, &r);
            assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
            assert_eq!(e.game().memory, 10 - cost);
            assert_eq!(e.game().players[0].battle[0].stack(), [base, CARD.number]);
            assert!(crate::has_keyword(e.game(), &r, 1, Property::Progress));
        }
    }
    #[test]
    fn deletion_offers_one_optional_card_selection_including_tamers_and_can_skip() {
        for selection in [Some(0), Some(1), None] {
            let (mut g, r) = setup();
            g.players[0].hand.clear();
            g.turn = 1;
            g.memory = 6;
            g.players[0]
                .battle
                .push(Instance::new(1, vec![CARD.number.into()]));
            g.players[1]
                .battle
                .push(Instance::new(2, vec![DELETER.number.into()]));
            g.players[0].trash = vec![
                "EX12-006".into(),
                TS_TAMER.number.into(),
                "EX12-063".into(),
                "BT1-010".into(),
            ];
            let original = g.clone();
            let mut e = Engine::new(g, &r);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 2 }),
                StepResult::AwaitDecision
            );
            assert!(has_offered_selection(&e));
            let DecisionKind::ChooseCards { options, .. } =
                e.decision().unwrap().kind.selection_kind()
            else {
                panic!("one concrete optional pick")
            };
            assert_eq!(options, &["EX12-006", TS_TAMER.number]);
            e = saved(&e, &r);
            let answer = selection.map_or(Answer::Bool(false), |i| Answer::Indices(vec![i]));
            assert_eq!(e.answer_choice(answer.clone()), StepResult::Idle);
            assert_eq!(e.game().memory, 6);
            if let Some(i) = selection {
                assert_eq!(
                    e.game().players[0].battle[0].stack(),
                    [if i == 0 { "EX12-006" } else { TS_TAMER.number }]
                );
                assert!(e.game().players[0].battle[0].entered_by_effect);
            } else {
                assert!(e.game().players[0].battle.is_empty());
            }
            let mut replay = Engine::new(original, &r);
            replay.act(Action::ActivateMain { iid: 2 });
            replay.answer_choice(answer);
            assert_eq!(
                serde_json::to_value(e.game()).unwrap(),
                serde_json::to_value(replay.game()).unwrap()
            );
            assert_eq!(e.events(), replay.events());
        }
    }
    #[test]
    fn granted_progress_protects_checks_then_deferred_dp_applies_after_attack() {
        let (mut g, r) = setup();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["EX12-063".into()]));
        g.players[1]
            .battle
            .push(Instance::new(10, vec![PROGRESS_OPP.number.into()]));
        let mut e = Engine::new(g, &r);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        e.answer_choice(Answer::Number(0));
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let mut step = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        if step == StepResult::AwaitDecision {
            let decision = e.decision().unwrap();
            assert!(
                matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChoosePendingEffect { .. } | DecisionKind::ChooseReaction { .. }
                ),
                "unexpected attack question: {decision:?}"
            );
            e = saved(&e, &r);
            step = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
        assert!(e.game().players[0].battle.is_empty());
        assert_eq!(e.game().players[1].security.len(), 1);
    }
    static RETALIATION_ATTACKER: CardDef = CardDef {
        number: "T538-017-RETALIATION-ATTACKER",
        name: "Larger attacker",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(20000),
        ..CardDef::EMPTY
    };
    #[test]
    fn printed_blocker_pays_blocking_then_retaliation_deletes_the_actual_winner() {
        use crate::state_selection_test_support::{answer, input};
        let r = Registry::new(vec![
            &CARD,
            &RETALIATION_ATTACKER,
            &crate::cards::card_st1_03::CARD,
        ]);
        for seat in 0..2 {
            let mut g = Game::new();
            g.turn = 1 - seat;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = if seat == 0 { -10 } else { 10 };
            g.next_iid = 100;
            for p in &mut g.players {
                p.deck = vec!["ST1-03".into(); 12];
                p.security = vec![SecCard::down("ST1-03".into()); 5];
            }
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![RETALIATION_ATTACKER.number.into()])];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(
                e.decision().expect("actual block").prompt.intent,
                PickIntent::Block
            );
            step = answer(&mut e, &r, Answer::Iids(vec![1]));
            for _ in 0..16 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("battle aftermath");
                let requested = match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    _ => {
                        if matches!(d.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(None)
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        }
                    }
                };
                step = answer(&mut e, &r, requested);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(e.committed().players[seat].battle.is_empty());
            assert!(
                e.committed().players[1 - seat].battle.is_empty(),
                "the 20000-DP battle winner was actually deleted by Retaliation"
            );
            assert_eq!(e.committed().players[seat].security.len(), 5);
        }
    }
}
