//! EX13-050 Bokomon / ボコモン — digimon; black; Lv.3; DP 1000; play cost 3.
//! Form: Rookie; Attribute: Vaccine; Traits: 突然変異型.
//! Digivolve: [{"colors": ["black"], "cost": 0, "level": 2}].
//! effect (en): [All Turns] Players can't gain memory other than by Tamer effects.
//! inherited_effect (en): ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! security_effect (en): none
//! effect (ja): 【お互いのターン】お互いはテイマーの効果以外でメモリーをプラスできない。
//! inherited_effect (ja): ≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）
//! security_effect (ja): none
//! effect (zh-Hant): 【雙方回合】雙方除了馴獸師的效果以外，無法增加記憶體。
//! inherited_effect (zh-Hant): 《格擋》（此數碼寶貝在格擋時間可以進行格擋）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【双方的回合】双方无法通过驯兽师效果以外的方式增加内存值。
//! inherited_effect (zh-Hans): 《阻挡者》（此数码宝贝在阻挡时点中可以进行阻挡）
//! security_effect (zh-Hans): none
//! Q&A: Q7370, Q7371.
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX13-050",
    name: "ボコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::MUTANT],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Rule(0)],
            id: "main-1",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] Players can't gain memory other than by Tamer effects.",
                "【お互いのターン】お互いはテイマーの効果以外でメモリーをプラスできない。",
                "【雙方回合】雙方除了馴獸師的效果以外，無法增加記憶體。",
                "【双方的回合】双方无法通过驯兽师效果以外的方式增加内存值。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Blocker＞ (This Digimon can block in the blocker timing.)",
                "≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）",
                "《格擋》（此數碼寶貝在格擋時間可以進行格擋）",
                "《阻挡者》（此数码宝贝在阻挡时点中可以进行阻挡）",
            ),
        },
    ],
    effects: &[],
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::MemoryGain,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Unmarked,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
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
        ..body("T541-050-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-050-SEC",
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

    static GAIN: EffectBox = EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        },
    };
    static DIGI_GAIN: CardDef = CardDef {
        effects: &[GAIN.at(When::Main)],
        ..body("T541-050-DIGI-GAIN", "Gainer", 4)
    };
    static TAMER_GAIN: CardDef = CardDef {
        number: "T541-050-TAMER-GAIN",
        card_type: CardType::Tamer,
        effects: &[GAIN.at(When::Main)],
        ..CardDef::EMPTY
    };
    static HYBRID_GAIN: CardDef = CardDef {
        number: "T541-050-HYBRID-GAIN",
        card_type: CardType::Tamer,
        effects: &[GAIN.at(When::Main)],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::treated_as_digimon(3000)],
            },
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_memory_gain_is_symmetric_and_tamer_or_hybrid_sources_remain_exempt() {
        let registry = Registry::new(vec![
            &CARD,
            &DIGI_GAIN,
            &TAMER_GAIN,
            &HYBRID_GAIN,
            &FILL,
            &SEC,
        ]);
        for actor in 0..2 {
            for holder in 0..2 {
                for driver in [&DIGI_GAIN, &TAMER_GAIN, &HYBRID_GAIN] {
                    let mut game = setup(actor);
                    game.memory = if actor == 0 { 3 } else { -3 };
                    game.players[holder]
                        .battle
                        .push(Instance::new(1, vec![CARD.number.into()]));
                    game.players[actor]
                        .battle
                        .push(Instance::new(9, vec![driver.number.into()]));
                    let mut engine = Engine::new(game, &registry);
                    let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(
                        engine.committed().memory,
                        (if driver.number == DIGI_GAIN.number {
                            3
                        } else {
                            5
                        }) * if actor == 0 { 1 } else { -1 }
                    );
                }
            }
        }
    }
    #[test]
    fn the_inherited_blocker_really_stops_a_security_attack() {
        let registry = Registry::new(vec![&CARD, &DIGI_GAIN, &FILL, &SEC]);
        for inherited in [false, true] {
            let mut game = setup(1);
            game.players[0].battle = vec![Instance::new(
                1,
                if inherited {
                    vec![CARD.number.into(), FILL.number.into()]
                } else {
                    vec![FILL.number.into()]
                },
            )];
            game.players[1].battle = vec![Instance::new(20, vec![DIGI_GAIN.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let mut step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            for _ in 0..24 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().unwrap();
                let a = if d.prompt.intent == PickIntent::Block {
                    Answer::Iids(vec![1])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut engine, &registry, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(
                engine.committed().players[0].security.len(),
                if inherited { 5 } else { 4 }
            );
        }
    }
}
