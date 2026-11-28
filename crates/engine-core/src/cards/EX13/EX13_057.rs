//! EX13-057 Grademon / グレイドモン — digimon; black / yellow; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Vaccine; Traits: 戦士型 / X抗体 / クロニクル.
//! Digivolve: [{"colors": ["black", "yellow"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Raptordramon]/Lv.4 w/[Chronicle] trait: Cost 3
//! [On Play] [When Digivolving] Until your opponent's turn ends, 1 of your [X Antibody] or [Chronicle] trait Digimon gains ＜Reboot＞ and ＜Blocker＞. If during an attack, it also isn't affected by their Digimon effects and gets +5000 DP.[End of Attack] [Once Per Turn] This Digimon may digivolve into a Digimon card with the [Chronicle] trait in the hand or trash.
//! inherited_effect (en): [All Turns] [Once Per Turn] When any of your [Chronicle] trait Digimon would leave the battle area, by trashing your top security card, they don't leave.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ラプタードラモン」/特徴「クロニクル」を持つLv.4:コスト3
//! 【登場時】【進化時】相手のターン終了まで、特徴「X抗体」/「クロニクル」を持つ自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得る。アタック中なら、加えて相手のデジモンの効果を受けず、DP+5000。【アタック終了時】[ターン1回]このデジモンを手札/トラッシュの特徴「クロニクル」を持つデジモンカードに進化できる。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]特徴「クロニクル」を持つ自分のデジモンがバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「猛禽龍獸」/擁有「編年史」特徵Lv.4:消耗值3【登場時】【進化時】在對方回合結束前，我方1隻擁有「X抗體」/「編年史」特徵的數碼寶貝獲得《再起動》和《格擋》。若在攻擊中，再加不受對方數碼寶貝的效果影響、DP值+5000。【攻擊結束時】［每回合1次］此數碼寶貝可以進化成手牌/廢卡區中擁有「編年史」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］我方擁有「編年史」特徵的數碼寶貝即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“猛禽龙兽”/拥有“Chronicle”特征的Lv.4：费用3
//! 【登场时】【进化时】直到对方的回合结束为止，我方1只拥有“X抗体”/“Chronicle”特征的数码宝贝获得《重启》和《阻挡者》效果。若在攻击中，则其追加获得不受到对方数码宝贝的效果影响，且其DP+5000。
//! 【攻击结束时】[每回合1次]可以将此数码宝贝进化成手牌/废弃区中拥有“Chronicle”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当我方拥有“Chronicle”特征的数码宝贝将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7380, Q7381, Q7382, Q7383, Q7384, Q7385, Q7386, Q7387, Q7388.
use crate::card_query::catalog::ex13_057 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_057::*;
fn evolve(ctx: &ActivationCtx) -> RunResult {
    common::digivolve_self_hand_or_trash_with_trait(
        ctx,
        &query::EVOLVE_CHRONICLE,
        &crate::effect_evolution::catalog::ex13_057::RESPECT,
        &EVOLVE_GATE,
        &EVOLVE,
    )
}

fn grant(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::your_digimon().any_traits(const { &[&query::X, &query::MAIN_CHRONICLE] }),
        false,
        &TARGET,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    let mut ops = vec![
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::Reboot,
            duration: duration.clone(),
        },
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::Blocker,
            duration: duration.clone(),
        },
    ];
    if ctx.game.current_attack().is_some() {
        ops.push(Op::GrantImmunity {
            targets: vec![iid.clone()],
            immunity: Immunity::OpponentDigimonEffects,
            duration: duration.clone(),
        });
        ops.push(Op::ModifyDp {
            iid,
            delta: 5000,
            duration,
        });
    }
    Ok(Outcome::Sequence(ops))
}
static GRANT: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| grant(ctx),
};
static LEAVERS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets = members
            .iter()
            .filter(|m| {
                m.facts.as_ref().is_some_and(|f| {
                    f.owner == ctx.controller
                        && f.is_digimon
                        && f.matches_trait(&query::GUARD_CHRONICLE)
                })
            })
            .map(|m| m.iid.clone())
            .collect::<Vec<_>>();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT: EffectStage = LEAVERS.stage();

