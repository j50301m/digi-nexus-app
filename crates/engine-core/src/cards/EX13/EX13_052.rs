//! EX13-052 Gladimon / グラディモン — digimon; black; Lv.4; DP 4000; play cost 4.
//! Form: Champion; Attribute: Vaccine; Traits: 戦士型.
//! Digivolve: [{"colors": ["black"], "cost": 2, "level": 3}].
//! effect (en): ＜Guard＞ (When any of your other Digimon would leave the battle area by your opponent's effects, by deleting this Digimon, they don't leave.)[On Play] [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 of your other Digimon with [Knightmon] in its text, it doesn't leave.
//! security_effect (en): none
//! effect (ja): ≪守護≫（他の自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンを消滅させることで、離れない）【登場時】【消滅時】相手のデジモン1体を≪退化1≫。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、「ナイトモン」の記述がある他の自分のデジモン1体を消滅させることで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 《守護》（我方其他數碼寶貝因對方的效果即將離開戰鬥區時，消滅此數碼寶貝，即不會離開）【登場時】【消滅時】將對方1隻數碼寶貝《退化1》。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因即將離開戰鬥區時，消滅我方1隻其他有記載「騎士獸」的數碼寶貝，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《守护》（当我方其它数码宝贝因对方的效果将要离开战斗区时，可消灭此数码宝贝，并使其不会离开）
//! 【登场时】【消灭时】将对方的1只数码宝贝《退化1》。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方另1只记述有“骑士兽”的数码宝贝，并使此数码宝贝不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7373, Q7374.
use crate::card_query::catalog::ex13_052 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_052::*;
static PREVENT: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::WouldLeaveBoard{members}if members.iter().any(|m|&m.iid==me&&m.by_player!=Some(ctx.controller))))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().exclude(ctx.self_iid.clone()))
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid)
                            .is_some_and(|d| query::KNIGHT_TEXT.matches(&d))
                    })
                    .collect()
            },
            read: None,
            prompt: &FEE,
        }),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PreventLeaves {
            targets: ctx.self_iid.clone().into_iter().collect(),
        }),
    }),
};

