//! EX13-063 PrinceMamemon / プリンスマメモン — digimon; black; Lv.6; DP 12000; play cost 11.
//! Form: Mega; Attribute: Data; Traits: 突然変異型.
//! Digivolve: [{"colors": ["black"], "cost": 3, "level": 5}].
//! effect (en): [On Play] [When Digivolving] [On Deletion] Reveal the top 3 cards of your deck. You may play 1 play cost 10 or lower Digimon card with [Mamemon] in its name or the [Mutant] trait among them without paying the cost. Trash the rest.[On Deletion] Delete 1 of your opponent's highest play cost Digimon.[All Turns] All of your Digimon with [Mamemon] in their names gain ＜Blocker＞ and ＜Guard＞. (When any of your other Digimon would leave the battle area by your opponent's effects, by deleting this Digimon, they don't leave.)
//! [Special Play Condition] Assembly -4: 3 Lv.5 or lower [Mamemon] text cards w/different names
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): 【登場時】【進化時】【消滅時】自分のデッキの上から3枚オープンする。その中の登場コスト10以下の、名称に「マメモン」を含むか特徴「突然変異型」を持つデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。【消滅時】最も登場コストの高い相手のデジモン1体を消滅させる。【お互いのターン】名称に「マメモン」を含む自分のデジモン全ては≪ブロッカー≫と≪守護≫（他の自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンを消滅させることで、離れない）を得る。
//! [特殊登場] アセンブリ-4:「マメモン」の記述がある名称の異なるLv.5以下のカード3枚
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】【進化時】【消滅時】從我方卡組最上面翻開3張卡片。其中1張登場消耗值10以下、名稱包含「豆豆獸」或擁有「突然變異型」特徵的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。【消滅時】消滅對方1隻登場消耗值最高的數碼寶貝。【雙方回合】我方名稱包含「豆豆獸」的數碼寶貝全體獲得《格擋》和《守護》（我方其他數碼寶貝因對方的效果即將離開戰鬥區時，消滅此數碼寶貝，即不會離開）。集結-4:有記載「豆豆獸」名稱不同Lv.5以下的卡片3張
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【登场时】【进化时】【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张登场费用不高于10，且名称中包含“豆豆兽”或拥有“突然变异型”特征的数码宝贝卡牌。剩余的卡牌丢弃。
//! 【消灭时】消灭对方1只登场费用最高的数码宝贝。
//! 【双方的回合】我方所有名称中包含“豆豆兽”的数码宝贝获得《阻挡者》和《守护》（当我方其它数码宝贝因对方的效果将要离开战斗区时，可消灭此数码宝贝，并使其不会离开）效果。
//! 【组装-4：3张记述有“豆豆兽”的名称不同且等级不高于Lv.5的卡牌】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7414, Q7415, Q7416, Q7417.
use crate::card_query::catalog::ex13_063 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_063::*;

