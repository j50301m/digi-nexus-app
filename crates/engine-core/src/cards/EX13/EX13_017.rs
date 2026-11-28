//! EX13-017 Veemon / ブイモン — digimon; blue; Lv.3; DP 1000; play cost 3.
//! Form: Rookie; Attribute: Free; Traits: 小竜型 / CS.
//! Digivolve: [{"colors": ["blue"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS] trait: Cost 0
//! [When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Veedramon] in its text or the [Royal Knight] trait among them to the hand. Return the rest to the bottom of the deck.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon with [Veedramon] in its name would leave the battle area by your opponent's effects, by suspending it, it doesn't leave.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「CS」を持つLv.2:コスト0
//! 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の「ブイドラモン」の記述があるか特徴「ロイヤルナイツ」を持つカード1枚を手札に加える。残りはデッキの下に戻す。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]名称に「ブイドラモン」を含むこのデジモンが相手の効果でバトルエリアを離れるとき、このデジモンをレストさせることで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「CS」特徵Lv.2:消耗值0【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「V龍獸」或擁有「皇家騎士」特徵的卡片加入手牌。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］名稱包含「V龍獸」的此數碼寶貝因對方的效果即將離開戰鬥區時，使此數碼寶貝休息，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“CS”特征的Lv.2：费用0
//! 【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“V龙兽”或拥有“皇家骑士”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当名称中包含“V龙兽”的此数码宝贝因对方效果将要离开战斗区时，可将此数码宝贝转换为休息状态，并使其不会离开。
//! security_effect (zh-Hans): none
//! Q&A: Q7255.
use crate::card_query::catalog::ex13_017 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_017::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let chosen = pick_cards_from_revealed_where(
                ctx,
                &cards,
                |c| query::VEEDRAMON.matches(c) || query::ROYAL_KNIGHT.matches(c),
                1,
                1,
                &PICK,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
static SEARCH: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| reveal(ctx),
};
static PREVENT: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid.as_ref().is_some_and(|me|matches!(&ctx.event,Event::WouldLeaveBoard{members}if members.iter().any(|m|&m.iid==me&&m.by_player==Some(1-ctx.controller)&&m.facts.as_ref().is_some_and(|d|d.matches_name(&query::HOST)))))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PreventLeaves {
            targets: ctx.self_iid.clone().into_iter().collect(),
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-017",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Free,
    traits: &[TypeTrait::MINI_DRAGON, TypeTrait::CS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            traits: &["CS"],
            cost: 0,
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
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Veedramon] in its text or the [Royal Knight] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の「ブイドラモン」の記述があるか特徴「ロイヤルナイツ」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「V龍獸」或擁有「皇家騎士」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“V龙兽”或拥有“皇家骑士”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                "[All Turns] [Once Per Turn] When this Digimon with [Veedramon] in its name would leave the battle area by your opponent's effects, by suspending it, it doesn't leave.",
                "【お互いのターン】[ターン1回]名称に「ブイドラモン」を含むこのデジモンが相手の効果でバトルエリアを離れるとき、このデジモンをレストさせることで、離れない。",
                "【雙方回合】［每回合1次］名稱包含「V龍獸」的此數碼寶貝因對方的效果即將離開戰鬥區時，使此數碼寶貝休息，即不會離開。",
                "【双方的回合】[每回合1次]当名称中包含“V龙兽”的此数码宝贝因对方效果将要离开战斗区时，可将此数码宝贝转换为休息状态，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        SEARCH.at(When::WhenMoving),
        SEARCH.at(When::OnPlay),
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

    static TEXT: CardDef = body("T540-017-TEXT", "ブイドラモン", 3);
    static TRAIT: CardDef = CardDef {
        traits: &[TypeTrait::ROYAL_KNIGHT],
        ..body("T540-017-TRAIT", "Knight", 3)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T540-017-HOST", "ブイドラモンX抗体", 4)
    };
    static WRONG: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T540-017-WRONG", "Other", 4)
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-017-DRIVER",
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
    fn actual_reveal_accepts_either_printed_family_but_neither_is_not_added() {
        let registry = Registry::new(vec![&CARD, &TEXT, &TRAIT, &WRONG, &FILL, &SEC]);
        for seat in 0..2 {
            for target in [&TEXT, &TRAIT, &WRONG] {
                for moving in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].deck = vec![FILL.number.into(); 8];
                    game.players[seat].deck.push(target.number.into());
                    let action = if moving {
                        game.phase = Phase::Breeding;
                        game.players[seat].breeding =
                            vec![Instance::new(1, vec![CARD.number.into()])];
                        Action::AdvancePhase
                    } else {
                        game.players[seat].hand = vec![CARD.number.into()];
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let mut engine = Engine::new(game, &registry);
                    let mut step = input(&mut engine, &registry, Ok(action));
                    if moving {
                        step = answer(&mut engine, &registry, Answer::Number(1));
                    }
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(
                        engine.committed().players[seat]
                            .hand
                            .iter()
                            .any(|c| c == target.number),
                        target.number != WRONG.number
                    );
                }
            }
        }
    }
    #[test]
    fn only_an_unsuspended_inherited_veedramon_can_pay_to_prevent_an_opponents_effect_leave() {
        let registry = Registry::new(vec![&CARD, &HOST, &WRONG, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for opponent in [false, true] {
                for inherited in [false, true] {
                    for matching in [false, true] {
                        for suspended in [false, true] {
                            for accept in [false, true] {
                                let actor = if opponent { 1 - seat } else { seat };
                                let mut game = setup(actor);
                                let host = if matching { HOST.number } else { WRONG.number };
                                game.players[seat].battle = vec![
                                    Instance::new(
                                        1,
                                        if inherited {
                                            vec![CARD.number.into(), host.into()]
                                        } else {
                                            vec![host.into()]
                                        },
                                    )
                                    .with_suspended(suspended),
                                ];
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
                                let kept =
                                    opponent && inherited && matching && !suspended && accept;
                                assert_eq!(
                                    engine.committed().players[seat]
                                        .battle
                                        .iter()
                                        .any(|i| i.iid == 1),
                                    kept
                                );
                                if kept {
                                    assert!(
                                        engine.committed().players[seat]
                                            .battle
                                            .iter()
                                            .find(|i| i.iid == 1)
                                            .unwrap()
                                            .suspended
                                    );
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
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
