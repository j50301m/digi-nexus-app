//! EX13-005 Bebydomon / ベビドモン — Digi-Egg; green; Lv.2; no DP or play cost.
//! Form: In-Training; traits: 幼竜型.
//! Inherited (en): [When Attacking] [Once Per Turn] You may play or use 1 card with [Dracomon] or [Examon] in its text from your hand with the cost reduced by 1.
//! Inherited (ja): 【アタック時】[ターン1回]自分の手札から、「ドラコモン」/「エグザモン」の記述があるカード1枚を支払うコスト-1で登場/使用できる。
//! Inherited (zh-Hant): 【攻擊時】［每回合1次］從我方手牌中，1張有記載「天龍獸」/「艾克薩獸」的卡片耗費消耗值-1即可登場/使用。
//! Inherited (zh-Hans): 【攻击时】[每回合1次]可以从我方的手牌中，以需支付的费用-1登场/使用1张记述有“龙仔兽”/“艾可萨兽”的卡牌。
//! Effect: none. Security: none. Digivolve requirements: none.
//! Q&A: Q7221, Q7222.
use crate::card_query::catalog::ex13_005 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_005::*;
fn play_or_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOrUse,
        |card| query::DRACOMON_EXAMON.matches(&card),
        1,
        &GATE,
        &PICK,
    )?;
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX13-005",
    name: "ベビドモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::BABY_DRAGON],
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
            "[When Attacking] [Once Per Turn] You may play or use 1 card with [Dracomon] or [Examon] in its text from your hand with the cost reduced by 1.",
            "【アタック時】[ターン1回]自分の手札から、「ドラコモン」/「エグザモン」の記述があるカード1枚を支払うコスト-1で登場/使用できる。",
            "【攻擊時】［每回合1次］從我方手牌中，1張有記載「天龍獸」/「艾克薩獸」的卡片耗費消耗值-1即可登場/使用。",
            "【攻击时】[每回合1次]可以从我方的手牌中，以需支付的费用-1登场/使用1张记述有“龙仔兽”/“艾可萨兽”的卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: play_or_use,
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
        colors: &[Color::Green],
        ..body("T540-005-HOST", "Host", 3)
    };
    static RECRUIT: CardDef = CardDef {
        name: "ドラコモン",
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..body("T540-005-RECRUIT", "Unused", 3)
    };
    static TAMER: CardDef = CardDef {
        number: "T540-005-TAMER",
        card_type: CardType::Tamer,
        level: CardDef::EMPTY.level,
        dp: CardDef::EMPTY.dp,
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..RECRUIT
    };
    static OPTION: CardDef = CardDef {
        number: "T540-005-OPTION",
        card_type: CardType::Option,
        effects: &[Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::Process(|ctx, _| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            }),
        })],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        level: CardDef::EMPTY.level,
        dp: CardDef::EMPTY.dp,
        ..RECRUIT
    };
    static WRONG: CardDef = CardDef {
        number: "T540-005-WRONG",
        name: "Other",
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..OPTION
    };
    static RED: CardDef = CardDef {
        number: "T540-005-RED",
        colors: &[Color::Red],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..OPTION
    };
    static DUAL: CardDef = CardDef {
        number: "T540-005-DUAL",
        play_cost: CardDef::EMPTY.play_cost,
        properties: &[Property::ArtsDigivolve],
        dual: Some(DualSide {
            name: "Test use",
            colors: &[Color::Green],
            use_cost: CardNumber::new(3),
            option_effect: &[Effect::staged_option_use(StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::Process(|ctx, _| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                }),
            })],
        }),
        assembly: None,
        burst: None,
        link: None,
        ..RECRUIT
    };
    #[test]
    fn real_attack_can_play_or_use_the_text_card_at_minus_one_without_waiving_option_colors() {
        let registry = Registry::new(vec![
            &CARD, &HOST, &RECRUIT, &TAMER, &OPTION, &WRONG, &RED, &DUAL, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for target in [&RECRUIT, &TAMER, &OPTION, &DUAL, &WRONG, &RED] {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![Instance::new(
                        1,
                        vec![CARD.number.into(), HOST.number.into()],
                    )];
                    game.players[seat].hand = vec![target.number.into()];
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
                    let applied =
                        accept && target.number != WRONG.number && target.number != RED.number;
                    let used = target.card_type == CardType::Option || target.dual.is_some();
                    assert_eq!(
                        engine.committed().players[seat].hand.len(),
                        usize::from(!applied)
                    );
                    assert_eq!(
                        engine.committed().players[seat]
                            .trash
                            .iter()
                            .any(|c| c == target.number),
                        applied && used
                    );
                    assert_eq!(
                        engine.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().is_some_and(|c| c == target.number)),
                        applied && !used
                    );
                    assert_eq!(
                        engine.committed().memory,
                        (10 - if applied { 2 - i32::from(used) } else { 0 })
                            * if seat == 0 { 1 } else { -1 }
                    );
                    assert_eq!(engine.committed().players[1 - seat].security.len(), 4);
                }
            }
        }
    }
}
