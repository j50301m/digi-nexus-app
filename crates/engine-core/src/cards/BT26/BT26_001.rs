//! BT26-001 Yokomon / ピョコモン — digi-egg; red; Lv.2; DP None; play cost None.
//! Form: 幼年期; Attribute: None; Traits: 球根型 / イリアス / TS.
//! Digivolve: [].
//! effect (en): none
//! inherited_effect (en): [Your Turn] [Once Per Turn] When your effects add to decks, this Digimon may digivolve into a Digimon card with [Chronomon] in its text in the hand with the cost reduced by 1.
//! security_effect (en): none
//! effect (ja): none
//! inherited_effect (ja): 【自分のターン】[ターン1回]デッキが自分の効果で増えたとき、このデジモンを手札の「クロノモン」の記述があるデジモンカードに支払うコスト-1で進化できる。
//! security_effect (ja): none
//! effect (zh-Hant): -
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］卡組卡片因我方效果增加時，此數碼寶貝可以耗費消耗值-1進化成手牌中有記載「柯羅諾獸」的數碼寶貝卡。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): none
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当卡组中的卡牌因我方效果增加时，可以将此数码宝贝以需支付的费用-1进化成手牌中记述有“时空兽”的数码宝贝卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q6948, Q6949, Q6950, Q6951.
use crate::card_query::catalog::bt26_001::CHRONOMON;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_001::{EVOLVE, GATE};
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::bt26_001::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 1 };
    let choices = ctx
        .effect_digivolve_candidates(
            &target,
            CardZone::Hand,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &|card| card.is_digimon_card() && CHRONOMON.matches(&card),
        )
        .into_iter()
        .filter(|index| ctx.printed_hand_digivolution_payment_allows(&target, *index, &payment))
        .collect::<Vec<_>>();
    if choices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let cards = choices
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
            .first()
            .and_then(|i| choices.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target,
            hand_index: index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|outcome| outcome.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "BT26-001",
    name: "ピョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::BULB, TypeTrait::ILIAD, TypeTrait::TS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターン1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When your effects add to decks, this Digimon may digivolve into a Digimon card with [Chronomon] in its text in the hand with the cost reduced by 1.",
            "【自分のターン】[ターン1回]デッキが自分の効果で増えたとき、このデジモンを手札の「クロノモン」の記述があるデジモンカードに支払うコスト-1で進化できる。",
            "【我方回合】［每回合1次］卡組卡片因我方效果增加時，此數碼寶貝可以耗費消耗值-1進化成手牌中有記載「柯羅諾獸」的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当卡组中的卡牌因我方效果增加时，可以将此数码宝贝以需支付的费用-1进化成手牌中记述有“时空兽”的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::DeckIncreased,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                ctx.event
                    .placements()
                    .iter()
                    .any(|p| p.increases_deck_by(ctx.controller))
            })),
            run: evolve,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-YOKO-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static INTO: CardDef = CardDef {
        number: "T538-YOKO-INTO",
        name: "クロノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T538-YOKO-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Simultaneous(
                        Simultaneous::ReturnTrashToDeck {
                            order: PlacementOrder::Choose,
                            selections: vec![(1 - ctx.controller, vec![0])],
                            bottom: true,
                        },
                    )]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn own_effect_growing_the_opponent_deck_offers_inherited_evolution_and_pays_minus_one() {
        let r = Registry::new(vec![&CARD, &FILL, &INTO, &DRIVER]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = Game::new();
                g.turn = seat;
                g.phase = Phase::Main;
                g.turn_count = 4;
                g.memory = if seat == 0 { 10 } else { -10 };
                g.next_iid = 100;
                for p in &mut g.players {
                    p.deck = vec![FILL.number.into(); 12];
                    p.security = vec![SecCard::down(FILL.number.into()); 5];
                }
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into(), FILL.number.into()]),
                    Instance::new(2, vec![DRIVER.number.into()]),
                ];
                g.players[seat].hand = vec![INTO.number.into()];
                g.players[1 - seat].trash = vec![FILL.number.into()];
                let mut e = Engine::new(g, &r);
                let mut step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                for _ in 0..16 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let kind = &e.decision().unwrap().kind;
                    let pick = if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                        Answer::Optional(None)
                    } else {
                        crate::card_test_choices::first_complete_selection(kind)
                    };
                    step = answer(&mut e, &r, pick);
                }
                assert_eq!(step, StepResult::Idle);
                let carrier = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap();
                assert_eq!(
                    carrier.stack_top().map(String::as_str),
                    Some(if accept { INTO.number } else { FILL.number })
                );
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        if accept { 8 } else { 10 }
                    } else {
                        if accept { -8 } else { -10 }
                    }
                );
                assert_eq!(e.committed().players[1 - seat].deck.len(), 13);
                assert!(e.committed().players[1 - seat].trash.is_empty());
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    if accept { 11 } else { 12 }
                );
                assert_eq!(e.committed().players[seat].hand.len(), 1);
            }
        }
    }
    static REVEAL_RETURN: CardDef = CardDef {
        number: "T538-YOKO-REVEAL-RETURN",
        name: "Reveal-return driver",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::reveal(
                        ctx.controller,
                        1,
                        RevealRemainder::DeckBottom,
                        |_, batch| {
                            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                                batch,
                                routes: vec![],
                                rest: RevealRemainder::DeckBottom,
                            }]))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actor_turn_breeding_and_reveal_return_do_not_fake_the_deck_increase_trigger() {
        let r = Registry::new(vec![&CARD, &FILL, &INTO, &DRIVER, &REVEAL_RETURN]);
        for seat in 0..2 {
            for case in ["opponent-effect", "breeding", "reveal-return"] {
                let actor = if case == "opponent-effect" {
                    1 - seat
                } else {
                    seat
                };
                let mut g = Game::new();
                g.turn = actor;
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = if actor == 0 { 10 } else { -10 };
                g.next_iid = 100;
                for p in &mut g.players {
                    p.deck = vec![FILL.number.into(); 12];
                    p.security = vec![SecCard::down(FILL.number.into()); 5];
                    p.trash = vec![FILL.number.into()];
                }
                let carrier = Instance::new(1, vec![CARD.number.into(), FILL.number.into()]);
                if case == "breeding" {
                    g.players[seat].breeding = vec![carrier];
                } else {
                    g.players[seat].battle.push(carrier);
                }
                g.players[seat].hand = vec![INTO.number.into()];
                let driver = if case == "reveal-return" {
                    &REVEAL_RETURN
                } else {
                    &DRIVER
                };
                g.players[actor]
                    .battle
                    .push(Instance::new(2, vec![driver.number.into()]));
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                assert_eq!(
                    step,
                    StepResult::Idle,
                    "no inherited evolution gate for {case}"
                );
                let carrier = if case == "breeding" {
                    e.committed().players[seat]
                        .breeding
                        .first()
                        .expect("breeding")
                } else {
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("carrier")
                };
                assert_eq!(carrier.stack_top().map(String::as_str), Some(FILL.number));
                assert_eq!(
                    e.committed().players[seat].hand,
                    vec![INTO.number.to_string()]
                );
            }
        }
    }
    static NEXT_EVOLUTION: CardDef = CardDef {
        number: "T538-YOKO-NEXT",
        name: "クロノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn repeated_real_deck_increases_cannot_reuse_the_inherited_evolution_in_one_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &INTO, &NEXT_EVOLUTION, &DRIVER]);
        for seat in 0..2 {
            let mut g = Game::new();
            g.turn = seat;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = if seat == 0 { 10 } else { -10 };
            g.next_iid = 100;
            for p in &mut g.players {
                p.deck = vec![FILL.number.into(); 12];
                p.security = vec![SecCard::down(FILL.number.into()); 5];
            }
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into(), FILL.number.into()]),
                Instance::new(2, vec![DRIVER.number.into()]),
            ];
            g.players[seat].hand = vec![INTO.number.into(), NEXT_EVOLUTION.number.into()];
            g.players[1 - seat].trash = vec![FILL.number.into(); 2];
            let mut e = Engine::new(g, &r);
            for event in 0..2 {
                let mut step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                if event == 1 {
                    assert_eq!(
                        step,
                        StepResult::Idle,
                        "second valid deck increase has no second evolution window"
                    );
                }
                for _ in 0..16 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let a = crate::card_test_choices::first_complete_selection(
                        &e.decision().expect("evolution choice").kind,
                    );
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("carrier")
                        .stack_top()
                        .map(String::as_str),
                    Some(INTO.number)
                );
            }
            assert!(
                e.committed().players[seat]
                    .hand
                    .iter()
                    .any(|c| c.as_str() == NEXT_EVOLUTION.number)
            );
            assert_eq!(e.committed().players[1 - seat].deck.len(), 14);
            assert_eq!(e.committed().players[seat].deck.len(), 11);
        }
    }
}
