//! EX13-059 BigMamemon / ビッグマメモン — digimon; black; Lv.5; DP 8000; play cost 8.
//! Form: Ultimate; Attribute: Data; Traits: 突然変異型.
//! Digivolve: [{"colors": ["black"], "cost": 3, "level": 4}].
//! effect (en): [When Digivolving] [On Deletion] Reveal the top 3 cards of your deck. You may play 1 play cost 7 or lower Digimon card with [Mamemon] in its name or the [Mutant] trait among them without paying the cost. Trash the rest.[End of Your Turn] [Once Per Turn] By deleting 1 of your Digimon with [Mamemon] in its name, delete 1 of your opponent's Digimon with the lowest play cost.
//! inherited_effect (en): [End of Your Turn] [Once Per Turn] By deleting 1 of your Digimon with [Mamemon] in its name, delete all of your opponent's Digimon with the lowest play cost.
//! security_effect (en): none
//! effect (ja): 【進化時】【消滅時】自分のデッキの上から3枚オープンする。その中の登場コスト7以下の、名称に「マメモン」を含むか特徴「突然変異型」を持つデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。【自分のターン終了時】[ターン1回]名称に「マメモン」を含む自分のデジモン1体を消滅させることで、最も登場コストの低い相手のデジモン1体を消滅させる。
//! inherited_effect (ja): 【自分のターン終了時】[ターン1回]名称に「マメモン」を含む自分のデジモン1体を消滅させることで、最も登場コストの低い相手のデジモン全てを消滅させる。
//! security_effect (ja): none
//! effect (zh-Hant): 【進化時】【消滅時】從我方卡組最上面翻開3張卡片。其中1張登場消耗值7以下、名稱包含「豆豆獸」或擁有「突然變異型」特徵的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。【我方回合結束時】［每回合1次］消滅我方1隻名稱包含「豆豆獸」的數碼寶貝，消滅對方1隻登場消耗值最低的數碼寶貝。
//! inherited_effect (zh-Hant): 【我方回合結束時】［每回合1次］消滅我方1隻名稱包含「豆豆獸」的數碼寶貝，並消滅對方全數登場消耗值最低的數碼寶貝。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【进化时】【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张登场费用不高于7，且名称中包含“豆豆兽”或拥有“突然变异型”特征的数码宝贝卡牌。剩余的卡牌丢弃。
//! 【我方的回合结束时】[每回合1次]可消灭我方1只名称中包含“豆豆兽”的数码宝贝，并消灭对方1只登场费用最低的数码宝贝。
//! inherited_effect (zh-Hans): 【我方的回合结束时】[每回合1次]可消灭我方1只名称中包含“豆豆兽”的数码宝贝，并消灭对方所有登场费用最低的数码宝贝。
//! security_effect (zh-Hans): none
//! Q&A: Q7390, Q7391.
use crate::card_query::catalog::ex13_059 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_059::*;

