//! EX13-030 Reppamon / レッパモン — digimon; yellow; Lv.4; DP 5000; play cost 5.
//! Form: Champion; Attribute: Vaccine; Traits: 聖獣型 / セイバーズ.
//! Digivolve: [{"colors": ["yellow"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[DATA SQUAD] trait: Cost 2
//! ＜Barrier＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing your top security card, you may play 1 [Richard Sampson] from your hand or trash without paying the cost.
//! inherited_effect (en): ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.3:コスト2
//! ≪防壁≫【登場時】【進化時】【アタック時】[ターン1回]自分のセキュリティを上から1枚破棄することで、自分の手札/トラッシュから、「薩摩廉太郎」1枚をコストを支払わず登場できる。
//! inherited_effect (ja): ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.3:消耗值2《壁壘》【登場時】【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，從我方手牌/廢卡區中，1張「薩摩廉太郎」不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): 《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.3：费用2
//! 《屏障》
//! 【登场时】【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，并可以从我方的手牌/废弃区中，不支付费用登场1张“萨摩廉太郎”。
//! inherited_effect (zh-Hans): 《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）
//! security_effect (zh-Hans): none
//! Q&A: Q7293.
use crate::card_query::catalog::ex13_030 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_030::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashSecurityTop {
        opponent: false,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            pick_free_play_from_zones_offered(
                ctx,
                &[Zone::Hand, Zone::Trash],
                |c| query::SAMPSON.matches(&c),
                &PLAY,
            )?
            .into_iter()
            .collect(),
        ))
    }),
});
static PAY_BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    stages: &PAY,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-030",
    name: "レッパモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::HOLY_BEAST, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["セイバーズ"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Barrier＞", "≪防壁≫", "《壁壘》", "《屏障》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing your top security card, you may play 1 [Richard Sampson] from your hand or trash without paying the cost.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分のセキュリティを上から1枚破棄することで、自分の手札/トラッシュから、「薩摩廉太郎」1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，從我方手牌/廢卡區中，1張「薩摩廉太郎」不需耗費消耗值即可登場。",
                "【登场时】【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，并可以从我方的手牌/废弃区中，不支付费用登场1张“萨摩廉太郎”。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)",
                "≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）",
                "《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）",
                "《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）",
            ),
        },
    ],
    effects: &[
        PAY_BOX.at(When::OnPlay),
        PAY_BOX.at(When::WhenDigivolving),
        PAY_BOX.at(When::WhenAttacking),
    ],
    properties: &[Property::Barrier],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Unmarked,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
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
        colors: &[Color::Purple],
        traits: &[TypeTrait::DATA_SQUAD],
        ..body("T540-030-SOURCE", "Source", 3)
    };
    static HOST: CardDef = CardDef {
        dp: CardNumber::new(5000),
        ..body("T540-030-HOST", "Host", 5)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(10000),
        ..body("T540-030-ENEMY", "Enemy", 6)
    };
    static SAMPSON: CardDef = CardDef {
        number: "T540-030-SAMPSON",
        name: "薩摩廉太郎",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static WRONG: CardDef = CardDef {
        number: "T540-030-WRONG",
        name: "Other",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_play_or_special_evolution_can_play_from_hand_trash_or_the_security_card_just_paid() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &SAMPSON, &WRONG, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for zone in 0..3 {
                    for security in [0, 2] {
                        for accept in [false, true] {
                            let mut game = setup(seat);
                            game.players[seat].hand = vec![CARD.number.into()];
                            game.players[seat].security =
                                vec![SecCard::down(SEC.number.into()); security];
                            if zone == 0 {
                                game.players[seat].hand.push(SAMPSON.number.into());
                            } else if zone == 1 {
                                game.players[seat].trash = vec![SAMPSON.number.into()];
                            } else if security > 0 {
                                game.players[seat].security[security - 1] =
                                    SecCard::down(SAMPSON.number.into());
                            }
                            let action = if evolve {
                                game.players[seat].battle =
                                    vec![Instance::new(1, vec![SOURCE.number.into()])];
                                Action::Digivolve {
                                    player: seat,
                                    hand_idx: 0,
                                    target: 1,
                                }
                            } else {
                                Action::PlayFromHand {
                                    player: seat,
                                    idx: 0,
                                }
                            };
                            let mut engine = Engine::new(game, &registry);
                            let step = input(&mut engine, &registry, Ok(action));
                            finish(&mut engine, &registry, step, accept);
                            let paid = security > 0 && accept;
                            assert_eq!(
                                engine.committed().players[seat].security.len(),
                                security - usize::from(paid)
                            );
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.stack_top().is_some_and(|c| c == SAMPSON.number)),
                                paid
                            );
                            assert_eq!(
                                engine.committed().memory,
                                (10 - if evolve {
                                    2
                                } else {
                                    CARD.play_cost.test_value()
                                }) * if seat == 0 { 1 } else { -1 }
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn barrier_from_either_source_role_pays_only_for_a_real_battle_loss() {
        let registry = Registry::new(vec![&CARD, &HOST, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                for security in [0, 1] {
                    for accept in [false, true] {
                        let mut game = setup(seat);
                        game.players[seat].battle = vec![Instance::new(
                            1,
                            if inherited {
                                vec![CARD.number.into(), HOST.number.into()]
                            } else {
                                vec![CARD.number.into()]
                            },
                        )];
                        game.players[seat].security =
                            vec![SecCard::down(SEC.number.into()); security];
                        game.players[1 - seat].battle =
                            vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true)];
                        let mut engine = Engine::new(game, &registry);
                        let mut step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Digimon(20),
                            }),
                        );
                        for _ in 0..64 {
                            if step != StepResult::AwaitDecision {
                                break;
                            }
                            let d = engine.decision().unwrap();
                            let a = if d.prompt.label.as_ref() == Some(COST.text()) {
                                Answer::Bool(false)
                            } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                                Answer::Number(if accept { 0 } else { options.len() as i32 })
                            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                                Answer::Optional(None)
                            } else if !accept && matches!(d.kind, DecisionKind::YesNo) {
                                Answer::Bool(false)
                            } else {
                                crate::card_test_choices::first_complete_selection(&d.kind)
                            };
                            step = answer(&mut engine, &registry, a);
                        }
                        assert_eq!(step, StepResult::Idle);
                        let saved = security > 0 && accept;
                        assert_eq!(
                            engine.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1),
                            saved
                        );
                        assert_eq!(
                            engine.committed().players[seat].security.len(),
                            security - usize::from(saved)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::WhenAttacking,
        );
    }
}
