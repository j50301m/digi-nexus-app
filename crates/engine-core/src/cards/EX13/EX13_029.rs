//! EX13-029 FlameWizardmon / フレイウィザーモン — digimon; yellow / red; Lv.4; DP 5000; play cost 5.
//! Form: Armor Form; Attribute: Virus; Traits: 魔人型 / ウィッチェルニー.
//! Digivolve: [{"colors": ["yellow", "red"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Witchelny] in text: Cost 2
//! ＜Armor Purge＞[When Digivolving] [When Attacking] [Once Per Turn] By trashing your top security card, 1 of your opponent's Digimon gets -4000 DP for the turn. After, if you have 3 or fewer security cards, delete 1 of your opponent's Digimon with 4000 DP or less.(Rule) Name: Also treated as [Wizardmon].
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon with [Dynasmon] or [Witchelny] in its text would leave the battle area by your opponent's effects, by trashing your top security card, it doesn't leave.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ウィッチェルニー」の記述があるLv.3:コスト2
//! ≪アーマー解除≫【進化時】【アタック時】[ターン1回]自分のセキュリティを上から1枚破棄することで、ターン終了まで、相手のデジモン1体をDP-4000。さらに、自分のセキュリティが3枚以下なら、DP4000以下の相手のデジモン1体を消滅させる。〈ルール〉名称:「ウィザーモン」としても扱う。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]「デュナスモン」/「ウィッチェルニー」の記述があるこのデジモンが相手の効果でバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「威徹爾尼」Lv.3:消耗值2《解除裝甲》【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，在回合結束前，對方1隻數碼寶貝的DP值-4000。而且，若我方安全區卡片在3張以下，消滅對方1隻DP值4000以下的數碼寶貝。〈規則〉名稱:也可視為「巫師獸」。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］有記載「杜納斯獸」/「威徹爾尼」的此數碼寶貝因對方的效果即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“威彻尔尼”的Lv.3：费用2
//! 《装甲解除》
//! 【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，直到回合结束为止，对方1只数码宝贝的DP-4000。接着，若我方持有的安防卡牌不多于3张，则消灭对方1只DP不高于4000的数码宝贝。
//! <规则>名称：也视为“巫师兽”。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当记述有“君主兽”/“威彻尔尼”的此数码宝贝因对方效果将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7289, Q7290, Q7291, Q7292.
use crate::card_query::catalog::ex13_029 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_029::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashSecurityTop {
        opponent: false,
        count: 1,
    }),
    benefit: &EffectStage::Then {
        run: |ctx, _| {
            Ok(ctx
                .pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
                .into_iter()
                .map(|iid| Op::ModifyDp {
                    iid,
                    delta: -4000,
                    duration: Duration::ThisTurn,
                })
                .collect())
        },
        next: &EffectStage::If {
            condition: |ctx, _| ctx.game.security_len(ctx.controller) <= 3,
            then: &EffectStage::Process(|ctx, _| {
                Ok(ctx
                    .pick_digimon_prompt(
                        Filter::opponent_digimon()
                            .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
                        false,
                        &DELETE,
                    )?
                    .map_or(Outcome::Nothing, |iid| {
                        Outcome::Sequence(vec![Op::Delete { iid }])
                    }))
            }),
        },
    },
});
static PAY_BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    stages: &PAY,
};
static PREVENT: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::WouldLeaveBoard{members}if members.iter().any(|m|&m.iid==me&&m.by_player==Some(1-ctx.controller)&&m.facts.as_ref().is_some_and(|d|query::DYNA.matches_event(d)||query::HOST_WITCH.matches_event(d)))))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PreventLeaves {
            targets: ctx.self_iid.clone().into_iter().collect(),
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-029",
    name: "フレイウィザーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Armor,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::WIZARD, TypeTrait::WITCHELNY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            in_text: Some(TextToken::Witchelny),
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
            text: PromptText::new(
                "＜Armor Purge＞",
                "≪アーマー解除≫",
                "《解除裝甲》",
                "《装甲解除》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing your top security card, 1 of your opponent's Digimon gets -4000 DP for the turn. After, if you have 3 or fewer security cards, delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【進化時】【アタック時】[ターン1回]自分のセキュリティを上から1枚破棄することで、ターン終了まで、相手のデジモン1体をDP-4000。さらに、自分のセキュリティが3枚以下なら、DP4000以下の相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，在回合結束前，對方1隻數碼寶貝的DP值-4000。而且，若我方安全區卡片在3張以下，消滅對方1隻DP值4000以下的數碼寶貝。",
                "【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，直到回合结束为止，对方1只数码宝贝的DP-4000。接着，若我方持有的安防卡牌不多于3张，则消灭对方1只DP不高于4000的数码宝贝。",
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
                "[All Turns] [Once Per Turn] When this Digimon with [Dynasmon] or [Witchelny] in its text would leave the battle area by your opponent's effects, by trashing your top security card, it doesn't leave.",
                "【お互いのターン】[ターン1回]「デュナスモン」/「ウィッチェルニー」の記述があるこのデジモンが相手の効果でバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］有記載「杜納斯獸」/「威徹爾尼」的此數碼寶貝因對方的效果即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当记述有“君主兽”/“威彻尔尼”的此数码宝贝因对方效果将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        PAY_BOX.at(When::WhenDigivolving),
        PAY_BOX.at(When::WhenAttacking),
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
    properties: &[Property::ArmorPurge],
    also_named: &["ウィザーモン"],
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

    static HOST: CardDef = body("T540-WITCH-DYNA", "デュナスモン", 6);
    static WITCH: CardDef = CardDef {
        traits: &[TypeTrait::WITCHELNY],
        ..body("T540-WITCH-TRAIT", "Witch", 6)
    };
    static OTHER: CardDef = body("T540-WITCH-OTHER", "Other", 6);
    static DRIVER: CardDef = CardDef {
        number: "T540-WITCH-DRIVER",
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
                        .all_digimons(Filter::any_digimon())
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
    fn actual_opponent_effect_leave_can_pay_one_security_only_for_the_inherited_text_host_once() {
        let registry = Registry::new(vec![&CARD, &HOST, &WITCH, &OTHER, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for inherited in [false, true] {
                    for target in [&HOST, &WITCH, &OTHER] {
                        for security in [0, 2] {
                            for accept in [false, true] {
                                let actor = if opponent { 1 - seat } else { seat };
                                let mut game = setup(actor);
                                game.players[seat].battle = vec![Instance::new(
                                    1,
                                    if inherited {
                                        vec![CARD.number.into(), target.number.into()]
                                    } else {
                                        vec![target.number.into()]
                                    },
                                )];
                                game.players[seat].security =
                                    vec![SecCard::down(SEC.number.into()); security];
                                game.players[actor]
                                    .battle
                                    .push(Instance::new(9, vec![DRIVER.number.into()]));
                                let mut engine = Engine::new(game, &registry);
                                let step = input(
                                    &mut engine,
                                    &registry,
                                    Ok(Action::ActivateMain { iid: 9 }),
                                );
                                finish(&mut engine, &registry, step, accept);
                                let kept = opponent
                                    && inherited
                                    && target.number != OTHER.number
                                    && security > 0
                                    && accept;
                                assert_eq!(
                                    engine.committed().players[seat]
                                        .battle
                                        .iter()
                                        .any(|i| i.iid == 1),
                                    kept
                                );
                                assert_eq!(
                                    engine.committed().players[seat].security.len(),
                                    security - usize::from(kept)
                                );
                                if kept {
                                    let step = input(
                                        &mut engine,
                                        &registry,
                                        Ok(Action::ActivateMain { iid: 9 }),
                                    );
                                    finish(&mut engine, &registry, step, true);
                                    assert!(
                                        !engine.committed().players[seat]
                                            .battle
                                            .iter()
                                            .any(|i| i.iid == 1)
                                    );
                                    assert_eq!(
                                        engine.committed().players[seat].security.len(),
                                        security - 1
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::WITCHELNY],
        ..body("T540-029-SOURCE", "Source", 3)
    };
    static LOW: CardDef = CardDef {
        dp: CardNumber::new(4000),
        ..body("T540-029-LOW", "Low", 4)
    };
    static HIGH: CardDef = CardDef {
        dp: CardNumber::new(8000),
        ..body("T540-029-HIGH", "High", 5)
    };
    #[test]
    fn actual_security_payment_gates_the_entire_effect_and_zero_dp_survives_until_the_written_delete()
     {
        let registry = Registry::new(vec![&CARD, &SOURCE, &LOW, &HIGH, &FILL, &SEC]);
        for seat in 0..2 {
            for security in [0, 1, 4, 5] {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                    game.players[seat].hand = vec![CARD.number.into()];
                    game.players[seat].security = vec![SecCard::down(SEC.number.into()); security];
                    game.players[1 - seat].battle = vec![
                        Instance::new(20, vec![LOW.number.into()]),
                        Instance::new(21, vec![HIGH.number.into()]),
                    ];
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
                    finish(&mut engine, &registry, step, accept);
                    let paid = security > 0 && accept;
                    assert_eq!(
                        engine.committed().players[seat].security.len(),
                        security - usize::from(paid)
                    );
                    assert_eq!(
                        engine.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20),
                        !paid
                    );
                    assert_eq!(crate::effective_dp(engine.committed(), &registry, 21), 8000);
                    let events = engine
                        .completed_steps()
                        .iter()
                        .flat_map(|s| s.events.project(crate::EventViewer::Seat(seat)))
                        .collect::<Vec<_>>();
                    assert_eq!(
                        events.iter().any(|e| matches!(
                            e,
                            ClientEvent::Deleted {
                                cause: Cause::Effect,
                                ..
                            }
                        )),
                        paid && security <= 4
                    );
                    assert_eq!(
                        events.iter().any(|e| matches!(
                            e,
                            ClientEvent::Deleted {
                                cause: Cause::DpZero,
                                ..
                            }
                        )),
                        paid && security == 5
                    );
                }
            }
        }
    }
    #[test]
    fn printed_keywords_change_actual_battles() {
        crate::state_selection_test_support::printed_keyword_battles(
            &CARD,
            &[Property::ArmorPurge],
        );
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::WhenAttacking,
        );
    }
}
