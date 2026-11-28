//! EX13-011 BaoHuckmon / バオハックモン — digimon; red / white; Lv.4; DP 5000; play cost 5.
//! Form: Champion; Attribute: Data; Traits: 恐竜型.
//! Digivolve: [{"colors": ["red"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Huckmon] in text: Cost 2
//! ＜Raid＞[On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Mon] from your hand without paying the cost.
//! inherited_effect (en): [Your Turn] This Digimon gets +2000 DP.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ハックモン」の記述があるLv.3:コスト2
//! ≪突進≫【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、「もん」1枚をコストを支払わず登場できる。
//! inherited_effect (ja): 【自分のターン】このデジモンをDP+2000。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「哈克獸」Lv.3:消耗值2《突進》【登場時】【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「小紋」不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): 【我方回合】此數碼寶貝的DP值+2000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“哈克兽”的Lv.3：费用2
//! 《突进》
//! 【登场时】【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“小纹”。
//! inherited_effect (zh-Hans): 【我方的回合】此数码宝贝的DP+2000。
//! security_effect (zh-Hans): none
//! Q&A: Q7235.
use crate::card_query::catalog::ex13_011 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_011::*;
fn play_mon(ctx: &ActivationCtx) -> RunResult {
    let count = ctx
        .game
        .battle(ctx.controller)
        .filter(|instance| {
            top_card_def(ctx.game, ctx.registry, instance.iid()).is_some_and(|card| card.is_tamer())
        })
        .count();
    if count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], |card| query::MON.matches(&card), &PLAY)
}
static PLAY_MON: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: play_mon,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-011",
    name: "バオハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::White],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::DINOSAUR],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            in_text: Some(TextToken::Huckmon),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Raid＞", "≪突進≫", "《突進》", "《突进》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Mon] from your hand without paying the cost.",
                "【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、「もん」1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「小紋」不需耗費消耗值即可登場。",
                "【登场时】【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“小纹”。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gets +2000 DP.",
                "【自分のターン】このデジモンをDP+2000。",
                "【我方回合】此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[
        PLAY_MON.at(When::OnPlay),
        PLAY_MON.at(When::WhenDigivolving),
    ],
    properties: &[Property::Raid],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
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
            } else if !accept && matches!(decision.kind, DecisionKind::ChooseDigimon { min: 0, .. })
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

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T540-011-SOURCE", "ハックモン", 3)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-011-HOST", "Host", 5)
    };
    static MON: CardDef = CardDef {
        number: "T540-011-MON",
        name: "もん",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static WRONG: CardDef = CardDef {
        number: "T540-011-WRONG",
        name: "Other",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        dp: CardNumber::new(4000),
        ..body("T540-011-ENEMY", "Enemy", 4)
    };
    #[test]
    fn real_play_or_special_text_evolution_free_plays_exact_mon_only_with_at_most_one_own_tamer() {
        let registry = Registry::new(vec![&CARD, &SOURCE, &MON, &WRONG, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for count in 0..3 {
                    for matching in [false, true] {
                        for accept in [false, true] {
                            let mut game = setup(seat);
                            game.players[seat].hand = vec![
                                CARD.number.into(),
                                if matching { MON.number } else { WRONG.number }.into(),
                            ];
                            for n in 0..count {
                                game.players[seat]
                                    .battle
                                    .push(Instance::new(10 + n, vec![WRONG.number.into()]));
                            }
                            game.players[1 - seat].battle = vec![
                                Instance::new(30, vec![WRONG.number.into()]),
                                Instance::new(31, vec![WRONG.number.into()]),
                            ];
                            let action = if evolve {
                                game.players[seat]
                                    .battle
                                    .push(Instance::new(1, vec![SOURCE.number.into()]));
                                Action::Digivolve {
                                    player: seat,
                                    hand_idx: 0,
                                    target: 1,
                                }
                            } else {
                                Action::PlayFromHand {
                                    player: seat,
                                    idx: 0,
                                }
                            };
                            let mut engine = Engine::new(game, &registry);
                            let step = input(&mut engine, &registry, Ok(action));
                            finish(&mut engine, &registry, step, accept);
                            let applied = count <= 1 && matching && accept;
                            assert_eq!(
                                engine.committed().players[seat]
                                    .battle
                                    .iter()
                                    .filter(|i| i.stack_top().is_some_and(|c| c == MON.number))
                                    .count(),
                                usize::from(applied)
                            );
                            assert_eq!(
                                engine.committed().memory,
                                (10 - if evolve { 2 } else { 5 }) * if seat == 0 { 1 } else { -1 }
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn raid_can_switch_a_real_attack_to_the_highest_unsuspended_opponent() {
        let registry = Registry::new(vec![&CARD, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut game = setup(seat);
                game.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                game.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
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
                assert_eq!(
                    engine.committed().players[1 - seat].battle.len(),
                    usize::from(!accept)
                );
                assert_eq!(
                    engine.committed().players[1 - seat].security.len(),
                    if accept { 5 } else { 4 }
                );
            }
        }
    }
    #[test]
    fn the_inherited_two_thousand_changes_actual_battle_only_on_the_owners_turn() {
        let registry = Registry::new(vec![&CARD, &HOST, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for inherited in [false, true] {
                    let actor = if own_turn { seat } else { 1 - seat };
                    let mut game = setup(actor);
                    game.players[seat].battle = vec![
                        Instance::new(
                            1,
                            if inherited {
                                vec![CARD.number.into(), HOST.number.into()]
                            } else {
                                vec![HOST.number.into()]
                            },
                        )
                        .with_suspended(!own_turn),
                    ];
                    game.players[1 - seat].battle =
                        vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(own_turn)];
                    let mut engine = Engine::new(game, &registry);
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Attack {
                            attacker: if own_turn { 1 } else { 20 },
                            target: crate::AttackTargetData::Digimon(if own_turn { 20 } else { 1 }),
                        }),
                    );
                    finish(&mut engine, &registry, step, true);
                    assert_eq!(
                        !engine.committed().players[seat].battle.is_empty(),
                        own_turn && inherited
                    );
                    assert_eq!(
                        !engine.committed().players[1 - seat].battle.is_empty(),
                        !(own_turn && inherited)
                    );
                }
            }
        }
    }
}
