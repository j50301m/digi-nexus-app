//! EX13-053 Thundermon / サンダーボールモン — digimon; black; Lv.4; DP 4000; play cost 4.
//! Form: Champion; Attribute: Data; Traits: 突然変異型.
//! Digivolve: [{"colors": ["black", "yellow"], "cost": 2, "level": 3}].
//! effect (en): [On Play] [On Deletion] You may return up to 3 Digimon cards with [Mamemon] in their texts from your trash to the top of the deck. Then, delete 1 of your opponent's Digimon with a play cost of 3 or less. For each one this effect returned, add 1 to this effect's play cost maximum.(Rule) Name: Treated as including [Mamemon].
//! inherited_effect (en): [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! security_effect (en): none
//! effect (ja): 【登場時】【消滅時】自分のトラッシュから、「マメモン」の記述があるデジモンカード3枚までをデッキの上に戻せる。その後、登場コスト3以下の相手のデジモン1体を消滅させる。この効果で戻した1枚ごとに、この効果の登場コスト上限+1。〈ルール〉名称:「マメモン」を含むものとしても扱う。
//! inherited_effect (ja): 【消滅時】相手のデジモン1体を≪退化1≫。
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】【消滅時】從我方廢卡區中，可將至多3張有記載「豆豆獸」的數碼寶貝卡放回卡組上面。之後，消滅對方1隻登場消耗值3以下的數碼寶貝。以此效果每放回1張卡片，此效果的登場消耗值上限+1。〈規則〉名稱:也可視為包含「豆豆獸」的卡片。
//! inherited_effect (zh-Hant): 【消滅時】將對方1隻數碼寶貝《退化1》。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【登场时】【消灭时】可以从我方的废弃区中，将最多3张记述有“豆豆兽”的数码宝贝卡牌放回到卡组最上方。此后，消灭对方1只登场费用不高于3的数码宝贝。通过此效果每放回1张卡牌，此效果的登场费用上限+1。
//! <规则>名称：也视为包含“豆豆兽”。
//! inherited_effect (zh-Hans): 【消灭时】将对方的1只数码宝贝《退化1》。
//! security_effect (zh-Hans): none
//! Q&A: Q7375, Q7376, Q7377.
use crate::card_query::catalog::ex13_053 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_053::*;