fn reveal_candidate(c: &RevealedCard) -> bool {
    c.is_digimon_card()
        && c.is_play_cost_at_most(7)
        && (c.matches_name(&query::REVEAL_NAME) || query::MUTANT.matches(c))
}
fn reveal(ctx: &Ctx) -> RunResult {
    common::reveal_then_play_one(
        ctx,
        3,
        common::RevealRest::Trash,
        false,
        reveal_candidate,
        |_| Ok(Outcome::Nothing),
    )
}
static REVEAL: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| reveal(ctx),
};
fn lowest(ctx: &Ctx) -> Vec<Iid> {
    common::extreme_play_cost_iids(
        ctx,
        ctx.all_digimons(Filter::opponent_digimon()),
        common::Extreme::Lowest,
    )
}
static TOP_PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TOP_KEEP),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon().matches_name(&query::TOP_FEE)),
        read: None,
        prompt: &FEE,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(lowest(ctx), 1, 1, &DELETE)?
                .into_iter()
                .map(|iid| Op::Delete { iid })
                .collect(),
        ))
    }),
});
static INHERITED_PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ALL_KEEP),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon().matches_name(&query::INHERITED_FEE))
        },
        read: None,
        prompt: &FEE,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            Simultaneous::Delete {
                targets: lowest(ctx),
            }
            .into_ops(),
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX13-059",
    name: "ビッグマメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    form: Form::Ultimate,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MUTANT],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] Reveal the top 3 cards of your deck. You may play 1 play cost 7 or lower Digimon card with [Mamemon] in its name or the [Mutant] trait among them without paying the cost. Trash the rest.",
                "【進化時】【消滅時】自分のデッキの上から3枚オープンする。その中の登場コスト7以下の、名称に「マメモン」を含むか特徴「突然変異型」を持つデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。",
                "【進化時】【消滅時】從我方卡組最上面翻開3張卡片。其中1張登場消耗值7以下、名稱包含「豆豆獸」或擁有「突然變異型」特徵的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【进化时】【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张登场费用不高于7，且名称中包含“豆豆兽”或拥有“突然变异型”特征的数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターン1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By deleting 1 of your Digimon with [Mamemon] in its name, delete 1 of your opponent's Digimon with the lowest play cost.",
                "【自分のターン終了時】[ターン1回]名称に「マメモン」を含む自分のデジモン1体を消滅させることで、最も登場コストの低い相手のデジモン1体を消滅させる。",
                "【我方回合結束時】［每回合1次］消滅我方1隻名稱包含「豆豆獸」的數碼寶貝，消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【我方的回合结束时】[每回合1次]可消灭我方1只名称中包含“豆豆兽”的数码宝贝，并消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターン1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By deleting 1 of your Digimon with [Mamemon] in its name, delete all of your opponent's Digimon with the lowest play cost.",
                "【自分のターン終了時】[ターン1回]名称に「マメモン」を含む自分のデジモン1体を消滅させることで、最も登場コストの低い相手のデジモン全てを消滅させる。",
                "【我方回合結束時】［每回合1次］消滅我方1隻名稱包含「豆豆獸」的數碼寶貝，並消滅對方全數登場消耗值最低的數碼寶貝。",
                "【我方的回合结束时】[每回合1次]可消灭我方1只名称中包含“豆豆兽”的数码宝贝，并消灭对方所有登场费用最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        REVEAL.at(When::WhenDigivolving),
        REVEAL.at(When::OnDeletion),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TOP_PAY,
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PAY,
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
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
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

    const GOOD_NAME: CardDef = CardDef {
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        )],
        ..body("T541-059-GOOD-NAME", "マメモン", 3)
    };
    static GOOD_MUTANT: CardDef = CardDef {
        number: "T541-059-GOOD-MUTANT",
        name: "Other",
        traits: &[TypeTrait::MUTANT],
        ..GOOD_NAME
    };
    static HIGH_NAME: CardDef = CardDef {
        number: "T541-059-HIGH-NAME",
        play_cost: CardNumber::new(8),
        ..GOOD_NAME
    };
    static HIGH_MUTANT: CardDef = CardDef {
        number: "T541-059-HIGH-MUTANT",
        play_cost: CardNumber::new(8),
        name: "Other",
        traits: &[TypeTrait::MUTANT],
        ..GOOD_NAME
    };
    static WRONG: CardDef = CardDef {
        number: "T541-059-WRONG",
        name: "Other",
        ..GOOD_NAME
    };
    static COSTLESS: CardDef = CardDef {
        number: "T541-059-COSTLESS",
        play_cost: CardNumber::ABSENT,
        ..GOOD_NAME
    };
    static TAMER: CardDef = CardDef {
        number: "T541-059-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..GOOD_NAME
    };
    static SOURCE: CardDef = CardDef {
        colors: &[Color::Black],
        ..body("T541-059-SOURCE", "Source", 4)
    };
    static DELETE: CardDef = CardDef {
        number: "T541-059-DELETE",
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
                        ctx.all_digimons(Filter::your_digimon().min_level(5).max_level(5))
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
    fn actual_evolution_or_deletion_reveals_and_free_plays_only_cost_seven_or_lower_mamemon_or_mutant_digimon()
     {
        for (candidate, eligible) in [
            (&GOOD_NAME, true),
            (&GOOD_MUTANT, true),
            (&HIGH_NAME, false),
            (&HIGH_MUTANT, false),
            (&WRONG, false),
            (&COSTLESS, false),
            (&TAMER, false),
        ] {
            let registry = Registry::new(vec![&CARD, &SOURCE, &DELETE, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                for entry in 0..3 {
                    for accept in [false, true] {
                        let mut game = setup(seat);
                        game.memory = if seat == 0 { 9 } else { -9 };
                        game.players[seat].deck = vec![
                            FILL.number.into(),
                            FILL.number.into(),
                            candidate.number.into(),
                        ];
                        game.players[seat].battle =
                            vec![Instance::new(9, vec![DELETE.number.into()])];
                        let action = match entry {
                            0 => {
                                game.players[seat].hand = vec![CARD.number.into()];
                                Action::PlayFromHand {
                                    player: seat,
                                    idx: 0,
                                }
                            }
                            1 => {
                                game.players[seat].deck.push(FILL.number.into());
                                game.players[seat].hand = vec![CARD.number.into()];
                                game.players[seat]
                                    .battle
                                    .push(Instance::new(1, vec![SOURCE.number.into()]));
                                Action::Digivolve {
                                    player: seat,
                                    hand_idx: 0,
                                    target: 1,
                                }
                            }
                            _ => {
                                game.players[seat]
                                    .battle
                                    .push(Instance::new(1, vec![CARD.number.into()]));
                                Action::ActivateMain { iid: 9 }
                            }
                        };
                        let mut engine = Engine::new(game, &registry);
                        let step = input(&mut engine, &registry, Ok(action));
                        finish(&mut engine, &registry, step, accept);
                        let played = entry != 0 && eligible && accept;
                        assert_eq!(
                            engine.committed().players[seat]
                                .battle
                                .iter()
                                .filter(
                                    |i| i.stack_top().map(String::as_str) == Some(candidate.number)
                                )
                                .count(),
                            usize::from(played),
                            "entry{entry} candidate{} seat{seat} accept{accept}",
                            candidate.number
                        );
                        assert_eq!(
                            engine.committed().players[seat].deck.len(),
                            if entry == 0 { 3 } else { 0 }
                        );
                        let expected = match entry {
                            0 => 1,
                            1 => 6 + i32::from(played),
                            _ => 9 + i32::from(played),
                        };
                        assert_eq!(crate::memory_from(engine.committed(), seat), expected);
                    }
                }
            }
        }
    }
    const FEE: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..body("T541-059-FEE", "マメモン", 3)
    };
    static WRONG_FEE: CardDef = CardDef {
        number: "T541-059-WRONG-FEE",
        name: "Other",
        ..FEE
    };
    static IMMUNE_FEE: CardDef = CardDef {
        number: "T541-059-IMMUNE-FEE",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::DeletionByEffects)],
            },
        }],
        ..FEE
    };
    static HOST: CardDef = CardDef {
        play_cost: CardNumber::new(10),
        ..body("T541-059-HOST", "Host", 6)
    };
    static LOW: CardDef = CardDef {
        play_cost: CardNumber::new(2),
        ..body("T541-059-LOW", "Low", 4)
    };
    static HIGH: CardDef = CardDef {
        play_cost: CardNumber::new(5),
        ..body("T541-059-HIGH", "High", 6)
    };
    static NO_COST: CardDef = CardDef {
        ..body("T541-059-NO-COST", "No cost", 4)
    };
    #[test]
    fn actual_end_turn_pays_an_own_name_cost_and_top_deletes_one_tie_while_inherited_deletes_all_ties()
     {
        let registry = Registry::new(vec![&CARD, &FEE, &HOST, &LOW, &HIGH, &NO_COST, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                for own_turn in [false, true] {
                    for accept in [false, true] {
                        for only_costless in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let mut game = setup(actor);
                            let source = if inherited {
                                vec![CARD.number.into(), HOST.number.into()]
                            } else {
                                vec![CARD.number.into()]
                            };
                            game.players[seat].battle = vec![Instance::new(1, source)];
                            if inherited {
                                game.players[seat]
                                    .battle
                                    .push(Instance::new(2, vec![FEE.number.into()]));
                            }
                            game.players[1 - seat].battle =
                                vec![Instance::new(23, vec![NO_COST.number.into()])];
                            if !only_costless {
                                game.players[1 - seat].battle.extend([
                                    Instance::new(20, vec![LOW.number.into()]),
                                    Instance::new(21, vec![LOW.number.into()]),
                                    Instance::new(22, vec![HIGH.number.into()]),
                                ]);
                            }
                            let mut engine = Engine::new(game, &registry);
                            let step = input(&mut engine, &registry, Ok(Action::Pass));
                            finish(&mut engine, &registry, step, accept);
                            let paid = own_turn && accept;
                            let fee_iid = if inherited { 2 } else { 1 };
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == fee_iid),
                                !paid
                            );
                            let low_left = engine.committed().players[1 - seat]
                                .battle
                                .iter()
                                .filter(|i| i.iid == 20 || i.iid == 21)
                                .count();
                            assert_eq!(
                                low_left,
                                if only_costless {
                                    0
                                } else if paid {
                                    if inherited { 0 } else { 1 }
                                } else {
                                    2
                                }
                            );
                            assert!(
                                engine.committed().players[1 - seat]
                                    .battle
                                    .iter()
                                    .any(|i| i.iid == 23)
                            );
                            if !only_costless {
                                assert!(
                                    engine.committed().players[1 - seat]
                                        .battle
                                        .iter()
                                        .any(|i| i.iid == 22)
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn inherited_payment_never_uses_the_opponents_card_a_wrong_name_or_a_known_immune_fee() {
        let registry = Registry::new(vec![
            &CARD,
            &FEE,
            &WRONG_FEE,
            &IMMUNE_FEE,
            &HOST,
            &LOW,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for fee in [&WRONG_FEE, &IMMUNE_FEE] {
                for opponent_fee in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![Instance::new(
                        1,
                        vec![CARD.number.into(), HOST.number.into()],
                    )];
                    game.players[1 - seat].battle =
                        vec![Instance::new(20, vec![LOW.number.into()])];
                    game.players[if opponent_fee { 1 - seat } else { seat }]
                        .battle
                        .push(Instance::new(
                            2,
                            vec![if opponent_fee { FEE.number } else { fee.number }.into()],
                        ));
                    let mut engine = Engine::new(game, &registry);
                    let step = input(&mut engine, &registry, Ok(Action::Pass));
                    finish(&mut engine, &registry, step, true);
                    assert!(
                        engine.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20)
                    );
                    assert!(
                        engine.committed().players[if opponent_fee { 1 - seat } else { seat }]
                            .battle
                            .iter()
                            .any(|i| i.iid == 2)
                    );
                }
            }
        }
    }
    static TRASH_MATERIAL: CardDef = CardDef {
        ..body("T541-059-TRASH-MAT", "Trash material", 3)
    };
    static OPEN_MATERIAL: CardDef = CardDef {
        ..body("T541-059-OPEN-MAT", "Opened material", 3)
    };
    static ASSEMBLY: CardDef = CardDef {
        number: "T541-059-ASSEMBLY",
        assembly: Some(AssemblyReq {
            discount: 5,
            distinct_names: false,
            materials: AssemblyMaterials::Slots(&[AssemblySlot {
                level: Some(3),
                count: 2,
                is: |_| true,
            }]),
        }),
        ..GOOD_NAME
    };
    #[test]
    fn q7391_assembly_can_use_existing_trash_but_cannot_take_the_still_revealed_remainder() {
        let registry = Registry::new(vec![
            &CARD,
            &SOURCE,
            &TRASH_MATERIAL,
            &OPEN_MATERIAL,
            &ASSEMBLY,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for existing in [false, true] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[seat].deck = vec![
                    OPEN_MATERIAL.number.into(),
                    OPEN_MATERIAL.number.into(),
                    ASSEMBLY.number.into(),
                    FILL.number.into(),
                ];
                if existing {
                    game.players[seat].trash = vec![TRASH_MATERIAL.number.into(); 2];
                }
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
                let child = engine.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(String::as_str) == Some(ASSEMBLY.number))
                    .unwrap();
                assert_eq!(child.stack().len(), if existing { 3 } else { 1 });
                if existing {
                    assert!(
                        child
                            .stack()
                            .iter()
                            .take(2)
                            .all(|c| c.as_str() == TRASH_MATERIAL.number)
                    );
                }
                assert_eq!(
                    engine.committed().players[seat]
                        .trash
                        .iter()
                        .filter(|id| id.as_str() == OPEN_MATERIAL.number)
                        .count(),
                    2
                );
            }
        }
    }
}
