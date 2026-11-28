//! EX13-002 DemiVeemon / チビモン — Digi-Egg; blue; Lv.2; no DP or play cost.
//! Form: In-Training; traits: 幼竜型.
//! Inherited (en): [Your Turn] [Once Per Turn] When any of your blue Tamers are played, this Digimon with [Veedramon] in its name may unsuspend.
//! Inherited (ja): 【自分のターン】[ターン1回]青の自分のテイマーが登場したとき、名称に「ブイドラモン」を含むこのデジモンをアクティブにできる。
//! Inherited (zh-Hant): 【我方回合】［每回合1次］我方藍色馴獸師登場時，名稱包含「V龍獸」的此數碼寶貝可置為活動狀態。
//! Inherited (zh-Hans): 【我方的回合】[每回合1次]当我方的蓝色驯兽师登场时，可以将名称中包含“V龙兽”的此数码宝贝转换为活跃状态。
//! Effect: none. Security: none. Digivolve requirements: none.
use crate::card_query::catalog::ex13_002 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_002::*;
fn unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !top_card_def(ctx.game, ctx.registry, &iid)
        .is_some_and(|card| query::VEEDRAMON.matches(&card))
    {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND, |_| {
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-002",
    name: "チビモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::BABY_DRAGON],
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
            "[Your Turn] [Once Per Turn] When any of your blue Tamers are played, this Digimon with [Veedramon] in its name may unsuspend.",
            "【自分のターン】[ターン1回]青の自分のテイマーが登場したとき、名称に「ブイドラモン」を含むこのデジモンをアクティブにできる。",
            "【我方回合】［每回合1次］我方藍色馴獸師登場時，名稱包含「V龍獸」的此數碼寶貝可置為活動狀態。",
            "【我方的回合】[每回合1次]当我方的蓝色驯兽师登场时，可以将名称中包含“V龙兽”的此数码宝贝转换为活跃状态。",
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
                            .is_some_and(|facts| facts.colors.contains(&Color::Blue))
                })
            })),
            run: unsuspend,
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
        colors: &[Color::Blue],
        ..body("T540-002-HOST", "ブイドラモン", 3)
    };
    static OTHER: CardDef = CardDef {
        number: "T540-002-OTHER",
        name: "Other",
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..HOST
    };
    static BLUE: CardDef = CardDef {
        number: "T540-002-BLUE",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T540-002-RED",
        colors: &[Color::Red],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..BLUE
    };
    #[test]
    fn only_own_turn_blue_tamer_play_unsuspends_a_veedramon_name_host() {
        let registry = Registry::new(vec![&CARD, &HOST, &OTHER, &BLUE, &RED, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for blue in [false, true] {
                    for matching in [false, true] {
                        for accept in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let mut game = setup(actor);
                            let host = if matching { &HOST } else { &OTHER };
                            game.players[seat].battle = vec![
                                Instance::new(1, vec![CARD.number.into(), host.number.into()])
                                    .with_suspended(true),
                            ];
                            game.players[actor].hand =
                                vec![if blue { BLUE.number } else { RED.number }.into()];
                            let mut engine = Engine::new(game, &registry);
                            let step = input(
                                &mut engine,
                                &registry,
                                Ok(Action::PlayFromHand {
                                    player: actor,
                                    idx: 0,
                                }),
                            );
                            finish(&mut engine, &registry, step, accept);
                            assert_eq!(
                                engine.committed().players[seat].battle[0].suspended,
                                !(own_turn && blue && matching && accept)
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn a_second_tamer_play_does_not_reuse_the_same_inherited_box() {
        let registry = Registry::new(vec![&CARD, &HOST, &BLUE, &FILL, &SEC]);
        for seat in 0..2 {
            let mut game = setup(seat);
            game.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into(), HOST.number.into()]).with_suspended(true),
            ];
            game.players[seat].hand = vec![BLUE.number.into(); 2];
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert!(!engine.committed().players[seat].battle[0].suspended);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step, true);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut engine, &registry, step, true);
            assert!(engine.committed().players[seat].battle[0].suspended);
        }
    }
}