fn reveal_candidate(c: &RevealedCard) -> bool {
    c.is_digimon_card()
        && c.is_play_cost_at_most(10)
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
fn delete(ctx: &Ctx) -> RunResult {
    let targets = common::extreme_play_cost_iids(
        ctx,
        ctx.all_digimons(Filter::opponent_digimon()),
        common::Extreme::Highest,
    );
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(targets, 1, 1, &DELETE)?
            .into_iter()
            .map(|iid| Op::Delete { iid })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-063",
    name: "プリンスマメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MUTANT],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [On Deletion]",
                "【登場時】【進化時】【消滅時】",
                "【登場時】【進化時】【消滅時】",
                "【登场时】【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [On Deletion] Reveal the top 3 cards of your deck. You may play 1 play cost 10 or lower Digimon card with [Mamemon] in its name or the [Mutant] trait among them without paying the cost. Trash the rest.",
                "【登場時】【進化時】【消滅時】自分のデッキの上から3枚オープンする。その中の登場コスト10以下の、名称に「マメモン」を含むか特徴「突然変異型」を持つデジモンカード1枚をコストを支払わず登場できる。残りは破棄する。",
                "【登場時】【進化時】【消滅時】從我方卡組最上面翻開3張卡片。其中1張登場消耗值10以下、名稱包含「豆豆獸」或擁有「突然變異型」特徵的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【登场时】【进化时】【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张登场费用不高于10，且名称中包含“豆豆兽”或拥有“突然变异型”特征的数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's highest play cost Digimon.",
                "【消滅時】最も登場コストの高い相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻登場消耗值最高的數碼寶貝。",
                "【消灭时】消灭对方1只登场费用最高的数码宝贝。",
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
                "[All Turns] All of your Digimon with [Mamemon] in their names gain ＜Blocker＞ and ＜Guard＞. (When any of your other Digimon would leave the battle area by your opponent's effects, by deleting this Digimon, they don't leave.)",
                "【お互いのターン】名称に「マメモン」を含む自分のデジモン全ては≪ブロッカー≫と≪守護≫（他の自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンを消滅させることで、離れない）を得る。",
                "【雙方回合】我方名稱包含「豆豆獸」的數碼寶貝全體獲得《格擋》和《守護》（我方其他數碼寶貝因對方的效果即將離開戰鬥區時，消滅此數碼寶貝，即不會離開）。",
                "【双方的回合】我方所有名称中包含“豆豆兽”的数码宝贝获得《阻挡者》和《守护》（当我方其它数码宝贝因对方的效果将要离开战斗区时，可消灭此数码宝贝，并使其不会离开）效果。",
            ),
        },
    ],
    effects: &[
        REVEAL.at(When::OnPlay),
        REVEAL.at(When::WhenDigivolving),
        REVEAL.at(When::OnDeletion),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|c| c.is_digimon() && c.matches_name(&query::AURA)),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Blocker),
                Modifier::Keyword(Property::Guard),
            ],
        },
    }],
    assembly: Some(AssemblyReq {
        discount: 4,
        distinct_names: true,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            count: 3,
            is: |c| c.printed_level().matches(|l| l <= 5) && query::MATERIAL.matches(&c),
        }]),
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
        play_cost: CardNumber::new(10),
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
        play_cost: CardNumber::new(11),
        ..GOOD_NAME
    };
    static HIGH_MUTANT: CardDef = CardDef {
        number: "T541-059-HIGH-MUTANT",
        play_cost: CardNumber::new(11),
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
        ..body("T541-059-SOURCE", "Source", 5)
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
                        ctx.all_digimons(Filter::your_digimon().min_level(6).max_level(6))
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
    fn actual_play_evolution_or_deletion_reveals_and_free_plays_only_cost_ten_or_lower_mamemon_or_mutant_digimon()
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
                        let played = eligible && accept;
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
                        assert_eq!(engine.committed().players[seat].deck.len(), 0);
                        let expected = match entry {
                            0 => -2 + i32::from(played),
                            1 => 6 + i32::from(played),
                            _ => 9 + i32::from(played),
                        };
                        assert_eq!(crate::memory_from(engine.committed(), seat), expected);
                    }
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
    fn q7416_assembly_can_use_existing_trash_but_cannot_take_the_still_revealed_remainder() {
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
    static LOW: CardDef = CardDef {
        play_cost: CardNumber::new(2),
        ..body("T541-063-LOW", "Low", 4)
    };
    static HIGH: CardDef = CardDef {
        play_cost: CardNumber::new(7),
        ..body("T541-063-HIGH", "High", 5)
    };
    static COSTLESS_ENEMY: CardDef = CardDef {
        ..body("T541-063-NO-COST", "No cost", 5)
    };
    #[test]
    fn q7417_actual_deletion_allows_both_orders_and_deletes_only_one_highest_tie() {
        let registry = Registry::new(vec![
            &CARD,
            &DELETE,
            &GOOD_NAME,
            &LOW,
            &HIGH,
            &COSTLESS_ENEMY,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for first in ["main-1", "main-2"] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(9, vec![DELETE.number.into()]),
                ];
                g.players[seat].deck = vec![
                    FILL.number.into(),
                    FILL.number.into(),
                    GOOD_NAME.number.into(),
                ];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]),
                    Instance::new(21, vec![HIGH.number.into()]),
                    Instance::new(22, vec![HIGH.number.into()]),
                    Instance::new(23, vec![COSTLESS_ENEMY.number.into()]),
                ];
                let mut e = Engine::new(g, &registry);
                let mut step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 9 }));
                let mut chose = false;
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let choice = if let DecisionKind::ChoosePendingEffect { options } =
                        d.kind.selection_kind()
                    {
                        let at = options
                            .iter()
                            .position(|o| {
                                o.effect_ref
                                    .as_ref()
                                    .is_some_and(|f| f.card == CARD.number && f.id == first)
                            })
                            .unwrap_or(0);
                        if !chose {
                            assert_eq!(options[at].effect_ref.as_ref().unwrap().id, first);
                            chose = true;
                        }
                        Answer::Number(at as i32)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &registry, choice);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(chose, "both On Deletion frames must offer their order");
                assert_eq!(e.committed().players[1 - seat].battle.len(), 3);
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 23)
                );
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some(GOOD_NAME.number))
                );
                assert!(e.committed().players[seat].deck.is_empty());
            }
        }
    }
    static MAME: CardDef = CardDef {
        play_cost: CardNumber::new(4),
        ..body("T541-063-MAME", "マメモンの味方", 4)
    };
    static WRONG_ALLY: CardDef = CardDef {
        ..body("T541-063-WRONG", "Other", 3)
    };
    static RETURN: CardDef = CardDef {
        number: "T541-063-RETURN",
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
                            .map(|iid| Op::ReturnToHand { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn real_guard_sacrifices_a_named_holder_to_keep_another_ally_and_the_aura_disappears() {
        let registry = Registry::new(vec![&CARD, &MAME, &WRONG_ALLY, &RETURN, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![MAME.number.into()]),
                Instance::new(3, vec![WRONG_ALLY.number.into()]),
            ];
            g.players[1 - seat].battle = vec![Instance::new(9, vec![RETURN.number.into()])];
            for iid in [1, 2] {
                assert!(crate::has_keyword(&g, &registry, iid, Property::Blocker));
                assert!(crate::has_keyword(&g, &registry, iid, Property::Guard));
            }
            assert!(!crate::has_keyword(&g, &registry, 3, Property::Guard));
            let mut e = Engine::new(g, &registry);
            let mut step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 9 }));
            for _ in 0..64 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let choice =
                    if let DecisionKind::ChooseReaction { options } = d.kind.selection_kind() {
                        Answer::Number(
                            options
                                .iter()
                                .position(|o| o.card == CARD.number)
                                .unwrap_or(options.len()) as i32,
                        )
                    } else if matches!(
                        d.kind.selection_kind(),
                        DecisionKind::ChoosePendingEffect { .. }
                    ) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                step = answer(&mut e, &registry, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .all(|i| i.iid != 1)
            );
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3)
            );
            for kw in [Property::Blocker, Property::Guard] {
                assert!(!crate::has_keyword(e.committed(), &registry, 2, kw));
            }
        }
    }
    static ATTACKER: CardDef = CardDef {
        dp: CardNumber::new(2000),
        ..body("T541-063-ATTACKER", "Attacker", 3)
    };
    #[test]
    fn the_granted_blocker_really_redirects_an_attack_to_a_named_ally() {
        let registry = Registry::new(vec![&CARD, &MAME, &ATTACKER, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![MAME.number.into()]),
            ];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![ATTACKER.number.into()])];
            let mut e = Engine::new(g, &registry);
            let mut step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            let mut blocked = false;
            for _ in 0..32 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let choice = if d.prompt.intent == PickIntent::Block {
                    blocked = true;
                    Answer::Iids(vec![2])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &registry, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(blocked);
            assert_eq!(e.committed().players[seat].security.len(), 5);
            assert!(e.committed().players[1 - seat].battle.is_empty());
        }
    }
    const MAT_A: CardDef = CardDef {
        ..body("T541-063-MAT-A", "マメモンA", 3)
    };
    const MAT_B: CardDef = CardDef {
        ..body("T541-063-MAT-B", "マメモンB", 4)
    };
    const MAT_C: CardDef = CardDef {
        ..body("T541-063-MAT-C", "マメモンC", 5)
    };
    static MAT_HIGH: CardDef = CardDef {
        number: "T541-063-MAT-HIGH",
        level: CardNumber::new(6),
        ..MAT_C
    };
    static MAT_DUP: CardDef = CardDef {
        number: "T541-063-MAT-DUP",
        name: "マメモンA",
        ..MAT_C
    };
    static MAT_WRONG: CardDef = CardDef {
        number: "T541-063-MAT-WRONG",
        name: "Wrong",
        ..MAT_C
    };
    #[test]
    fn assembly_requires_three_different_names_with_text_and_no_level_above_five() {
        for last in [&MAT_C, &MAT_HIGH, &MAT_DUP, &MAT_WRONG] {
            let registry = Registry::new(vec![&CARD, &MAT_A, &MAT_B, last, &FILL, &SEC]);
            for seat in 0..2 {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash =
                    vec![MAT_A.number.into(), MAT_B.number.into(), last.number.into()];
                let action = crate::legal_actions(&g, &registry)
                    .unwrap()
                    .into_iter()
                    .find(|a| matches!(a, Action::Assembly { .. }));
                assert_eq!(action.is_some(), last.number == MAT_C.number);
                if let Some(action) = action {
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(action));
                    finish(&mut e, &registry, step, true);
                    assert_eq!(e.committed().players[seat].battle[0].stack().len(), 4);
                    assert_eq!(crate::memory_from(e.committed(), seat), 3);
                }
            }
        }
    }
}
