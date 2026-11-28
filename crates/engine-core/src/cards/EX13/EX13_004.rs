//! EX13-004 DemiMeramon / プチメラモン — Digi-Egg; yellow; Lv.2; no DP or play cost.
//! Form: In-Training; traits: 火炎型.
//! Inherited (en): [When Attacking] [Once Per Turn] This Digimon may digivolve into a Digimon card with [Witchelny] in its text in the hand with the cost reduced by 1. If this effect digivolved, trash your top security card.
//! Inherited (ja): 【アタック時】[ターン1回]このデジモンを手札の「ウィッチェルニー」の記述があるデジモンカードに支払うコスト-1で進化できる。この効果で進化したなら、自分のセキュリティを上から1枚破棄する。
//! Inherited (zh-Hant): 【攻擊時】［每回合1次］此數碼寶貝可以耗費消耗值-1進化成手牌中有記載「威徹爾尼」的數碼寶貝卡。若以此效果進化，從我方安全區最上面廢除1張卡片。
//! Inherited (zh-Hans): 【攻击时】[每回合1次]可以将此数码宝贝以需支付的费用-1进化成手牌中记述有“威彻尔尼”的数码宝贝卡牌。若通过此效果进化，则丢弃我方安防区最上方的1张卡牌。
//! Effect: none. Security: none. Digivolve requirements: none.
//! Q&A: Q7217, Q7218, Q7219, Q7220.
use crate::card_query::catalog::ex13_004 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_004::*;
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::ex13_004::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 1 };
    let candidates = ctx
        .effect_digivolve_candidates(
            &target,
            CardZone::Hand,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &|card| card.is_digimon_card() && (query::WITCHELNY.matches(&card)),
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
        Ok(Outcome::then_sequence(ops, |ctx, applied| {
            Ok(if applied.took_effect(0) {
                Outcome::Sequence(vec![Op::TrashSecurityTop {
                    player: ctx.controller,
                    n: 1,
                }])
            } else {
                Outcome::Nothing
            })
        }))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-004",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターン1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] This Digimon may digivolve into a Digimon card with [Witchelny] in its text in the hand with the cost reduced by 1. If this effect digivolved, trash your top security card.",
            "【アタック時】[ターン1回]このデジモンを手札の「ウィッチェルニー」の記述があるデジモンカードに支払うコスト-1で進化できる。この効果で進化したなら、自分のセキュリティを上から1枚破棄する。",
            "【攻擊時】［每回合1次］此數碼寶貝可以耗費消耗值-1進化成手牌中有記載「威徹爾尼」的數碼寶貝卡。若以此效果進化，從我方安全區最上面廢除1張卡片。",
            "【攻击时】[每回合1次]可以将此数码宝贝以需支付的费用-1进化成手牌中记述有“威彻尔尼”的数码宝贝卡牌。若通过此效果进化，则丢弃我方安防区最上方的1张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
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
        colors: &[Color::Yellow],
        ..body("T540-004-HOST", "Host", 3)
    };
    static INTO: CardDef = CardDef {
        name: "Witchelny",
        colors: &[Color::Yellow],
        traits: &[TypeTrait::WITCHELNY],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: ctx.game.security_len(ctx.controller).min(255) as u8,
                    }]))
                },
            },
        )],
        ..body("T540-004-INTO", "Unused", 4)
    };
    static WRONG: CardDef = CardDef {
        number: "T540-004-WRONG",
        name: "Other",
        traits: &[],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..INTO
    };
    #[test]
    fn an_actual_attack_evolves_before_security_trash_and_only_then_runs_when_digivolving() {
        let registry = Registry::new(vec![&CARD, &HOST, &INTO, &WRONG, &FILL, &SEC]);
        for seat in 0..2 {
            for security in [0, 3] {
                for matching in [false, true] {
                    for accept in [false, true] {
                        let into = if matching { &INTO } else { &WRONG };
                        let mut game = setup(seat);
                        game.players[seat].security =
                            vec![SecCard::down(SEC.number.into()); security];
                        game.players[seat].battle = vec![Instance::new(
                            1,
                            vec![CARD.number.into(), HOST.number.into()],
                        )];
                        game.players[seat].hand = vec![into.number.into()];
                        let mut engine = Engine::new(game, &registry);
                        let step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        finish(&mut engine, &registry, step, accept);
                        let evolved = matching && accept;
                        let final_security = if evolved {
                            security.saturating_sub(1)
                        } else {
                            security
                        };
                        assert_eq!(
                            engine.committed().players[seat].battle[0]
                                .stack_top()
                                .map(String::as_str),
                            Some(if evolved { into.number } else { HOST.number })
                        );
                        assert_eq!(
                            engine.committed().players[seat].security.len(),
                            final_security
                        );
                        assert_eq!(
                            engine.committed().players[seat].hand.len(),
                            if evolved { 1 + final_security } else { 1 }
                        );
                        assert_eq!(engine.committed().players[1 - seat].security.len(), 4);
                        assert_eq!(
                            engine.committed().memory,
                            (10 - 2 * i32::from(evolved)) * if seat == 0 { 1 } else { -1 }
                        );
                    }
                }
            }
        }
    }
}
