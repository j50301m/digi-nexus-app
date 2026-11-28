//! EX13-003 Kyaromon / キャロモン — Digi-Egg; yellow; Lv.2; no DP or play cost.
//! Form: In-Training; traits: レッサー型, セイバーズ.
//! Inherited (en): [Your Turn] [Once Per Turn] When your security stack is removed from, this Digimon may digivolve into a Digimon card with [Kentaurosmon] in its name or the [Holy Beast] trait in the hand with the cost reduced by 1.
//! Inherited (ja): 【自分のターン】[ターン1回]自分のセキュリティが減ったとき、このデジモンを手札の名称に「スレイプモン」を含むか特徴「聖獣型」を持つデジモンカードに支払うコスト-1で進化できる。
//! Inherited (zh-Hant): 【我方回合】［每回合1次］我方安全區卡片減少時，此數碼寶貝可以耗費消耗值-1進化成手牌中名稱包含「八腳馬獸」或擁有「聖獸型」特徵的數碼寶貝卡。
//! Inherited (zh-Hans): 【我方的回合】[每回合1次]当我方的安防卡牌减少时，可以将此数码宝贝以需支付的费用-1进化成手牌中的名称中包含“斯雷普兽”或拥有“圣兽型”特征的数码宝贝卡牌。
//! Effect: none. Security: none. Digivolve requirements: none.
use crate::card_query::catalog::ex13_003 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_003::*;
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::ex13_003::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 1 };
    let candidates = ctx
        .effect_digivolve_candidates(
            &target,
            CardZone::Hand,
            &mode,
            LineScope::PrintedRequirements,
            None,
            &|card| {
                card.is_digimon_card()
                    && (query::KENTAUROSMON.matches(&card) || query::HOLY_BEAST.matches(&card))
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
    number: "EX13-003",
    name: "キャロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::LESSER, TypeTrait::DATA_SQUAD],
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
            "[Your Turn] [Once Per Turn] When your security stack is removed from, this Digimon may digivolve into a Digimon card with [Kentaurosmon] in its name or the [Holy Beast] trait in the hand with the cost reduced by 1.",
            "【自分のターン】[ターン1回]自分のセキュリティが減ったとき、このデジモンを手札の名称に「スレイプモン」を含むか特徴「聖獣型」を持つデジモンカードに支払うコスト-1で進化できる。",
            "【我方回合】［每回合1次］我方安全區卡片減少時，此數碼寶貝可以耗費消耗值-1進化成手牌中名稱包含「八腳馬獸」或擁有「聖獸型」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当我方的安防卡牌减少时，可以将此数码宝贝以需支付的费用-1进化成手牌中的名称中包含“斯雷普兽”或拥有“圣兽型”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                |ctx| matches!(&ctx.event,Event::SecurityRemoved{players,..} if players.contains(&ctx.controller)),
            )),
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
        ..body("T540-003-HOST", "Host", 5)
    };
    static NAME: CardDef = CardDef {
        name: "スレイプモンX抗体",
        colors: &[Color::Yellow],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..body("T540-003-NAME", "Unused", 6)
    };
    static TRAIT: CardDef = CardDef {
        number: "T540-003-TRAIT",
        name: "Holy",
        traits: &[TypeTrait::HOLY_BEAST],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..NAME
    };
    static WRONG: CardDef = CardDef {
        number: "T540-003-WRONG",
        name: "Other",
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..NAME
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-003-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OTHER_DRIVER: CardDef = CardDef {
        number: "T540-003-OTHER",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..DRIVER
    };
    #[test]
    fn only_own_security_removal_on_own_turn_can_evolve_into_either_printed_family() {
        let registry = Registry::new(vec![
            &CARD,
            &HOST,
            &NAME,
            &TRAIT,
            &WRONG,
            &DRIVER,
            &OTHER_DRIVER,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for remove_own in [false, true] {
                    for into in [&NAME, &TRAIT, &WRONG] {
                        for accept in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let mut game = setup(actor);
                            game.players[seat].battle = vec![Instance::new(
                                1,
                                vec![CARD.number.into(), HOST.number.into()],
                            )];
                            let driver = if own_turn == remove_own {
                                &DRIVER
                            } else {
                                &OTHER_DRIVER
                            };
                            game.players[actor]
                                .battle
                                .push(Instance::new(9, vec![driver.number.into()]));
                            game.players[seat].hand = vec![into.number.into()];
                            let mut engine = Engine::new(game, &registry);
                            let step =
                                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                            finish(&mut engine, &registry, step, accept);
                            let evolved =
                                own_turn && remove_own && into.number != WRONG.number && accept;
                            assert_eq!(
                                engine.committed().players[seat].battle[0]
                                    .stack_top()
                                    .map(String::as_str),
                                Some(if evolved { into.number } else { HOST.number })
                            );
                            assert_eq!(
                                engine.committed().players[seat].security.len(),
                                if remove_own { 4 } else { 5 }
                            );
                            assert_eq!(
                                engine.committed().memory,
                                (10 - 2 * i32::from(evolved)) * if actor == 0 { 1 } else { -1 }
                            );
                        }
                    }
                }
            }
        }
    }
}
