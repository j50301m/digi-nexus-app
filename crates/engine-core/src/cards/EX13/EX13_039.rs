//! EX13-039 Coredramon / コアドラモン — digimon; green / red; Lv.4; DP 5000; play cost 5.
//! Form: Champion; Attribute: Virus; Traits: 竜型.
//! Digivolve: [{"colors": ["green", "red"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Dracomon] in name: Cost 2
//! [On Play] [When Digivolving] You may return 1 non-Digi-Egg card with [Dracomon] or [Examon] in its text from your trash to the hand.[Your Turn] When any of your other Digimon with [Dracomon] or [Examon] in their texts are played, this Digimon may digivolve into a Digimon card with [Examon] in its text in the hand with the cost reduced by 2.
//! inherited_effect (en): [Your Turn] This Digimon gets +2000 DP.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕名称に「ドラコモン」を含むLv.3:コスト2
//! 【登場時】【進化時】自分のトラッシュから、デジタマカード以外の「ドラコモン」/「エグザモン」の記述があるカード1枚を手札に戻せる。【自分のターン】「ドラコモン」/「エグザモン」の記述がある他の自分のデジモンが登場したとき、このデジモンを手札の「エグザモン」の記述があるデジモンカードに支払うコスト-2で進化できる。
//! inherited_effect (ja): 【自分のターン】このデジモンをDP+2000。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕名稱包含「天龍獸」Lv.3:消耗值2【登場時】【進化時】從我方廢卡區中，可將1張數碼蛋卡以外有記載「天龍獸」/「艾克薩獸」的卡片放回手牌。【我方回合】我方其他有記載「天龍獸」/「艾克薩獸」的數碼寶貝登場時，此數碼寶貝可以耗費消耗值-2進化成手牌中有記載「艾克薩獸」的數碼寶貝卡。
//! inherited_effect (zh-Hant): 【我方回合】此數碼寶貝的DP值+2000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕名称中包含“龙仔兽”的Lv.3：费用2
//! 【登场时】【进化时】可以从我方的废弃区中，将1张数码蛋卡牌以外的记述有“龙仔兽”/“艾可萨兽”的卡牌放回到手牌中。
//! 【我方的回合】当我方其它记述有“龙仔兽”/“艾可萨兽”的数码宝贝登场时，可以将此数码宝贝以需支付的费用-2进化成手牌中记述有“艾可萨兽”的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 【我方的回合】此数码宝贝的DP+2000。
//! security_effect (zh-Hans): none
//! Q&A: Q7332, Q7333, Q7334.
use crate::card_query::catalog::ex13_039 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_039::*;
fn recover(ctx: &ActivationCtx) -> RunResult {
    let candidates = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry
                .get(id)
                .is_some_and(|c| !c.is_digi_egg_card() && query::DRAGON.matches(&c))
        })
        .map(|(i, id)| (i, id.clone()))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN, |ctx| {
        let chosen = ctx.pick_from_cards_zoned_prompt(
            candidates.iter().map(|(_, id)| id.clone()).collect(),
            vec![CardZone::Trash; candidates.len()],
            1,
            1,
            &RETURN,
        )?;
        Ok(chosen.first().and_then(|i| candidates.get(*i)).map_or(
            Outcome::Nothing,
            |(index, _)| {
                Outcome::Sequence(vec![Op::MoveToHand {
                    player: ctx.controller,
                    zone: CardZone::Trash,
                    indices: vec![*index],
                }])
            },
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static RECOVER: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: recover,
};
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::ex13_039::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 2 };
    let candidates = ctx
        .effect_digivolve_candidates(
            &target,
            CardZone::Hand,
            &mode,
            LineScope::StandardActionRoutes,
            None,
            &|card| card.is_digimon_card() && (query::EXAMON.matches(&card)),
        )
        .into_iter()
        .filter(|index| ctx.printed_hand_digivolution_payment_allows(&target, *index, &payment))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let cards = candidates
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(hand_index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
            .first()
            .and_then(|i| candidates.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        let ops = vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target,
            hand_index,
            payment,
            requirements: mode,
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }];
        Ok(Outcome::Sequence(ops))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-039",
    name: "コアドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
            name: Some("ドラコモン"),
            cost: 2,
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
                "[On Play] [When Digivolving] You may return 1 non-Digi-Egg card with [Dracomon] or [Examon] in its text from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、デジタマカード以外の「ドラコモン」/「エグザモン」の記述があるカード1枚を手札に戻せる。",
                "【登場時】【進化時】從我方廢卡區中，可將1張數碼蛋卡以外有記載「天龍獸」/「艾克薩獸」的卡片放回手牌。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张数码蛋卡牌以外的记述有“龙仔兽”/“艾可萨兽”的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your other Digimon with [Dracomon] or [Examon] in their texts are played, this Digimon may digivolve into a Digimon card with [Examon] in its text in the hand with the cost reduced by 2.",
                "【自分のターン】「ドラコモン」/「エグザモン」の記述がある他の自分のデジモンが登場したとき、このデジモンを手札の「エグザモン」の記述があるデジモンカードに支払うコスト-2で進化できる。",
                "【我方回合】我方其他有記載「天龍獸」/「艾克薩獸」的數碼寶貝登場時，此數碼寶貝可以耗費消耗值-2進化成手牌中有記載「艾克薩獸」的數碼寶貝卡。",
                "【我方的回合】当我方其它记述有“龙仔兽”/“艾可萨兽”的数码宝贝登场时，可以将此数码宝贝以需支付的费用-2进化成手牌中记述有“艾可萨兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gets +2000 DP.",
                "【自分のターン】このデジモンをDP+2000。",
                "【我方回合】此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[
        RECOVER.at(When::OnPlay),
        RECOVER.at(When::WhenDigivolving),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event.digimon_plays().any(|p| {
                        p.player == ctx.controller
                            && Some(&p.iid) != ctx.self_iid.as_ref()
                            && p.facts
                                .as_ref()
                                .is_some_and(|d| query::PLAYED.matches_event(d))
                    })
                })),
                run: evolve,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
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
        ..body("T541-039-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-039-SEC",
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
        ..body("T541-039-SOURCE", "ドラコモン", 3)
    };
    static MATCH: CardDef = CardDef {
        play_cost: CardNumber::new(1),
        ..body("T541-039-MATCH", "エグザモン", 3)
    };
    static WRONG: CardDef = CardDef {
        play_cost: CardNumber::new(1),
        ..body("T541-039-WRONG", "Other", 3)
    };
    static INTO: CardDef = CardDef {
        colors: &[Color::Green],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T541-039-INTO", "エグザモン", 5)
    };
    static EGG: CardDef = CardDef {
        number: "T541-039-EGG",
        name: "エグザモン",
        card_type: CardType::DigiEgg,
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    #[test]
    fn real_play_or_evolution_returns_only_a_matching_non_egg_and_can_decline() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &MATCH, &WRONG, &EGG, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for target in [&MATCH, &WRONG, &EGG] {
                    for accept in [false, true] {
                        let mut game = setup(seat);
                        game.players[seat].hand = vec![CARD.number.into()];
                        game.players[seat].trash = vec![target.number.into()];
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
                        let returned = accept && target.number == MATCH.number;
                        assert_eq!(engine.committed().players[seat].trash.is_empty(), returned);
                        assert_eq!(
                            engine.committed().players[seat].hand.len(),
                            usize::from(evolve) + usize::from(returned)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn an_actual_other_text_digimon_play_evolves_only_its_owners_turn_host_at_minus_two() {
        let registry = Registry::new(vec![&CARD, &MATCH, &WRONG, &INTO, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for matching in [false, true] {
                    for accept in [false, true] {
                        let actor = if own_turn { seat } else { 1 - seat };
                        let mut game = setup(actor);
                        game.players[seat].battle =
                            vec![Instance::new(1, vec![CARD.number.into()])];
                        game.players[seat].hand = vec![INTO.number.into()];
                        game.players[actor]
                            .hand
                            .push(if matching { MATCH.number } else { WRONG.number }.into());
                        let idx = game.players[actor].hand.len() - 1;
                        let mut engine = Engine::new(game, &registry);
                        let step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::PlayFromHand { player: actor, idx }),
                        );
                        finish(&mut engine, &registry, step, accept);
                        let evolved = own_turn && matching && accept;
                        assert_eq!(
                            engine.committed().players[seat].battle[0]
                                .stack_top()
                                .is_some_and(|c| c == INTO.number),
                            evolved
                        );
                        assert_eq!(
                            engine.committed().memory,
                            (9 - i32::from(evolved)) * if actor == 0 { 1 } else { -1 }
                        );
                    }
                }
            }
        }
    }
    static HOST: CardDef = CardDef {
        colors: &[Color::Green],
        ..body("T541-039-HOST", "Host", 5)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(4000),
        ..body("T541-039-ENEMY", "Enemy", 4)
    };
    #[test]
    fn the_inherited_two_thousand_changes_actual_battle_only_on_the_owners_turn() {
        let registry = Registry::new(vec![&CARD, &HOST, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for inherited in [false, true] {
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
                        .with_suspended(!own_turn),
                    ];
                    game.players[1 - seat].battle =
                        vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(own_turn)];
                    let mut engine = Engine::new(game, &registry);
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Attack {
                            attacker: if own_turn { 1 } else { 20 },
                            target: crate::AttackTargetData::Digimon(if own_turn { 20 } else { 1 }),
                        }),
                    );
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(
                        !engine.committed().players[seat].battle.is_empty(),
                        own_turn && inherited
                    );
                    assert_eq!(
                        !engine.committed().players[1 - seat].battle.is_empty(),
                        !(own_turn && inherited)
                    );
                }
            }
        }
    }
}
