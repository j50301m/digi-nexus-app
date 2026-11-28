//! EX13-001 Gigimon / ギギモン — Digi-Egg; red; Lv.2; no DP or play cost.
//! Form: In-Training; traits: レッサー型.
//! Inherited (en): [Your Turn] [Once Per Turn] When any of your red Tamers are played, this Digimon may digivolve into a Digimon card with [Growlmon] or [Gallantmon] in its name in the hand with the cost reduced by 2.
//! Inherited (ja): 【自分のターン】[ターン1回]赤の自分のテイマーが登場したとき、このデジモンを手札の名称に「グラウモン」/「デュークモン」を含むデジモンカードに支払うコスト-2で進化できる。
//! Inherited (zh-Hant): 【我方回合】［每回合1次］我方紅色馴獸師登場時，此數碼寶貝可以耗費消耗值-2進化成手牌中名稱包含「古拉獸」/「紅蓮騎士獸」的數碼寶貝卡。
//! Inherited (zh-Hans): 【我方的回合】[每回合1次]当我方的红色驯兽师登场时，可以将此数码宝贝以需支付的费用-2进化成手牌中的名称中包含“古拉兽”/“公爵兽”的数码宝贝卡牌。
//! Effect: none. Security: none. Digivolve requirements: none.
use crate::card_query::catalog::ex13_001 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_001::*;
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::ex13_001::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 2 };
    let candidates = ctx
        .effect_digivolve_candidates(
            &target,
            CardZone::Hand,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &|card| {
                card.is_digimon_card()
                    && (query::GROWLMON.matches(&card) || query::GALLANTMON.matches(&card))
            },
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
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }];
        Ok(Outcome::Sequence(ops))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-001",
    name: "ギギモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::LESSER],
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
            "[Your Turn] [Once Per Turn] When any of your red Tamers are played, this Digimon may digivolve into a Digimon card with [Growlmon] or [Gallantmon] in its name in the hand with the cost reduced by 2.",
            "【自分のターン】[ターン1回]赤の自分のテイマーが登場したとき、このデジモンを手札の名称に「グラウモン」/「デュークモン」を含むデジモンカードに支払うコスト-2で進化できる。",
            "【我方回合】［每回合1次］我方紅色馴獸師登場時，此數碼寶貝可以耗費消耗值-2進化成手牌中名稱包含「古拉獸」/「紅蓮騎士獸」的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当我方的红色驯兽师登场时，可以将此数码宝贝以需支付的费用-2进化成手牌中的名称中包含“古拉兽”/“公爵兽”的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                ctx.event.tamer_plays().any(|play| {
                    play.player == ctx.controller
                        && play
                            .facts
                            .as_ref()
                            .is_some_and(|facts| facts.colors.contains(&Color::Red))
                })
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
                Answer::Number(options.len() as i32)
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    static HOST: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-001-HOST", "Host", 3)
    };
    static INTO: CardDef = CardDef {
        name: "グラウモン",
        colors: &[Color::Red],
        level: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T540-001-INTO", "Unused", 4)
    };
    static NEXT: CardDef = CardDef {
        name: "メガログラウモン",
        colors: &[Color::Red],
        level: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T540-001-NEXT", "Unused", 5)
    };
    static RED: CardDef = CardDef {
        number: "T540-001-RED",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T540-001-BLUE",
        colors: &[Color::Blue],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..RED
    };
    #[test]
    fn actual_red_tamer_play_evolves_only_the_own_turn_inherited_host_and_pays_the_discount() {
        let registry = Registry::new(vec![&CARD, &HOST, &INTO, &NEXT, &RED, &BLUE, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for red in [false, true] {
                    for inherited in [false, true] {
                        for accept in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let mut game = setup(actor);
                            game.players[seat].battle = vec![Instance::new(
                                1,
                                if inherited {
                                    vec![CARD.number.into(), HOST.number.into()]
                                } else {
                                    vec![HOST.number.into()]
                                },
                            )];
                            if !inherited {
                                game.players[seat].breeding =
                                    vec![Instance::new(2, vec![CARD.number.into()])];
                            }
                            game.players[seat].hand = vec![INTO.number.into()];
                            game.players[actor]
                                .hand
                                .push(if red { RED.number } else { BLUE.number }.into());
                            let hand_idx = game.players[actor].hand.len() - 1;
                            let mut engine = Engine::new(game, &registry);
                            let step = input(
                                &mut engine,
                                &registry,
                                Ok(Action::PlayFromHand {
                                    player: actor,
                                    idx: hand_idx,
                                }),
                            );
                            finish(&mut engine, &registry, step, accept);
                            let evolved = own_turn && red && inherited && accept;
                            assert_eq!(
                                engine.committed().players[seat].battle[0]
                                    .stack_top()
                                    .map(String::as_str),
                                Some(if evolved { INTO.number } else { HOST.number })
                            );
                            assert_eq!(
                                engine.committed().memory,
                                (10 - 1 - i32::from(evolved)) * if actor == 0 { 1 } else { -1 }
                            );
                            assert_eq!(engine.committed().used_counts().is_empty(), !evolved);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn the_inherited_once_limit_stops_a_second_matching_tamer_and_does_not_ignore_lines() {
        let registry = Registry::new(vec![&CARD, &HOST, &INTO, &NEXT, &RED, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            game.players[seat].hand = vec![NEXT.number.into(), RED.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 1,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert_eq!(
                engine.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(HOST.number)
            );
            let mut game = setup(seat);
            game.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            game.players[seat].hand = vec![
                INTO.number.into(),
                NEXT.number.into(),
                RED.number.into(),
                RED.number.into(),
            ];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 2,
                }),
            );
            finish(&mut engine, &registry, step, true);
            let index = engine.committed().players[seat]
                .hand
                .iter()
                .position(|c| c == RED.number)
                .unwrap();
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: index,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert_eq!(
                engine.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(INTO.number)
            );
            assert!(
                engine.committed().players[seat]
                    .hand
                    .iter()
                    .any(|c| c == NEXT.number)
            );
        }
    }
}
