//! EX13-032 Chirinmon / チィリンモン — digimon; yellow; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Vaccine; Traits: 聖獣型 / セイバーズ.
//! Digivolve: [{"colors": ["yellow"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[DATA SQUAD] trait: Cost 3
//! [When Digivolving] [When Attacking] [Once Per Turn] By trashing your top security card or the bottom face-down card from under any of your Tamers, this Digimon unsuspends. After, 1 of your opponent's Digimon can't activate [When Digivolving] effects until their turn ends.[All Turns] When this Digimon would leave the battle area, by placing its top stacked card as the top security card, it doesn't leave.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon with [Kentaurosmon] in its name would leave the battle area, by placing its top stacked card as the top security card, it doesn't leave.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.4:コスト3
//! 【進化時】【アタック時】[ターン1回]自分のセキュリティを上から1枚か、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、このデジモンをアクティブにする。さらに、相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮しない。【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンに重ねられているカードを上から1枚セキュリティの上に置くことで、離れない。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]名称に「スレイプモン」を含むこのデジモンがバトルエリアを離れるとき、このデジモンに重ねられているカードを上から1枚セキュリティの上に置くことで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.4:消耗值3【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，或從最下面廢除1張我方馴獸師下面背面朝上的卡片，並將此數碼寶貝置為活動狀態。而且，在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果。【雙方回合】此數碼寶貝即將離開戰鬥區時，將疊放在此數碼寶貝最上面的1張卡片放置在安全區上面，即不會離開。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］名稱包含「八腳馬獸」的此數碼寶貝即將離開戰鬥區時，將疊放在此數碼寶貝最上面的1張卡片放置在安全區上面，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.4：费用3
//! 【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，或可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将此数码宝贝转换为活跃状态。接着，直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果。
//! 【双方的回合】当此数码宝贝将要离开战斗区时，可将重叠在此数码宝贝最上方的1张卡牌置于安防区最上方，并使此数码宝贝不会离开。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当名称中包含“斯雷普兽”的此数码宝贝将要离开战斗区时，可将重叠在此数码宝贝最上方的1张卡牌置于安防区最上方，并使其不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7301, Q7302, Q7303, Q7304, Q7305, Q7306, Q7307, Q7308.
use crate::card_query::catalog::ex13_032 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_032::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::Either {
        first: (&SECURITY, AlternativeCost::TrashOwnSecurityTop),
        second: (
            &STORED,
            AlternativeCost::TrashOwnTamerStored {
                count: StoredAlternativeCount::One,
            },
        ),
        prompt: &PAYMENT,
    },
    benefit: &EffectStage::Then {
        run: |ctx, _| {
            Ok(ctx
                .self_iid
                .clone()
                .into_iter()
                .map(|iid| Op::Unsuspend { iid })
                .collect())
        },
        next: &EffectStage::Process(|ctx, _| {
            Ok(ctx
                .pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT)?
                .map_or(Outcome::Nothing, |iid| {
                    Outcome::Sequence(vec![Op::Restrict {
                        iid,
                        restriction: Restriction::WhenDigivolvingEffects,
                        duration: until_their_turn_end(ctx),
                    }])
                }))
        }),
    },
});
static PAY_BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    stages: &PAY,
};
static PREVENT_TOP: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::WouldLeaveBoard{members}if members.iter().any(|m|&m.iid==me)))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::FieldTopToSecurity {
            host: CostPlacementHost::This,
            bottom: false,
        }),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PreventLeaves {
            targets: ctx.self_iid.clone().into_iter().collect(),
        }),
    }),
};
static PREVENT_INHERITED: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::WouldLeaveBoard{members}if members.iter().any(|m|&m.iid==me&&m.facts.as_ref().is_some_and(|d|d.matches_name(&query::HOST)))))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::FieldTopToSecurity {
            host: CostPlacementHost::This,
            bottom: false,
        }),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PreventLeaves {
            targets: ctx.self_iid.clone().into_iter().collect(),
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-032",
    name: "チィリンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::HOLY_BEAST, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            traits: &["セイバーズ"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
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
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing your top security card or the bottom face-down card from under any of your Tamers, this Digimon unsuspends. After, 1 of your opponent's Digimon can't activate [When Digivolving] effects until their turn ends.",
                "【進化時】【アタック時】[ターン1回]自分のセキュリティを上から1枚か、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、このデジモンをアクティブにする。さらに、相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮しない。",
                "【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，或從最下面廢除1張我方馴獸師下面背面朝上的卡片，並將此數碼寶貝置為活動狀態。而且，在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果。",
                "【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，或可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将此数码宝贝转换为活跃状态。接着，直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, by placing its top stacked card as the top security card, it doesn't leave.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンに重ねられているカードを上から1枚セキュリティの上に置くことで、離れない。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，將疊放在此數碼寶貝最上面的1張卡片放置在安全區上面，即不會離開。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可将重叠在此数码宝贝最上方的1张卡牌置于安防区最上方，并使此数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Kentaurosmon] in its name would leave the battle area, by placing its top stacked card as the top security card, it doesn't leave.",
                "【お互いのターン】[ターン1回]名称に「スレイプモン」を含むこのデジモンがバトルエリアを離れるとき、このデジモンに重ねられているカードを上から1枚セキュリティの上に置くことで、離れない。",
                "【雙方回合】［每回合1次］名稱包含「八腳馬獸」的此數碼寶貝即將離開戰鬥區時，將疊放在此數碼寶貝最上面的1張卡片放置在安全區上面，即不會離開。",
                "【双方的回合】[每回合1次]当名称中包含“斯雷普兽”的此数码宝贝将要离开战斗区时，可将重叠在此数码宝贝最上方的1张卡牌置于安防区最上方，并使其不会离开。",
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
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_TOP,
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT_INHERITED,
            },
        ),
    ],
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
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChooseCardsSumCapped {
                values,
                cap,
                max_count,
                ..
            } = decision.kind.selection_kind()
            {
                let mut ids = vec![];
                let mut total = 0;
                if accept {
                    for (i, v) in values.iter().enumerate() {
                        if ids.len() >= max_count.unwrap_or(values.len()) {
                            break;
                        }
                        if total + v <= *cap {
                            ids.push(i);
                            total += v;
                        }
                    }
                }
                Answer::Indices(ids)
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
        ..body("T540-032-SOURCE", "Source", 4)
    };
    static BASE: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-032-BASE", "Base", 4)
    };
    static ENEMY_BOX: EffectBox = EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 1,
        condition: None,
        run: |ctx| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        },
    };
    static INTO: CardDef = CardDef {
        colors: &[Color::Red],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 1,
            ..DigivolveReq::EMPTY
        }],
        effects: &[
            ENEMY_BOX.at(When::WhenDigivolving),
            ENEMY_BOX.at(When::WhenAttacking),
        ],
        ..body("T540-032-INTO", "Into", 5)
    };
    static TAMER: CardDef = CardDef {
        number: "T540-032-TAMER",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static STORED_BOTTOM: CardDef = CardDef {
        number: "T540-032-STORED-BOTTOM",
        card_type: CardType::Option,
        ..CardDef::EMPTY
    };
    static STORED_TOP: CardDef = CardDef {
        number: "T540-032-STORED-TOP",
        card_type: CardType::Option,
        ..CardDef::EMPTY
    };
    static HOST: CardDef = body("T540-032-HOST", "スレイプモンX抗体", 6);
    static OTHER: CardDef = body("T540-032-OTHER", "Other", 6);
    static DRIVER: CardDef = CardDef {
        number: "T540-032-DRIVER",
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
                        .all_digimons(Filter::any_digimon().min_level(5))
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
    fn actual_security_or_bottom_stored_payment_unsuspends_and_suppresses_only_digivolving_without_spending_the_enemy_once_limit()
     {
        let registry = Registry::new(vec![
            &CARD,
            &SOURCE,
            &BASE,
            &INTO,
            &TAMER,
            &STORED_BOTTOM,
            &STORED_TOP,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for stored in [false, true] {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle =
                        vec![Instance::new(1, vec![SOURCE.number.into()]).with_suspended(true)];
                    game.players[seat].hand = vec![CARD.number.into()];
                    if stored {
                        game.players[seat].security.clear();
                        game.players[seat].battle.push(
                            Instance::new(9, vec![TAMER.number.into()]).with_facedown_digivolution(
                                vec![STORED_TOP.number.into(), STORED_BOTTOM.number.into()],
                            ),
                        );
                    }
                    game.players[1 - seat].battle =
                        vec![Instance::new(20, vec![BASE.number.into()])];
                    game.players[1 - seat].hand = vec![INTO.number.into()];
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
                    assert_eq!(
                        engine.committed().players[seat].battle[0].suspended,
                        !accept
                    );
                    if stored {
                        assert_eq!(
                            engine.committed().players[seat]
                                .trash
                                .iter()
                                .any(|c| c == STORED_BOTTOM.number),
                            accept
                        );
                        assert!(
                            !engine.committed().players[seat]
                                .trash
                                .iter()
                                .any(|c| c == STORED_TOP.number)
                        );
                    } else {
                        assert_eq!(
                            engine.committed().players[seat].security.len(),
                            if accept { 4 } else { 5 }
                        );
                    }
                    let step = input(&mut engine, &registry, Ok(Action::Pass));
                    finish(&mut engine, &registry, step, false);
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Digivolve {
                            player: 1 - seat,
                            hand_idx: 0,
                            target: 20,
                        }),
                    );
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(
                        engine.committed().memory,
                        (2 + i32::from(!accept)) * if seat == 0 { -1 } else { 1 }
                    );
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Attack {
                            attacker: 20,
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(engine.committed().memory, if seat == 0 { -3 } else { 3 });
                }
            }
        }
    }
    #[test]
    fn actual_top_prevention_requires_a_lower_card_and_can_reuse_the_next_top_copy() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for copies in 1..4 {
                for accept in [false, true] {
                    let mut game = setup(1 - seat);
                    game.players[seat].battle =
                        vec![Instance::new(1, vec![CARD.number.into(); copies])];
                    game.players[1 - seat].battle =
                        vec![Instance::new(9, vec![DRIVER.number.into()])];
                    let mut engine = Engine::new(game, &registry);
                    for n in 0..copies {
                        let step =
                            input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                        finish(&mut engine, &registry, step, accept);
                        let kept = accept && n + 1 < copies;
                        assert_eq!(
                            engine.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1),
                            kept
                        );
                        assert_eq!(
                            engine.committed().players[seat].security.len(),
                            5 + if accept { (n + 1).min(copies - 1) } else { 0 }
                        );
                        if !kept {
                            break;
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn actual_inherited_prevention_needs_kentaurosmon_and_places_the_hosts_top_as_security() {
        let registry = Registry::new(vec![&CARD, &HOST, &OTHER, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for matching in [false, true] {
                for accept in [false, true] {
                    let mut game = setup(1 - seat);
                    let host = if matching { HOST.number } else { OTHER.number };
                    game.players[seat].battle =
                        vec![Instance::new(1, vec![CARD.number.into(), host.into()])];
                    game.players[1 - seat].battle =
                        vec![Instance::new(9, vec![DRIVER.number.into()])];
                    let mut engine = Engine::new(game, &registry);
                    let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                    finish(&mut engine, &registry, step, accept);
                    let kept = matching && accept;
                    assert_eq!(
                        engine.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1),
                        kept
                    );
                    assert_eq!(
                        engine.committed().players[seat].security.len(),
                        5 + usize::from(kept)
                    );
                    if kept {
                        assert_eq!(
                            engine.committed().players[seat]
                                .security
                                .last()
                                .unwrap()
                                .card
                                .as_str(),
                            host
                        );
                        assert_eq!(
                            engine.committed().players[seat].battle[0]
                                .stack_top()
                                .map(String::as_str),
                            Some(CARD.number)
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