fn dedigivolve(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEGI)?
            .into_iter()
            .map(|iid| Op::DeDigivolve { iid, max: 1 })
            .collect(),
    ))
}
static DEGI_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| dedigivolve(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-052",
    name: "グラディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::WARRIOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Guard＞ (When any of your other Digimon would leave the battle area by your opponent's effects, by deleting this Digimon, they don't leave.)",
                "≪守護≫（他の自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンを消滅させることで、離れない）",
                "《守護》（我方其他數碼寶貝因對方的效果即將離開戰鬥區時，消滅此數碼寶貝，即不會離開）",
                "《守护》（当我方其它数码宝贝因对方的效果将要离开战斗区时，可消灭此数码宝贝，并使其不会离开）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】【消滅時】相手のデジモン1体を≪退化1≫。",
                "【登場時】【消滅時】將對方1隻數碼寶貝《退化1》。",
                "【登场时】【消灭时】将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 of your other Digimon with [Knightmon] in its text, it doesn't leave.",
                "【お互いのターン】[ターン1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、「ナイトモン」の記述がある他の自分のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因即將離開戰鬥區時，消滅我方1隻其他有記載「騎士獸」的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方另1只记述有“骑士兽”的数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        DEGI_BOX.at(When::OnPlay),
        DEGI_BOX.at(When::OnDeletion),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT,
            },
        ),
    ],
    properties: &[Property::Guard],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if let DecisionKind::ChooseReaction { options } = decision.kind.selection_kind()
            {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static HOST: CardDef = body("T541-SUKA-HOST", "Host", 6);
    static VICTIM: CardDef = body("T541-SUKA-VICTIM", "ダークナイトモン", 4);
    static WRONG: CardDef = body("T541-SUKA-WRONG", "Other", 4);
    static IMMUNE: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::DeletionByEffects)],
            },
        }],
        ..body("T541-SUKA-IMMUNE", "ダークナイトモン", 4)
    };
    static DRIVER: CardDef = CardDef {
        number: "T541-SUKA-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .all_digimons(Filter::any_digimon().min_level(6))
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::ReturnToHand { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_non_own_leave_can_pay_only_another_own_knight_text_digimon() {
        let registry = Registry::new(vec![
            &CARD, &HOST, &VICTIM, &WRONG, &IMMUNE, &DRIVER, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for other_side in [false, true] {
                    for target in [&VICTIM, &WRONG, &IMMUNE] {
                        for accept in [false, true] {
                            let actor = if opponent { 1 - seat } else { seat };
                            let mut game = setup(actor);
                            game.players[seat].battle = vec![Instance::new(
                                1,
                                vec![CARD.number.into(), HOST.number.into()],
                            )];
                            let owner = if other_side { 1 - seat } else { seat };
                            game.players[owner]
                                .battle
                                .push(Instance::new(2, vec![target.number.into()]));
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![DRIVER.number.into()]));
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            let kept =
                                opponent && !other_side && target.number == VICTIM.number && accept;
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 1),
                                kept,
                                "seat={seat} opponent={opponent} other_side={other_side} target={} accept={accept}; events={:?}",
                                target.number,
                                engine.completed_steps()
                            );
                            assert_eq!(
                                engine.committed().players[owner]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 2),
                                !kept
                            );
                        }
                    }
                }
            }
        }
    }

    static UNDER: CardDef = CardDef {
        ..body("T541-052-UNDER", "Under", 3)
    };
    static MID: CardDef = CardDef {
        ..body("T541-052-MID", "Mid", 4)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(10000),
        ..body("T541-052-ENEMY", "Enemy", 5)
    };
    static DELETE_OWN: CardDef = CardDef {
        number: "T541-052-DELETE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::your_digimon().max_level(4))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_play_and_top_deletion_each_dedigivolve_once() {
        let registry = Registry::new(vec![&CARD, &UNDER, &MID, &ENEMY, &DELETE_OWN, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[seat].battle = vec![Instance::new(9, vec![DELETE_OWN.number.into()])];
            game.players[1 - seat].battle = vec![Instance::new(
                20,
                vec![UNDER.number.into(), MID.number.into(), ENEMY.number.into()],
            )];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert_eq!(
                engine.committed().players[1 - seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(MID.number)
            );
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            assert_eq!(
                engine.committed().players[1 - seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(UNDER.number)
            );
            assert!(
                engine.committed().players[seat]
                    .battle
                    .iter()
                    .all(|i| i.iid == 9)
            );
        }
    }
    static RETURN_HOST: CardDef = CardDef {
        number: "T541-052-RETURN",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::opponent_digimon().min_level(6))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::ReturnToHand { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        ..body("T541-052-HIGH", "High", 6)
    };
    #[test]
    fn q7374_two_real_guard_costs_still_delete_both_sources_after_the_first_prevention() {
        let registry = Registry::new(vec![
            &CARD,
            &HOST,
            &HIGH,
            &ENEMY,
            &MID,
            &UNDER,
            &RETURN_HOST,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut game = setup(1 - seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![HOST.number.into()]),
                Instance::new(2, vec![CARD.number.into()]),
                Instance::new(3, vec![CARD.number.into()]),
            ];
            game.players[1 - seat].battle = vec![
                Instance::new(9, vec![RETURN_HOST.number.into()]),
                Instance::new(
                    20,
                    vec![
                        UNDER.number.into(),
                        MID.number.into(),
                        ENEMY.number.into(),
                        HIGH.number.into(),
                    ],
                ),
            ];
            let mut engine = Engine::new(game, &registry);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            finish(&mut engine, &registry, step, true);
            assert_eq!(engine.committed().players[seat].battle.len(), 1);
            assert_eq!(engine.committed().players[seat].battle[0].iid, 1);
            assert_eq!(
                engine.committed().players[seat]
                    .trash
                    .iter()
                    .filter(|id| id.as_str() == CARD.number)
                    .count(),
                2
            );
            assert_eq!(
                engine.committed().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(MID.number)
            );
        }
    }
}