fn delete(ctx: &Ctx, returned: usize) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(3 + returned as i32),
            false,
            &DELETE,
        )?
        .into_iter()
        .map(|iid| Op::Delete { iid })
        .collect(),
    ))
}
fn recycle_then_delete(ctx: &Ctx) -> RunResult {
    let candidates = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry
                .get(id)
                .is_some_and(|c| c.is_digimon_card() && query::MAME.matches(&c))
        })
        .map(|(i, id)| (i, id.clone()))
        .collect::<Vec<_>>();
    let selected = ctx.pick_from_cards_zoned_prompt(
        candidates.iter().map(|(_, id)| id.clone()).collect(),
        vec![CardZone::Trash; candidates.len()],
        0,
        3,
        &RETURN,
    )?;
    let indices = selected
        .into_iter()
        .filter_map(|i| candidates.get(i).map(|(index, _)| *index))
        .collect::<Vec<_>>();
    if indices.is_empty() {
        return delete(ctx, 0);
    }
    Ok(Outcome::then_sequence(
        vec![Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
            order: PlacementOrder::Choose,
            selections: vec![(ctx.controller, indices)],
            bottom: false,
        })],
        |ctx, applied| delete(ctx, applied.returned_cards(0).len()),
    ))
}
static RECYCLE: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| recycle_then_delete(ctx),
};
fn dedigivolve(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEGI)?
            .into_iter()
            .map(|iid| Op::DeDigivolve { iid, max: 1 })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-053",
    name: "サンダーボールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MUTANT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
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
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] You may return up to 3 Digimon cards with [Mamemon] in their texts from your trash to the top of the deck. Then, delete 1 of your opponent's Digimon with a play cost of 3 or less. For each one this effect returned, add 1 to this effect's play cost maximum.",
                "【登場時】【消滅時】自分のトラッシュから、「マメモン」の記述があるデジモンカード3枚までをデッキの上に戻せる。その後、登場コスト3以下の相手のデジモン1体を消滅させる。この効果で戻した1枚ごとに、この効果の登場コスト上限+1。",
                "【登場時】【消滅時】從我方廢卡區中，可將至多3張有記載「豆豆獸」的數碼寶貝卡放回卡組上面。之後，消滅對方1隻登場消耗值3以下的數碼寶貝。以此效果每放回1張卡片，此效果的登場消耗值上限+1。",
                "【登场时】【消灭时】可以从我方的废弃区中，将最多3张记述有“豆豆兽”的数码宝贝卡牌放回到卡组最上方。此后，消灭对方1只登场费用不高于3的数码宝贝。通过此效果每放回1张卡牌，此效果的登场费用上限+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【消滅時】相手のデジモン1体を≪退化1≫。",
                "【消滅時】將對方1隻數碼寶貝《退化1》。",
                "【消灭时】将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        RECYCLE.at(When::OnPlay),
        RECYCLE.at(When::OnDeletion),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve(ctx),
            },
        ),
    ],
    also_having: &["マメモン"],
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

    static MAME: CardDef = CardDef {
        ..body("T541-053-MAME", "マメモン", 4)
    };
    static MAME_TAMER: CardDef = CardDef {
        number: "T541-053-MAME-TAMER",
        name: "マメモン",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static TARGET3: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..body("T541-053-COST3", "Cost3", 5)
    };
    static TARGET4: CardDef = CardDef {
        play_cost: CardNumber::new(4),
        ..body("T541-053-COST4", "Cost4", 5)
    };
    static TARGET6: CardDef = CardDef {
        play_cost: CardNumber::new(6),
        ..body("T541-053-COST6", "Cost6", 5)
    };
    static TARGET7: CardDef = CardDef {
        play_cost: CardNumber::new(7),
        ..body("T541-053-COST7", "Cost7", 5)
    };
    static COSTLESS: CardDef = CardDef {
        ..body("T541-053-COSTLESS", "No cost", 5)
    };
    static DELETE_OWN: CardDef = CardDef {
        number: "T541-053-DELETE",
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
    fn resolve_return_count<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        count: usize,
        source_in_trash: bool,
    ) {
        let mut picked = false;
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = engine.decision().unwrap();
            let a = if d.prompt.label.as_ref() == Some(RETURN.text()) {
                let DecisionKind::ChooseCards {
                    options, min, max, ..
                } = d.kind.selection_kind()
                else {
                    panic!("trash return cards expected")
                };
                assert_eq!((*min, *max), (0, 3));
                assert_eq!(options.len(), 3 + usize::from(source_in_trash));
                assert!(!options.iter().any(|id| id == MAME_TAMER.number));
                assert!(!options.iter().any(|id| id == FILL.number));
                let mut indices = (0..options.len()).collect::<Vec<_>>();
                if source_in_trash {
                    let pos = indices
                        .iter()
                        .position(|i| options[*i] == CARD.number)
                        .unwrap();
                    indices.swap(0, pos);
                }
                indices.truncate(count);
                picked = true;
                Answer::Indices(indices)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(options.len() as i32)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = d.kind.selection_kind()
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&order, &order).unwrap())
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(engine, registry, a);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
        assert!(picked);
    }
    #[test]
    fn real_play_or_deletion_returns_zero_to_three_digimon_then_uses_the_actual_cost_cap_including_itself()
     {
        let registry = Registry::new(vec![
            &CARD,
            &MAME,
            &MAME_TAMER,
            &TARGET3,
            &TARGET4,
            &TARGET6,
            &TARGET7,
            &COSTLESS,
            &DELETE_OWN,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for deletion in [false, true] {
                for count in 0..=3 {
                    for (target, cost) in [
                        (&TARGET3, Some(3)),
                        (&TARGET4, Some(4)),
                        (&TARGET6, Some(6)),
                        (&TARGET7, Some(7)),
                        (&COSTLESS, None),
                    ] {
                        let mut game = setup(seat);
                        game.players[seat].trash = vec![MAME.number.into(); 3];
                        game.players[seat]
                            .trash
                            .extend([MAME_TAMER.number.into(), FILL.number.into()]);
                        game.players[1 - seat].trash = vec![MAME.number.into()];
                        game.players[1 - seat].battle =
                            vec![Instance::new(20, vec![target.number.into()])];
                        let action = if deletion {
                            game.players[seat].battle = vec![
                                Instance::new(1, vec![CARD.number.into()]),
                                Instance::new(9, vec![DELETE_OWN.number.into()]),
                            ];
                            Action::ActivateMain { iid: 9 }
                        } else {
                            game.players[seat].hand = vec![CARD.number.into()];
                            Action::PlayFromHand {
                                player: seat,
                                idx: 0,
                            }
                        };
                        let mut engine = Engine::new(game, &registry);
                        let step = input(&mut engine, &registry, Ok(action));
                        resolve_return_count(&mut engine, &registry, step, count, deletion);
                        let cap = 3 + count as i32;
                        assert_eq!(
                            engine.committed().players[1 - seat].battle.is_empty(),
                            cost.is_some_and(|cost| cost <= cap),
                            "seat{seat} deletion{deletion} returned{count} target{}",
                            target.number
                        );
                        assert_eq!(engine.committed().players[seat].deck.len(), 24 + count);
                        assert_eq!(
                            engine.committed().players[1 - seat]
                                .trash
                                .iter()
                                .filter(|id| id.as_str() == MAME.number)
                                .count(),
                            1
                        );
                        if deletion {
                            assert_eq!(
                                engine.committed().players[seat]
                                    .trash
                                    .iter()
                                    .any(|id| id.as_str() == CARD.number),
                                count == 0
                            );
                            assert_eq!(
                                engine.committed().players[seat]
                                    .deck
                                    .iter()
                                    .any(|id| id.as_str() == CARD.number),
                                count > 0
                            );
                        }
                    }
                }
            }
        }
    }
    static HOST: CardDef = CardDef {
        ..body("T541-053-HOST", "Host", 6)
    };
    static UNDER: CardDef = CardDef {
        ..body("T541-053-UNDER", "Under", 3)
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(10000),
        ..body("T541-053-ENEMY", "Enemy", 5)
    };
    #[test]
    fn inherited_deletion_dedigivolves_after_a_real_lost_battle() {
        let registry = Registry::new(vec![&CARD, &HOST, &UNDER, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                let mut game = setup(1 - seat);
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
                game.players[1 - seat].battle = vec![Instance::new(
                    20,
                    vec![UNDER.number.into(), ENEMY.number.into()],
                )];
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Digimon(1),
                    }),
                );
                finish(&mut engine, &registry, step, true);
                assert_eq!(
                    engine.committed().players[1 - seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(if inherited {
                        UNDER.number
                    } else {
                        ENEMY.number
                    })
                );
            }
        }
    }
    #[test]
    fn q7377_name_rule_grants_contains_only() {
        let live = crate::LiveCard::loose(&CARD);
        assert!(crate::NameRef::test_contains("マメモン").matches(&live));
        assert!(!crate::NameRef::test_exact("マメモン").matches(&live));
        assert!(query::MAME.matches(&live));
    }
}
