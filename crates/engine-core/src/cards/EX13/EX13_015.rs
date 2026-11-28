//! EX13-015 Gallantmon / デュークモン — digimon; red; Lv.6; DP 12000; play cost 12.
//! Form: Mega; Attribute: Virus; Traits: 聖騎士型 / ロイヤルナイツ.
//! Digivolve: [{"colors": ["red"], "cost": 3, "level": 5}].
//! effect (en): ＜Raid＞ ＜Progress＞ ＜Blocker＞[On Play] [When Digivolving] [When Attacking] [Counter] [Once Per Turn] Delete 1 of your opponent's 12000 DP or higher Digimon. If this effect didn't delete, trash their top security card.[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 of your opponent's 9000 DP or lower Digimon, it doesn't leave.
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all w/[Guilmon]/[Growlmon] in name
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): ≪突進≫≪プログレス≫≪ブロッカー≫【登場時】【進化時】【アタック時】【カウンター】[ターン1回]DP12000以上の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のセキュリティを上から1枚破棄する。【お互いのターン】[ターン1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、DP9000以下の相手のデジモン1体を消滅させることで、離れない。
//! [特殊登場] アセンブリ-5:名称に「ギルモン」/「グラウモン」を含む、Lv.5×Lv.4×Lv.3
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 《突進》《提升》《格擋》【登場時】【進化時】【攻擊時】【反擊】［每回合1次］消滅對方1隻DP值12000以上的數碼寶貝。若以此效果沒有消滅，從對方安全區最上面廢除1張卡片。【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅對方1隻DP值9000以下的數碼寶貝，即不會離開。集結-5:名稱包含「基爾獸」/「古拉獸」Lv.5×Lv.4×Lv.3
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《突进》《进程》《阻挡者》
//! 【登场时】【进化时】【攻击时】【反击】[每回合1次]消灭对方1只DP为12000或更高的数码宝贝。若通过此效果没有消灭，则丢弃对方安防区最上方的1张卡牌。
//! 【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭对方1只DP不高于9000的数码宝贝，并使此数码宝贝不会离开。
//!
//! 【组装-5：名称中包含“基尔兽”/“古拉兽”，且Lv.5×Lv.4×Lv.3】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7247, Q7248, Q7249, Q7250, Q7251, Q7252.
use crate::card_query::catalog::ex13_015 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_015::*;
fn delete_or_security(ctx: &Ctx) -> RunResult {
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().min_dp(12000), false, &DELETE)?;
    delete_or_else(ctx, target, |ctx| {
        Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: 1,
        }]))
    })
}
static DELETE_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| delete_or_security(ctx),
};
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
                ctx.all_digimons(
                    Filter::opponent_digimon()
                        .max_dp(CardNumber::new(9000_i32).plus(ctx.dp_deletion_cap_bonus())),
                )
            },
            read: None,
            prompt: &FEE,
        }),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PreventLeaves {
            targets: ctx.self_iid.clone().into_iter().collect(),
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-015",
    name: "デュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ROYAL_KNIGHT],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Raid＞ ＜Progress＞ ＜Blocker＞",
                "≪突進≫≪プログレス≫≪ブロッカー≫",
                "《突進》《提升》《格擋》",
                "《突进》《进程》《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Counter] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】【カウンター】[ターン1回]",
                "【登場時】【進化時】【攻擊時】【反擊】［每回合1次］",
                "【登场时】【进化时】【攻击时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Counter] [Once Per Turn] Delete 1 of your opponent's 12000 DP or higher Digimon. If this effect didn't delete, trash their top security card.",
                "【登場時】【進化時】【アタック時】【カウンター】[ターン1回]DP12000以上の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のセキュリティを上から1枚破棄する。",
                "【登場時】【進化時】【攻擊時】【反擊】［每回合1次］消滅對方1隻DP值12000以上的數碼寶貝。若以此效果沒有消滅，從對方安全區最上面廢除1張卡片。",
                "【登场时】【进化时】【攻击时】【反击】[每回合1次]消灭对方1只DP为12000或更高的数码宝贝。若通过此效果没有消灭，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by deleting 1 of your opponent's 9000 DP or lower Digimon, it doesn't leave.",
                "【お互いのターン】[ターン1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、DP9000以下の相手のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅對方1隻DP值9000以下的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭对方1只DP不高于9000的数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        DELETE_BOX.at(When::OnPlay),
        DELETE_BOX.at(When::WhenDigivolving),
        DELETE_BOX.at(When::WhenAttacking),
        DELETE_BOX.at(When::Counter),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT,
            },
        ),
    ],
    properties: &[Property::Raid, Property::Progress, Property::Blocker],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: Some(5),
                count: 1,
                is: |c| query::GUILMON.matches(&c) || query::GROWLMON.matches(&c),
            },
            AssemblySlot {
                level: Some(4),
                count: 1,
                is: |c| query::GUILMON.matches(&c) || query::GROWLMON.matches(&c),
            },
            AssemblySlot {
                level: Some(3),
                count: 1,
                is: |c| query::GUILMON.matches(&c) || query::GROWLMON.matches(&c),
            },
        ]),
    }),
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
        ..body("T540-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T540-EGG-SEC",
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
            } else if !accept && decision.prompt.counter_window {
                Answer::Indices(vec![])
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

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-015-SOURCE", "Source", 5)
    };
    static LOW: CardDef = CardDef {
        dp: CardNumber::new(9000),
        ..body("T540-015-LOW", "Low", 5)
    };
    static MID: CardDef = CardDef {
        dp: CardNumber::new(11000),
        ..body("T540-015-MID", "Mid", 5)
    };
    static HIGH: CardDef = CardDef {
        dp: CardNumber::new(12000),
        ..body("T540-015-HIGH", "High", 6)
    };
    static IMMUNE: CardDef = CardDef {
        dp: CardNumber::new(9000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
            },
        }],
        ..body("T540-015-IMMUNE", "Immune", 5)
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-015-DRIVER",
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
                        .all_digimons(Filter::any_digimon().min_dp(12000).max_dp(12000))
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
    fn real_play_evolution_attack_and_field_counter_share_the_printed_deletion_box() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &HIGH, &FILL, &SEC]);
        for seat in 0..2 {
            for mode in 0..4 {
                let actor = if mode == 3 { 1 - seat } else { seat };
                let mut game = setup(actor);
                game.players[1 - seat].battle = vec![Instance::new(20, vec![HIGH.number.into()])];
                let action = match mode {
                    0 => {
                        game.players[seat].hand = vec![CARD.number.into()];
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    }
                    1 => {
                        game.players[seat].battle =
                            vec![Instance::new(1, vec![SOURCE.number.into()])];
                        game.players[seat].hand = vec![CARD.number.into()];
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }
                    }
                    2 => {
                        game.players[seat].battle =
                            vec![Instance::new(1, vec![CARD.number.into()])];
                        Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player,
                        }
                    }
                    _ => {
                        game.players[seat].battle =
                            vec![Instance::new(1, vec![CARD.number.into()])];
                        Action::Attack {
                            attacker: 20,
                            target: crate::AttackTargetData::Player,
                        }
                    }
                };
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(action));
                finish(&mut engine, &registry, step, true);
                assert!(engine.committed().players[1 - seat].battle.is_empty());
                assert_eq!(engine.committed().players[seat].security.len(), 5);
                assert_eq!(
                    engine.committed().players[1 - seat].security.len(),
                    if mode == 2 { 4 } else { 5 }
                );
                if mode == 1 {
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(engine.committed().players[1 - seat].security.len(), 4);
                }
            }
        }
    }
    #[test]
    fn leave_prevention_requires_an_actual_enemy_deletion_and_only_the_written_upper_cap_gets_the_inherited_bonus()
     {
        let bonus = &crate::cards::card_ex13_007::CARD;
        let registry = Registry::new(vec![
            &CARD, &LOW, &MID, &IMMUNE, &DRIVER, bonus, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for boosted in [false, true] {
                    for target in [&LOW, &MID, &IMMUNE] {
                        for accept in [false, true] {
                            let actor = if opponent { 1 - seat } else { seat };
                            let mut game = setup(actor);
                            game.players[seat].battle = vec![Instance::new(
                                1,
                                if boosted {
                                    vec![bonus.number.into(), CARD.number.into()]
                                } else {
                                    vec![CARD.number.into()]
                                },
                            )];
                            game.players[1 - seat].battle =
                                vec![Instance::new(20, vec![target.number.into()])];
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![DRIVER.number.into()]));
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            let kept = opponent
                                && accept
                                && target.number != IMMUNE.number
                                && (target.number == LOW.number || boosted);
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 1),
                                kept
                            );
                            assert_eq!(
                                engine.committed().players[1 - seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 20),
                                !kept
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn real_assembly_keeps_the_twelve_thousand_minimum_even_with_two_dp_deletion_cap_sources() {
        let three = &crate::cards::card_ex13_007::CARD;
        let four = &crate::cards::card_ex13_010::CARD;
        let five = &crate::cards::card_ex13_013::CARD;
        let registry = Registry::new(vec![&CARD, three, four, five, &HIGH, &MID, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[seat].trash =
                vec![three.number.into(), four.number.into(), five.number.into()];
            game.players[1 - seat].battle = vec![
                Instance::new(20, vec![HIGH.number.into()]),
                Instance::new(21, vec![MID.number.into()]),
            ];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Assembly {
                    player: seat,
                    hand_idx: 0,
                    trash_indices: vec![],
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert!(
                !engine.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert!(
                engine.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 21)
            );
            assert_eq!(engine.committed().players[seat].battle[0].stack().len(), 4);
        }
    }
    static HIGH_IMMUNE: CardDef = CardDef {
        dp: CardNumber::new(12000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
            },
        }],
        ..body("T540-015-HIGH-IMMUNE", "High immune", 6)
    };
    #[test]
    fn actual_failed_deletion_trashes_security_for_an_ineligible_or_protected_opponent() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &LOW, &HIGH_IMMUNE, &FILL, &SEC]);
        for seat in 0..2 {
            for target in [&LOW, &HIGH_IMMUNE] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[1 - seat].battle = vec![Instance::new(20, vec![target.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                finish(&mut engine, &registry, step, true);
                assert!(
                    engine.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
                assert_eq!(engine.committed().players[1 - seat].security.len(), 4);
            }
        }
    }
    #[test]
    fn printed_keywords_change_actual_battles() {
        crate::state_selection_test_support::printed_keyword_battles(
            &CARD,
            &[Property::Raid, Property::Progress, Property::Blocker],
        );
    }
}
