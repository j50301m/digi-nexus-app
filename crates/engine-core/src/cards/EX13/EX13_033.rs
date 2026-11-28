//! EX13-033 Mistymon / ミスティモン — digimon; yellow / red; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Virus; Traits: 魔法戦士型 / ウィッチェルニー.
//! Digivolve: [{"colors": ["yellow", "red"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[Witchelny] in text: Cost 3
//! ＜Barrier＞[On Play] [When Digivolving] You may place 1 [Witchelny] text card from your hand as the bottom security card. Then, by trashing your top security card, 1 of your Digimon may attack.[All Turns] [Once Per Turn] When your security stack is removed from, 1 of your opponent's Digimon gets -6000 DP for the turn. Then, if you have 3 or fewer security cards, delete 1 of their 6000 DP or lower Digimon.
//! inherited_effect (en): [All Turns] [Once Per Turn] When your security stack is removed from, this Digimon may unsuspend.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ウィッチェルニー」の記述があるLv.4:コスト3
//! ≪防壁≫【登場時】【進化時】自分の手札から、「ウィッチェルニー」の記述があるカード1枚をセキュリティの下に置ける。その後、自分のセキュリティを上から1枚破棄することで、自分のデジモン1体でアタックできる。【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、ターン終了まで、相手のデジモン1体をDP-6000。その後、自分のセキュリティが3枚以下なら、DP6000以下の相手のデジモン1体を消滅させる。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、このデジモンをアクティブにできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「威徹爾尼」Lv.4:消耗值3《壁壘》【登場時】【進化時】從我方手牌中，可將1張有記載「威徹爾尼」的卡片放置在安全區下面。之後，從我方安全區最上面廢除1張卡片，即可使用我方1隻數碼寶貝進行攻擊。【雙方回合】［每回合1次］我方安全區卡片減少時，在回合結束前，對方1隻數碼寶貝的DP值-6000。之後，若我方安全區卡片在3張以下，消滅對方1隻DP值6000以下的數碼寶貝。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］我方安全區卡片減少時，此數碼寶貝可置為活動狀態。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“威彻尔尼”的Lv.4：费用3
//! 《屏障》
//! 【登场时】【进化时】可以从我方的手牌中，将1张记述有“威彻尔尼”的卡牌置于安防区最下方。此后，可丢弃我方安防区最上方的1张卡牌，并可以用我方的1只数码宝贝进行攻击。
//! 【双方的回合】[每回合1次]当我方的安防卡牌减少时，直到回合结束为止，对方1只数码宝贝的DP-6000。此后，若我方持有的安防卡牌不多于3张，则消灭对方1只DP不高于6000的数码宝贝。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以将此数码宝贝转换为活跃状态。
//! security_effect (zh-Hans): none
//! Q&A: Q7309, Q7310, Q7311, Q7312.
use crate::card_query::catalog::ex13_033 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_033::*;
static ATTACK_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashSecurityTop {
        opponent: false,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let ids = ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .filter(|i| ctx.can_effect_attack(i, OptionalAttackScope::Any))
            .collect();
        Ok(ctx
            .pick_from_iids_prompt(ids, 0, 1, &ATTACK)?
            .first()
            .cloned()
            .map_or(Outcome::Nothing, |attacker| {
                Outcome::Sequence(vec![Op::ForceAttack {
                    attacker,
                    end_of_turn: false,
                    suspend: true,
                    digimon_only: false,
                }])
            }))
    }),
});
static PLAY: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let cands = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, id)| {
                ctx.registry
                    .get(id)
                    .is_some_and(|c| query::WITCH.matches(&c))
            })
            .map(|(i, id)| (i, id.clone()))
            .collect::<Vec<_>>();
        let chosen = ctx.pick_from_cards_prompt(
            cands.iter().map(|(_, id)| id.clone()).collect(),
            0,
            1,
            &PLACE,
        )?;
        Ok(chosen
            .first()
            .and_then(|i| cands.get(*i))
            .map(|(index, _)| Op::PlaceHandCardOnSecurityTopFacedown {
                player: ctx.controller,
                index: *index,
                bottom: true,
                face_up: false,
            })
            .into_iter()
            .collect())
    },
    next: &ATTACK_STAGE,
};
static PLAY_BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &PLAY,
};
fn delete_small(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE,
        )?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
