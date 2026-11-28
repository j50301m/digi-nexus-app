//! EX13-025 Candlemon / キャンドモン — digimon; yellow; Lv.3; DP 2000; play cost 3.
//! Form: Rookie; Attribute: Data; Traits: 火炎型.
//! Digivolve: [{"colors": ["yellow"], "cost": 0, "level": 2}].
//! effect (en): [Start of Your Main Phase] If you have 3 or more security cards, trash your top or bottom security card, ＜Draw 1＞ and gain 1 memory. Then, if you have 2 or fewer security cards, you may place 1 card with [Witchelny] in its text from your hand as the bottom security card.(Rule) Trait: Has [Witchelny].
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon with [Dynasmon] or [Witchelny] in its text would leave the battle area by your opponent's effects, by trashing your top security card, it doesn't leave.
//! security_effect (en): none
//! effect (ja): 【自分のメインフェイズ開始時】自分のセキュリティが3枚以上なら、自分のセキュリティを上か下から1枚破棄し、≪1ドロー≫、メモリー+1。その後、自分のセキュリティが2枚以下なら、自分の手札から、「ウィッチェルニー」の記述があるカード1枚をセキュリティの下に置ける。〈ルール〉特徴:「ウィッチェルニー」を持つ。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]「デュナスモン」/「ウィッチェルニー」の記述があるこのデジモンが相手の効果でバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 【我方主要階段開始時】若我方安全區卡片有3張以上，從我方安全區上面或下面廢除1張卡片，《1抽》、記憶體+1。之後，若我方安全區卡片在2張以下，從我方手牌中，可將1張有記載「威徹爾尼」的卡片放置在安全區下面。〈規則〉特徵:擁有「威徹爾尼」。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］有記載「デュナスモン」/「威徹爾尼」的此數碼寶貝因對方的效果即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【我方的主要阶段开始时】若我方持有3张或更多的安防卡牌，则丢弃我方安防区最上方或最下方的1张卡牌，并《抽1张卡》，且内存值+1。此后，若我方持有的安防卡牌不多于2张，则可以从我方的手牌中，将1张记述有“威彻尔尼”的卡牌置于安防区最下方。
//! <规则>特征：拥有“威彻尔尼”。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当记述有“君主兽”/“威彻尔尼”的此数码宝贝因对方效果将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7275, Q7276, Q7277, Q7278.
use crate::card_query::catalog::ex13_025 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_025::*;
fn place(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry
                .get(id)
                .is_some_and(|d| query::WITCH.matches(&d))
        })
        .map(|(i, id)| (i, id.clone()))
        .collect::<Vec<_>>();
    let chosen = ctx.pick_from_cards_prompt(
        cands.iter().map(|(_, id)| id.clone()).collect(),
        0,
        1,
        &PLACE,
    )?;
    let Some(index) = chosen.first().and_then(|i| cands.get(*i)).map(|(i, _)| *i) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardOnSecurityTopFacedown {
            player: ctx.controller,
            index,
            bottom: true,
            face_up: false,
        },
    ]))
}
fn start(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if ctx.game.security_len(ctx.controller) < 3 {
        return place(ctx);
    }
    let mode = ctx.pick_mode_prompt(&[&TOP, &BOTTOM], &TRASH)?;
    let index = if mode == 0 {
        ctx.game.security_len(ctx.controller).saturating_sub(1)
    } else {
        0
    };
    Ok(Outcome::then_sequence(
        vec![
            Op::TrashThisSecurityCardAt {
                player: ctx.controller,
                index,
            },
            Op::Draw {
                player: ctx.controller,
                n: 1,
            },
            Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ],
        |ctx, _| place(ctx),
    ))
}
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
    number: "EX13-025",
    name: "キャンドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::FLAME],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have 3 or more security cards, trash your top or bottom security card, ＜Draw 1＞ and gain 1 memory. Then, if you have 2 or fewer security cards, you may place 1 card with [Witchelny] in its text from your hand as the bottom security card.",
                "【自分のメインフェイズ開始時】自分のセキュリティが3枚以上なら、自分のセキュリティを上か下から1枚破棄し、≪1ドロー≫、メモリー+1。その後、自分のセキュリティが2枚以下なら、自分の手札から、「ウィッチェルニー」の記述があるカード1枚をセキュリティの下に置ける。",
                "【我方主要階段開始時】若我方安全區卡片有3張以上，從我方安全區上面或下面廢除1張卡片，《1抽》、記憶體+1。之後，若我方安全區卡片在2張以下，從我方手牌中，可將1張有記載「威徹爾尼」的卡片放置在安全區下面。",
                "【我方的主要阶段开始时】若我方持有3张或更多的安防卡牌，则丢弃我方安防区最上方或最下方的1张卡牌，并《抽1张卡》，且内存值+1。此后，若我方持有的安防卡牌不多于2张，则可以从我方的手牌中，将1张记述有“威彻尔尼”的卡牌置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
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
                "【雙方回合】［每回合1次］有記載「デュナスモン」/「威徹爾尼」的此數碼寶貝因對方的效果即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当记述有“君主兽”/“威彻尔尼”的此数码宝贝因对方效果将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start(ctx),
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
    rule_traits: &["ウィッチェルニー"],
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

    static BOTTOM_SEC: CardDef = CardDef {
        number: "T540-025-BOTTOM",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static TOP_SEC: CardDef = CardDef {
        number: "T540-025-TOP",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_main_start_trashes_the_chosen_end_then_uses_the_resulting_security_count() {
        let registry = Registry::new(vec![
            &CARD,
            &WITCH,
            &OTHER,
            &BOTTOM_SEC,
            &TOP_SEC,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for security in [0, 2, 3, 4] {
                for bottom in [false, true] {
                    for matching in [false, true] {
                        for accept in [false, true] {
                            let mut game = setup(seat);
                            game.phase = Phase::Breeding;
                            game.memory = 8 * if seat == 0 { 1 } else { -1 };
                            game.players[seat].battle =
                                vec![Instance::new(1, vec![CARD.number.into()])];
                            game.players[seat].security =
                                vec![SecCard::down(SEC.number.into()); security];
                            if security > 0 {
                                game.players[seat].security[0] =
                                    SecCard::down(BOTTOM_SEC.number.into());
                                game.players[seat].security[security - 1] =
                                    SecCard::down(TOP_SEC.number.into());
                            }
                            game.players[seat].hand =
                                vec![if matching { WITCH.number } else { OTHER.number }.into()];
                            let mut engine = Engine::new(game, &registry);
                            let mut step = input(&mut engine, &registry, Ok(Action::AdvancePhase));
                            for _ in 0..64 {
                                if step != StepResult::AwaitDecision {
                                    break;
                                }
                                let d = engine.decision().unwrap();
                                let a = if d.prompt.label.as_ref() == Some(TRASH.text()) {
                                    Answer::Number(i32::from(bottom))
                                } else if d.prompt.label.as_ref() == Some(PLACE.text()) && !accept {
                                    Answer::Indices(vec![])
                                } else {
                                    crate::card_test_choices::first_complete_selection(&d.kind)
                                };
                                step = answer(&mut engine, &registry, a);
                            }
                            assert_eq!(step, StepResult::Idle);
                            let first = security >= 3;
                            let placed = matching && accept && (security - usize::from(first) <= 2);
                            assert_eq!(
                                engine.committed().players[seat].security.len(),
                                security - usize::from(first) + usize::from(placed)
                            );
                            assert_eq!(
                                engine.committed().players[seat].deck.len(),
                                24 - usize::from(first)
                            );
                            assert_eq!(
                                engine.committed().memory,
                                (8 + i32::from(first)) * if seat == 0 { 1 } else { -1 }
                            );
                            if first {
                                assert!(engine.committed().players[seat].trash.iter().any(|c| c
                                    == if bottom {
                                        BOTTOM_SEC.number
                                    } else {
                                        TOP_SEC.number
                                    }));
                            }
                            if placed {
                                assert_eq!(
                                    engine.committed().players[seat].security[0].card.as_str(),
                                    WITCH.number
                                );
                                assert!(!engine.committed().players[seat].security[0].faceup);
                            }
                        }
                    }
                }
            }
        }
    }
}