pub static CARD: CardDef = CardDef {
    number: "EX13-057",
    name: "グレイドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::WARRIOR,
        TypeTrait::X_ANTIBODY,
        TypeTrait::CHRONICLE,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ラプタードラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            traits: &["クロニクル"],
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
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until your opponent's turn ends, 1 of your [X Antibody] or [Chronicle] trait Digimon gains ＜Reboot＞ and ＜Blocker＞. If during an attack, it also isn't affected by their Digimon effects and gets +5000 DP.",
                "【登場時】【進化時】相手のターン終了まで、特徴「X抗体」/「クロニクル」を持つ自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得る。アタック中なら、加えて相手のデジモンの効果を受けず、DP+5000。",
                "【登場時】【進化時】在對方回合結束前，我方1隻擁有「X抗體」/「編年史」特徵的數碼寶貝獲得《再起動》和《格擋》。若在攻擊中，再加不受對方數碼寶貝的效果影響、DP值+5000。",
                "【登场时】【进化时】直到对方的回合结束为止，我方1只拥有“X抗体”/“Chronicle”特征的数码宝贝获得《重启》和《阻挡者》效果。若在攻击中，则其追加获得不受到对方数码宝贝的效果影响，且其DP+5000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターン1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] This Digimon may digivolve into a Digimon card with the [Chronicle] trait in the hand or trash.",
                "【アタック終了時】[ターン1回]このデジモンを手札/トラッシュの特徴「クロニクル」を持つデジモンカードに進化できる。",
                "【攻擊結束時】［每回合1次］此數碼寶貝可以進化成手牌/廢卡區中擁有「編年史」特徵的數碼寶貝卡。",
                "【攻击结束时】[每回合1次]可以将此数码宝贝进化成手牌/废弃区中拥有“Chronicle”特征的数码宝贝卡牌。",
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
                "[All Turns] [Once Per Turn] When any of your [Chronicle] trait Digimon would leave the battle area, by trashing your top security card, they don't leave.",
                "【お互いのターン】[ターン1回]特徴「クロニクル」を持つ自分のデジモンがバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］我方擁有「編年史」特徵的數碼寶貝即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“Chronicle”特征的数码宝贝将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        GRANT.at(When::OnPlay),
        GRANT.at(When::WhenDigivolving),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: evolve,
            },
        ),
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

    fn route<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        wanted: &[&str],
        trash: bool,
        target: Option<crate::Iid>,
    ) {
        let mut index = 0;
        for _ in 0..96 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = engine.decision().unwrap();
            let k = d.kind.selection_kind();
            assert!(
                !(wanted.is_empty()
                    && d.prompt
                        .effect_ref
                        .as_ref()
                        .is_some_and(|effect| effect.card == CARD.number && effect.id == "main-2")),
                "an unavailable evolution must not ask an empty question"
            );
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseReaction { options } = k {
                Answer::Number(options.len() as i32)
            } else if let DecisionKind::ChoosePendingEffect { options } = k {
                Answer::Number(options.len() as i32)
            } else if matches!(k, DecisionKind::YesNo | DecisionKind::Confirm) {
                Answer::Bool(true)
            } else if let DecisionKind::ChooseCards { options, zones, .. } = k {
                if let Some(next) = wanted.get(index) {
                    if let Some(pos) = options
                        .iter()
                        .enumerate()
                        .find_map(|(i, c)| {
                            (c == next && (!trash || zones.get(i) == Some(&CardZone::Trash)))
                                .then_some(i)
                        })
                        .or_else(|| options.iter().position(|c| c == next))
                    {
                        index += 1;
                        Answer::Indices(vec![pos])
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    }
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                }
            } else if let DecisionKind::ChooseDigimon { options, .. } = k {
                if let Some(iid) = target.filter(|i| options.contains(i)) {
                    Answer::Iids(vec![iid])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                }
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            let choice = if matches!(d.kind, DecisionKind::Optional { .. })
                && !matches!(choice, Answer::Optional(_))
            {
                Answer::Optional(Some(Box::new(choice)))
            } else {
                choice
            };
            step = answer(engine, registry, choice);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
        assert_eq!(
            index,
            wanted.len(),
            "requested evolution choices must actually be presented"
        );
    }

    const NEXT: CardDef = CardDef {
        colors: &[Color::Black],
        traits: &[TypeTrait::CHRONICLE],
        digivolve: &[DigivolveReq {
            level: Some(5),
            colors: &[Color::Black],
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T541-057-NEXT", "Next", 6)
    };
    #[test]
    fn end_of_attack_evolution_uses_hand_or_trash_and_pays_the_printed_cost() {
        let registry = Registry::new(vec![&CARD, &NEXT, &FILL, &SEC]);
        for seat in 0..2 {
            for trash in [false, true] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                if trash {
                    game.players[seat].trash = vec![NEXT.number.into()]
                } else {
                    game.players[seat].hand = vec![NEXT.number.into()]
                };
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                route(&mut engine, &registry, step, &[NEXT.number], trash, None);
                assert_eq!(
                    engine.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(NEXT.number)
                );
                assert_eq!(crate::memory_from(engine.committed(), seat), 7);
            }
        }
    }
    static CHRONICLE: CardDef = CardDef {
        traits: &[TypeTrait::CHRONICLE],
        ..body("T541-057-CHRONICLE", "Chronicle", 5)
    };
    static HOST: CardDef = CardDef {
        ..body("T541-057-HOST", "Host", 6)
    };
    static WRONG: CardDef = CardDef {
        ..body("T541-057-WRONG", "Other", 5)
    };
    static RETURN: CardDef = CardDef {
        number: "T541-057-RETURN",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Simultaneous(
                        Simultaneous::ReturnToHand {
                            targets: ctx
                                .all_digimons(Filter::any_digimon().min_level(5).max_level(5)),
                        },
                    )]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn q7388_one_paid_security_protects_all_qualifying_leavers_including_own_effects_but_only_once()
    {
        let registry = Registry::new(vec![&CARD, &CHRONICLE, &HOST, &WRONG, &RETURN, &FILL, &SEC]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for security in [false, true] {
                    for qualifies in [false, true] {
                        for accept in [false, true] {
                            let actor = if opponent { 1 - seat } else { seat };
                            let mut game = setup(actor);
                            if !security {
                                game.players[seat].security.clear();
                            }
                            game.players[seat].battle = vec![
                                Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                                Instance::new(
                                    2,
                                    vec![
                                        if qualifies {
                                            CHRONICLE.number
                                        } else {
                                            WRONG.number
                                        }
                                        .into(),
                                    ],
                                ),
                                Instance::new(
                                    3,
                                    vec![
                                        if qualifies {
                                            CHRONICLE.number
                                        } else {
                                            WRONG.number
                                        }
                                        .into(),
                                    ],
                                ),
                                Instance::new(4, vec![WRONG.number.into()]),
                            ];
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![RETURN.number.into()]));
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            let kept = security && qualifies && accept;
                            for iid in [2, 3] {
                                assert_eq!(
                                    engine.committed().players[seat]
                                        .battle
                                        .iter()
                                        .any(|i| i.iid == iid),
                                    kept
                                );
                            }
                            assert!(
                                !engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 4)
                            );
                            let remaining = if security { 5 - usize::from(kept) } else { 0 };
                            assert_eq!(engine.committed().players[seat].security.len(), remaining);
                            if kept {
                                let step = input(
                                    &mut engine,
                                    &registry,
                                    Ok(Action::ActivateMain { iid: 9 }),
                                );
                                finish(&mut engine, &registry, step, true);
                                assert!(
                                    engine.committed().players[seat]
                                        .battle
                                        .iter()
                                        .all(|i| i.iid != 2 && i.iid != 3)
                                );
                                assert_eq!(
                                    engine.committed().players[seat].security.len(),
                                    remaining
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    static SMALL: CardDef = CardDef {
        traits: &[TypeTrait::CHRONICLE],
        ..body("T541-057-SMALL", "Small", 3)
    };
    const DAMAGE_TAMER: CardDef = CardDef {
        number: "T541-057-DAMAGE-TAMER",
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
                        ctx.all_digimons(Filter::opponent_digimon().max_level(3))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::ModifyDp {
                                iid,
                                delta: -6000,
                                duration: Duration::ThisTurn,
                            })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DAMAGE_DIGIMON: CardDef = CardDef {
        number: "T541-057-DAMAGE-DIGIMON",
        card_type: CardType::Digimon,
        level: CardNumber::new(6),
        dp: CardNumber::new(3000),
        ..DAMAGE_TAMER
    };
    #[test]
    fn real_play_or_attack_evolution_grants_the_chosen_other_target_and_only_attack_grants_digimon_immunity()
     {
        let raptor = &crate::cards::card_ex13_055::CARD;
        let registry = Registry::new(vec![
            &CARD,
            raptor,
            &SMALL,
            &DAMAGE_TAMER,
            &DAMAGE_DIGIMON,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for attack in [false, true] {
                for digimon in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].hand = vec![CARD.number.into()];
                    game.players[seat].battle = vec![Instance::new(2, vec![SMALL.number.into()])];
                    game.players[1 - seat].battle = vec![Instance::new(
                        20,
                        vec![
                            if digimon {
                                DAMAGE_DIGIMON.number
                            } else {
                                DAMAGE_TAMER.number
                            }
                            .into(),
                        ],
                    )];
                    let action = if attack {
                        game.players[seat]
                            .battle
                            .insert(0, Instance::new(1, vec![raptor.number.into()]));
                        Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player,
                        }
                    } else {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let mut engine = Engine::new(game, &registry);
                    let step = input(&mut engine, &registry, Ok(action));
                    let wanted = if attack { vec![CARD.number] } else { vec![] };
                    route(&mut engine, &registry, step, &wanted, false, Some(2));
                    assert!(crate::has_keyword(
                        engine.committed(),
                        &registry,
                        2,
                        Property::Reboot
                    ));
                    assert!(crate::has_keyword(
                        engine.committed(),
                        &registry,
                        2,
                        Property::Blocker
                    ));
                    assert_eq!(
                        crate::effective_dp(engine.committed(), &registry, 2),
                        if attack { 8000 } else { 3000 }
                    );
                    let step = input(&mut engine, &registry, Ok(Action::Pass));
                    finish(&mut engine, &registry, step, false);
                    let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 20 }));
                    finish(&mut engine, &registry, step, true);
                    let live = engine.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2);
                    assert_eq!(live, attack);
                    if attack {
                        assert_eq!(
                            crate::effective_dp(engine.committed(), &registry, 2),
                            if digimon { 8000 } else { 2000 }
                        );
                        let step = input(&mut engine, &registry, Ok(Action::Pass));
                        finish(&mut engine, &registry, step, false);
                        assert_eq!(crate::effective_dp(engine.committed(), &registry, 2), 3000);
                        assert!(!crate::has_keyword(
                            engine.committed(),
                            &registry,
                            2,
                            Property::Blocker
                        ));
                        assert!(!crate::has_keyword(
                            engine.committed(),
                            &registry,
                            2,
                            Property::Reboot
                        ));
                    }
                }
            }
        }
    }
    static BREED: CardDef = CardDef {
        colors: &[Color::Black],
        traits: &[TypeTrait::CHRONICLE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..body("T541-057-BREED", "Breed", 3)
    };
    #[test]
    fn q7378_and_q7387_real_raptor_to_grademon_then_end_attack_alphamon_keeps_attack_context_for_breeding()
     {
        let raptor = &crate::cards::card_ex13_055::CARD;
        let alpha = &crate::cards::card_bt20_056::CARD;
        let egg = &crate::cards::card_bt16_005::CARD;
        let registry = Registry::new(vec![&CARD, raptor, alpha, egg, &BREED, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(1, vec![raptor.number.into()])];
            game.players[seat].breeding = vec![Instance::new(3, vec![egg.number.into()])];
            game.players[seat].hand = vec![CARD.number.into()];
            game.players[seat].trash = vec![alpha.number.into(), BREED.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            route(
                &mut engine,
                &registry,
                step,
                &[CARD.number, alpha.number, BREED.number],
                false,
                None,
            );
            assert_eq!(
                engine.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(alpha.number)
            );
            assert_eq!(
                engine.committed().players[seat].breeding[0]
                    .stack_top()
                    .map(String::as_str),
                Some(BREED.number)
            );
            assert_eq!(engine.committed().players[seat].security.len(), 6);
        }
    }
}