fn reduce_then_delete(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
        .into_iter()
        .map(|iid| Op::ModifyDp {
            iid,
            delta: -6000,
            duration: Duration::ThisTurn,
        })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        delete_small(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| delete_small(ctx)))
    }
}
fn unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    ctx.activate_selection(&UNSUSPEND, |_| {
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-033",
    name: "ミスティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::MAGIC_WARRIOR, TypeTrait::WITCHELNY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            in_text: Some(TextToken::Witchelny),
            cost: 3,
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
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may place 1 [Witchelny] text card from your hand as the bottom security card. Then, by trashing your top security card, 1 of your Digimon may attack.",
                "【登場時】【進化時】自分の手札から、「ウィッチェルニー」の記述があるカード1枚をセキュリティの下に置ける。その後、自分のセキュリティを上から1枚破棄することで、自分のデジモン1体でアタックできる。",
                "【登場時】【進化時】從我方手牌中，可將1張有記載「威徹爾尼」的卡片放置在安全區下面。之後，從我方安全區最上面廢除1張卡片，即可使用我方1隻數碼寶貝進行攻擊。",
                "【登场时】【进化时】可以从我方的手牌中，将1张记述有“威彻尔尼”的卡牌置于安防区最下方。此后，可丢弃我方安防区最上方的1张卡牌，并可以用我方的1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, 1 of your opponent's Digimon gets -6000 DP for the turn. Then, if you have 3 or fewer security cards, delete 1 of their 6000 DP or lower Digimon.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、ターン終了まで、相手のデジモン1体をDP-6000。その後、自分のセキュリティが3枚以下なら、DP6000以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，在回合結束前，對方1隻數碼寶貝的DP值-6000。之後，若我方安全區卡片在3張以下，消滅對方1隻DP值6000以下的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，直到回合结束为止，对方1只数码宝贝的DP-6000。此后，若我方持有的安防卡牌不多于3张，则消灭对方1只DP不高于6000的数码宝贝。",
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
                "[All Turns] [Once Per Turn] When your security stack is removed from, this Digimon may unsuspend.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        PLAY_BOX.at(When::OnPlay),
        PLAY_BOX.at(When::WhenDigivolving),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::SecurityRemoved{players,..}if players.contains(&ctx.controller)),
                )),
                run: |ctx| reduce_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::SecurityRemoved{players,..}if players.contains(&ctx.controller)),
                )),
                run: unsuspend,
            },
        ),
    ],
    properties: &[Property::Barrier],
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

    static HOST: CardDef = CardDef {
        dp: CardNumber::new(9000),
        ..body("T540-SEC-HOST", "Host", 6)
    };
    static LOW: CardDef = CardDef {
        dp: CardNumber::new(6000),
        ..body("T540-SEC-LOW", "Low", 4)
    };
    static HIGH: CardDef = CardDef {
        dp: CardNumber::new(14000),
        ..body("T540-SEC-HIGH", "High", 6)
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-SEC-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OTHER_DRIVER: CardDef = CardDef {
        number: "T540-SEC-OTHER-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_own_security_removal_on_either_turn_only_unsuspends_the_inherited_host_once() {
        let registry = Registry::new(vec![&CARD, &HOST, &DRIVER, &OTHER_DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for remove_own in [false, true] {
                    for inherited in [false, true] {
                        for accept in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let mut game = setup(actor);
                            game.players[seat].battle = vec![
                                Instance::new(
                                    1,
                                    if inherited {
                                        vec![CARD.number.into(), HOST.number.into()]
                                    } else {
                                        vec![HOST.number.into()]
                                    },
                                )
                                .with_suspended(true),
                            ];
                            let driver = if own_turn == remove_own {
                                &DRIVER
                            } else {
                                &OTHER_DRIVER
                            };
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![driver.number.into()]));
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            let ready = inherited && remove_own && accept;
                            assert_eq!(
                                engine.committed().players[seat].battle[0].suspended,
                                !ready
                            );
                            if ready && own_turn {
                                let step = input(
                                    &mut engine,
                                    &registry,
                                    Ok(Action::Attack {
                                        attacker: 1,
                                        target: crate::AttackTargetData::Player,
                                    }),
                                );
                                finish(&mut engine, &registry, step, false);
                                let step = input(
                                    &mut engine,
                                    &registry,
                                    Ok(Action::ActivateMain { iid: 9 }),
                                );
                                finish(&mut engine, &registry, step, true);
                                assert!(engine.committed().players[seat].battle[0].suspended);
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
        ..body("T540-033-SOURCE", "Source", 4)
    };
    static WITCH: CardDef = CardDef {
        traits: &[TypeTrait::WITCHELNY],
        ..body("T540-033-WITCH", "Witch", 3)
    };
    #[test]
    fn actual_special_evolution_places_a_hand_card_before_the_separate_security_attack_payment() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &WITCH, &FILL, &SEC]);
        for seat in 0..2 {
            for security in [0, 2] {
                for place in [false, true] {
                    for pay in [false, true] {
                        let mut game = setup(seat);
                        game.players[seat].battle =
                            vec![Instance::new(1, vec![SOURCE.number.into()])];
                        game.players[seat].hand = vec![CARD.number.into(), WITCH.number.into()];
                        game.players[seat].security =
                            vec![SecCard::down(SEC.number.into()); security];
                        let mut engine = Engine::new(game, &registry);
                        let mut step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::Digivolve {
                                player: seat,
                                hand_idx: 0,
                                target: 1,
                            }),
                        );
                        for _ in 0..96 {
                            if step != StepResult::AwaitDecision {
                                break;
                            }
                            let d = engine.decision().unwrap();
                            let a = if d.prompt.label.as_ref() == Some(PLACE.text()) && !place {
                                Answer::Indices(vec![])
                            } else if d.prompt.label.as_ref() == Some(COST.text()) && !pay {
                                Answer::Bool(false)
                            } else if d.prompt.intent == PickIntent::Block {
                                Answer::Iids(vec![])
                            } else if let DecisionKind::ChoosePendingEffect { .. } = &d.kind {
                                Answer::Number(0)
                            } else if d.prompt.label.as_ref() == Some(ATTACK.text()) {
                                Answer::Iids(vec![1])
                            } else if let DecisionKind::ChooseMode {
                                labels, decline, ..
                            } = d.kind.selection_kind()
                            {
                                Answer::Number(
                                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                                        as i32,
                                )
                            } else {
                                crate::card_test_choices::first_complete_selection(&d.kind)
                            };
                            step = answer(&mut engine, &registry, a);
                        }
                        assert_eq!(step, StepResult::Idle);
                        let paid = pay && (security > 0 || place);
                        assert_eq!(
                            engine.committed().players[seat].security.len(),
                            security + usize::from(place) - usize::from(paid)
                        );
                        assert_eq!(
                            engine.committed().players[1 - seat].security.len(),
                            if paid { 4 } else { 5 }
                        );
                        assert_eq!(
                            engine.committed().players[seat]
                                .hand
                                .iter()
                                .any(|c| c == WITCH.number),
                            !place
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn actual_security_removal_keeps_zero_dp_in_the_frame_until_its_conditional_delete() {
        let registry = Registry::new(vec![&CARD, &LOW, &HIGH, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for security in [4, 5] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(9, vec![DRIVER.number.into()]),
                ];
                game.players[seat].security = vec![SecCard::down(SEC.number.into()); security];
                game.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]),
                    Instance::new(21, vec![HIGH.number.into()]),
                ];
                let mut engine = Engine::new(game, &registry);
                let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                finish(&mut engine, &registry, step, true);
                assert!(
                    !engine.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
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
                    security == 4
                );
                assert_eq!(
                    events.iter().any(|e| matches!(
                        e,
                        ClientEvent::Deleted {
                            cause: Cause::DpZero,
                            ..
                        }
                    )),
                    security == 5
                );
            }
        }
    }
    static LARGE_ENEMY: CardDef = CardDef {
        dp: CardNumber::new(40000),
        ..body("T540-033-LARGE-ENEMY", "Enemy", 7)
    };
    #[test]
    fn the_nested_attack_can_evolve_first_and_lose_the_old_security_pending_box() {
        let egg = &crate::cards::card_ex13_004::CARD;
        let into = &crate::cards::card_ex13_037::CARD;
        let registry = Registry::new(vec![&CARD, egg, into, &SOURCE, &LARGE_ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for egg_first in [false, true] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(
                    1,
                    vec![egg.number.into(), SOURCE.number.into()],
                )];
                game.players[seat].hand = vec![CARD.number.into(), into.number.into()];
                game.players[1 - seat].battle =
                    vec![Instance::new(20, vec![LARGE_ENEMY.number.into()])];
                let mut engine = Engine::new(game, &registry);
                let mut step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                let mut saw_joint = false;
                for _ in 0..128 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = engine.decision().unwrap();
                    let a = if d.prompt.label.as_ref() == Some(PLACE.text()) {
                        Answer::Indices(vec![])
                    } else if d.prompt.label.as_ref() == Some(ATTACK.text()) {
                        Answer::Iids(vec![1])
                    } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                        let old = options.iter().position(|o| {
                            o.effect_ref
                                .as_ref()
                                .is_some_and(|r| r.card == CARD.number && r.id == "main-2")
                        });
                        let egg_index = options.iter().position(|o| {
                            o.effect_ref.as_ref().is_some_and(|r| r.card == egg.number)
                        });
                        if old.is_some() && egg_index.is_some() {
                            saw_joint = true;
                        }
                        Answer::Number(if egg_first {
                            egg_index.or(old).unwrap_or(0)
                        } else {
                            old.or(egg_index).unwrap_or(0)
                        } as i32)
                    } else if d.prompt.intent == PickIntent::Block
                        || matches!(
                            d.kind.selection_kind(),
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
                    } = d.kind.selection_kind()
                    {
                        Answer::Number(
                            (0..labels.len()).find(|i| Some(*i) != *decline).unwrap() as i32
                        )
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut engine, &registry, a);
                }
                assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
                assert!(
                    saw_joint,
                    "both printed sources must be offered in the nested attack"
                );
                assert_eq!(
                    engine.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(into.number)
                );
                assert_eq!(
                    crate::effective_dp(engine.committed(), &registry, 20),
                    if egg_first { 28000 } else { 22000 }
                );
            }
        }
    }
    #[test]
    fn printed_keywords_change_actual_battles() {
        crate::state_selection_test_support::printed_keyword_battles(&CARD, &[Property::Barrier]);
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::OnPlay,
        );
    }
}
