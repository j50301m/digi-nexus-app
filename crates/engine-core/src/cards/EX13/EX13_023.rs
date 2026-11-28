//! EX13-023 UlforceVeedramon / アルフォースブイドラモン — digimon; blue; Lv.6; DP 12000; play cost 12.
//! Form: Mega; Attribute: Vaccine; Traits: 聖騎士型 / ロイヤルナイツ / CS.
//! Digivolve: [{"colors": ["blue"], "cost": 3, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3
//! ＜Blocker＞ ＜Evade＞ [On Play] [When Digivolving] [When Attacking] [Once Per Turn] 1 of your Digimon may change orientation.[On Play] [When Digivolving] You may return all of your opponent's Digimon with the fewest digivolution cards to the bottom of the deck.[All Turns] Your opponent's effects can't reduce this unsuspended Digimon's DP, return its stacked cards to the hand or deck, or trash them.
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all w/[Veemon]/[Veedramon] in name
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「CS」を持つLv.5:コスト3
//! ≪ブロッカー≫≪回避≫【登場時】【進化時】【アタック時】[ターン1回]自分のデジモン1体の表示形式を変更できる。【登場時】【進化時】最も進化元枚数の少ない相手のデジモン全てをデッキの下に戻せる。【お互いのターン】アクティブ状態のこのデジモンは相手の効果で、DPをマイナスされず、重ねられているカードは手札/デッキに戻らず、破棄されない。
//! [特殊登場] アセンブリ-5:名称に「ブイモン」/「ブイドラモン」を含む、Lv.5×Lv.4×Lv.3
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「CS」特徵Lv.5:消耗值3《格擋》《回避》【登場時】【進化時】【攻擊時】［每回合1次］可以變更我方1隻數碼寶貝的表現形式。【登場時】【進化時】可將對方全數進化元卡張數最少的數碼寶貝放回卡組下面 。【雙方回合】活動狀態的此數碼寶貝不會因對方的效果減少DP值、疊放的卡片不會放回手牌/卡組、也不會被廢除。集結-5:名稱包含「V仔獸」/「V龍獸」Lv.5×Lv.4×Lv.3
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“CS”特征的Lv.5：费用3
//! 《阻挡者》《回避》
//! 【登场时】【进化时】【攻击时】[每回合1次]可以变更我方1只数码宝贝的表示形式。
//! 【登场时】【进化时】可以将对方所有进化源张数最少的数码宝贝放回到其卡组最下方。
//! 【双方的回合】活跃状态的此数码宝贝的DP不会因对方效果减少，且重叠的卡牌不会因对方效果放回到手牌/卡组以及被丢弃。
//! 【组装-5：名称中包含“V仔兽”/“V龙兽”，且Lv.5×Lv.4×Lv.3】
//! ※名称中包含“XV兽”也作为对象
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7265, Q7266, Q7267, Q7268, Q7269.
use crate::card_query::catalog::ex13_023 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_023::*;
fn orientation(ctx: &ActivationCtx) -> RunResult {
    let ids = ctx.all_digimons(Filter::your_digimon());
    if ids.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ORIENTATION, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(ids, 1, 1, &ORIENTATION)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let op = if ctx.game.instance(&iid).is_some_and(|i| i.suspended()) {
            Op::Unsuspend { iid }
        } else {
            Op::Suspend { iid }
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn return_least(ctx: &ActivationCtx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let min = ids
        .iter()
        .filter_map(|i| ctx.game.instance(i).map(|i| i.digivolution_len()))
        .min();
    let ids = ids
        .into_iter()
        .filter(|i| {
            ctx.game
                .instance(i)
                .is_some_and(|i| Some(i.digivolution_len()) == min)
        })
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN, |_| {
        Ok(ops_or_nothing(
            Simultaneous::ReturnToDeck {
                targets: ids,
                top: false,
            }
            .into_ops(),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static ORIENTATION_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: orientation,
};
static RETURN_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: return_least,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-023",
    name: "アルフォースブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::HOLY_WARRIOR,
        TypeTrait::ROYAL_KNIGHT,
        TypeTrait::CS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["CS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Blocker＞ ＜Evade＞",
                "≪ブロッカー≫≪回避≫",
                "《格擋》《回避》",
                "《阻挡者》《回避》",
            ),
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
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] 1 of your Digimon may change orientation.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分のデジモン1体の表示形式を変更できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］可以變更我方1隻數碼寶貝的表現形式。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以变更我方1只数码宝贝的表示形式。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3, 4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may return all of your opponent's Digimon with the fewest digivolution cards to the bottom of the deck.",
                "【登場時】【進化時】最も進化元枚数の少ない相手のデジモン全てをデッキの下に戻せる。",
                "【登場時】【進化時】可將對方全數進化元卡張數最少的數碼寶貝放回卡組下面 。",
                "【登场时】【进化时】可以将对方所有进化源张数最少的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-3",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] Your opponent's effects can't reduce this unsuspended Digimon's DP, return its stacked cards to the hand or deck, or trash them.",
                "【お互いのターン】アクティブ状態のこのデジモンは相手の効果で、DPをマイナスされず、重ねられているカードは手札/デッキに戻らず、破棄されない。",
                "【雙方回合】活動狀態的此數碼寶貝不會因對方的效果減少DP值、疊放的卡片不會放回手牌/卡組、也不會被廢除。",
                "【双方的回合】活跃状态的此数码宝贝的DP不会因对方效果减少，且重叠的卡牌不会因对方效果放回到手牌/卡组以及被丢弃。",
            ),
        },
    ],
    effects: &[
        ORIENTATION_BOX.at(When::OnPlay),
        ORIENTATION_BOX.at(When::WhenDigivolving),
        ORIENTATION_BOX.at(When::WhenAttacking),
        RETURN_BOX.at(When::OnPlay),
        RETURN_BOX.at(When::WhenDigivolving),
    ],
    properties: &[Property::Blocker, Property::Evade],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| pctx.this_instance().is_some_and(|i| !i.suspended()),
            grants: &[
                Modifier::Immune(Immunity::DpReductionByOpponentEffects),
                Modifier::Immune(Immunity::StackReturnByOpponentEffects),
                Modifier::Immune(Immunity::DigivolutionTrashByEffects),
            ],
        },
    }],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: Some(5),
                count: 1,
                is: |c| query::VEEMON.matches(&c) || query::VEEDRAMON.matches(&c),
            },
            AssemblySlot {
                level: Some(4),
                count: 1,
                is: |c| query::VEEMON.matches(&c) || query::VEEDRAMON.matches(&c),
            },
            AssemblySlot {
                level: Some(3),
                count: 1,
                is: |c| query::VEEMON.matches(&c) || query::VEEDRAMON.matches(&c),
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
        traits: &[TypeTrait::CS],
        ..body("T540-023-SOURCE", "Source", 5)
    };
    static UNDER: CardDef = body("T540-023-UNDER", "Under", 3);
    static ENEMY: CardDef = body("T540-023-ENEMY", "Enemy", 4);
    static VEEMON: CardDef = body("T540-023-VEEMON", "ブイモン", 3);
    static VEEDRAMON: CardDef = body("T540-023-VEEDRAMON", "ブイドラモン", 4);
    static AERO: CardDef = body("T540-023-AERO", "エアロブイドラモン", 5);
    fn victim(ctx: &Ctx) -> Option<Iid> {
        ctx.all_digimons(Filter::any_digimon()).first().cloned()
    }
    static REDUCE: CardDef = CardDef {
        number: "T540-023-REDUCE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(victim(ctx).map_or(Outcome::Nothing, |iid| {
                        Outcome::Sequence(vec![Op::ModifyDp {
                            iid,
                            delta: -1000,
                            duration: Duration::ThisTurn,
                        }])
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TRASH: CardDef = CardDef {
        number: "T540-023-TRASH",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(victim(ctx).map_or(Outcome::Nothing, |iid| {
                        Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                            iid,
                            count: Declared::Fixed(1),
                        }])
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RETURN_UNDER: CardDef = CardDef {
        number: "T540-023-RETURN-UNDER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let ids = ctx.all_digimons(Filter::any_digimon());
                    let cards = ctx.choose_under_slots_prompt(&ids, 1, 1, &RETURN)?;
                    Ok(ops_or_nothing(
                        cards
                            .into_iter()
                            .map(|card| Op::ReturnDigivolutionCardToHand {
                                card,
                                to_deck_bottom: false,
                            })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RETURN_WHOLE: CardDef = CardDef {
        number: "T540-023-RETURN-WHOLE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(victim(ctx).map_or(Outcome::Nothing, |iid| {
                        Outcome::Sequence(vec![Op::ReturnToHand { iid }])
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn real_cs_evolution_changes_orientation_and_returns_all_least_source_ties() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &UNDER, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[1 - seat].battle = vec![
                    Instance::new(20, vec![ENEMY.number.into()]),
                    Instance::new(21, vec![ENEMY.number.into()]),
                    Instance::new(22, vec![UNDER.number.into(), ENEMY.number.into()]),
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
                assert_eq!(engine.committed().players[seat].battle[0].suspended, accept);
                assert_eq!(
                    engine.committed().players[1 - seat].battle.len(),
                    if accept { 1 } else { 3 }
                );
                assert!(
                    engine.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 22)
                );
            }
        }
    }
    #[test]
    fn real_opponent_effects_cannot_reduce_dp_or_move_stacked_cards_only_while_unsuspended() {
        let registry = Registry::new(vec![
            &CARD,
            &UNDER,
            &REDUCE,
            &TRASH,
            &RETURN_UNDER,
            &RETURN_WHOLE,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for suspended in [false, true] {
                    for driver in [&REDUCE, &TRASH, &RETURN_UNDER, &RETURN_WHOLE] {
                        let actor = if opponent { 1 - seat } else { seat };
                        let mut game = setup(actor);
                        game.players[seat].battle = vec![
                            Instance::new(1, vec![UNDER.number.into(), CARD.number.into()])
                                .with_suspended(suspended),
                        ];
                        game.players[actor]
                            .battle
                            .push(Instance::new(9, vec![driver.number.into()]));
                        let mut engine = Engine::new(game, &registry);
                        let step =
                            input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                        finish(&mut engine, &registry, step, true);
                        let protected = opponent && !suspended;
                        let host = engine.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1);
                        if driver.number == RETURN_WHOLE.number {
                            assert!(host.is_none());
                        } else {
                            let host = host.unwrap();
                            if driver.number == REDUCE.number {
                                assert_eq!(
                                    crate::effective_dp(engine.committed(), &registry, 1),
                                    CARD.dp.test_value() - if protected { 0 } else { 1000 }
                                );
                            } else {
                                assert_eq!(host.stack().len(), if protected { 2 } else { 1 });
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn actual_assembly_uses_one_named_member_of_each_printed_level() {
        let registry = Registry::new(vec![&CARD, &VEEMON, &VEEDRAMON, &AERO, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[seat].trash = vec![
                VEEMON.number.into(),
                VEEDRAMON.number.into(),
                AERO.number.into(),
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
            finish(&mut engine, &registry, step, false);
            assert!(engine.committed().players[seat].trash.is_empty());
            assert_eq!(engine.committed().players[seat].battle[0].stack().len(), 4);
        }
    }
    static LETHAL_REDUCE: CardDef = CardDef {
        number: "T540-023-LETHAL-REDUCE",
        card_type: CardType::Tamer,
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|_, _| true),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(-12000)],
            },
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn dp_zero_rule_check_precedes_the_inherited_unsuspend_after_suspending() {
        let inherited = &crate::cards::card_ex13_022::CARD;
        let registry = Registry::new(vec![&CARD, inherited, &LETHAL_REDUCE, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(
                1,
                vec![inherited.number.into(), CARD.number.into()],
            )];
            game.players[1 - seat].battle =
                vec![Instance::new(9, vec![LETHAL_REDUCE.number.into()])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 12000);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert!(engine.committed().players[seat].battle.is_empty());
            assert!(
                engine.committed().players[seat]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number)
            );
        }
    }
    #[test]
    fn printed_keywords_change_actual_battles() {
        crate::state_selection_test_support::printed_keyword_battles(
            &CARD,
            &[Property::Blocker, Property::Evade],
        );
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::OnPlay,
        );
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::WhenAttacking,
        );
    }
}
