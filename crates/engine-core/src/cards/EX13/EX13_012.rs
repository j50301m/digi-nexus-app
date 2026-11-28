//! EX13-012 SaviorHuckmon / セイバーハックモン — digimon; red / white; Lv.5; DP 7000; play cost 7.
//! Form: Ultimate; Attribute: Data; Traits: 竜人型.
//! Digivolve: [{"colors": ["red"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[Huckmon] in text: Cost 3
//! ＜Alliance＞[When Digivolving] [When Attacking] [Once Per Turn] You may play or use 1 white card with [Huckmon] in its text from your hand with the cost reduced by 3.
//! inherited_effect (en): ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ハックモン」の記述があるLv.4:コスト3
//! ≪連携≫【進化時】【アタック時】[ターン1回]自分の手札から、「ハックモン」の記述がある白のカード1枚を支払うコスト-3で登場/使用できる。
//! inherited_effect (ja): ≪連携≫（このデジモンがアタックしたとき、他の自分のデジモン1体をレストさせることで、アタック終了まで、このデジモンにレストさせたデジモンのDPをプラスし、≪Sアタック+1≫を得る）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「哈克獸」Lv.4:消耗值3《聯手》【進化時】【攻擊時】［每回合1次］從我方手牌中，1張有記載「哈克獸」白色的卡片耗費消耗值-3即可登場/使用。
//! inherited_effect (zh-Hant): 《聯手》(此數碼寶貝攻擊時，使我方1隻其他的數碼寶貝休息，在攻擊結束前，休息的數碼寶貝DP值會加在此數碼寶貝上，並獲得《S攻擊+1》)
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“哈克兽”的Lv.4：费用3
//! 《联协》
//! 【进化时】【攻击时】[每回合1次]可以从我方的手牌中，以需支付的费用-3登场/使用1张记述有“哈克兽”的白色卡牌。
//! inherited_effect (zh-Hans): 《联协》（当此数码宝贝进行攻击时，可将我方的另1只数码宝贝转换为休息状态，直到攻击结束为止，此数码宝贝增加被转换为休息状态的数码宝贝的DP，并获得《安防攻击+1》效果）
//! security_effect (zh-Hans): none
//! Q&A: Q7236, Q7237.
use crate::card_query::catalog::ex13_012 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_012::*;
fn play_or_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = vec![];
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOrUse,
        |card| card.has_color(Color::White) && query::HUCKMON.matches(&card),
        3,
        &GATE,
        &PICK,
    )?;
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}
static PLAY_USE: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: play_or_use,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-012",
    name: "セイバーハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::White],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Data,
    traits: &[TypeTrait::DRAGONKIN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            in_text: Some(TextToken::Huckmon),
            cost: 3,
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
            text: PromptText::new("＜Alliance＞", "≪連携≫", "《聯手》", "《联协》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may play or use 1 white card with [Huckmon] in its text from your hand with the cost reduced by 3.",
                "【進化時】【アタック時】[ターン1回]自分の手札から、「ハックモン」の記述がある白のカード1枚を支払うコスト-3で登場/使用できる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中，1張有記載「哈克獸」白色的卡片耗費消耗值-3即可登場/使用。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌中，以需支付的费用-3登场/使用1张记述有“哈克兽”的白色卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)",
                "≪連携≫（このデジモンがアタックしたとき、他の自分のデジモン1体をレストさせることで、アタック終了まで、このデジモンにレストさせたデジモンのDPをプラスし、≪Sアタック+1≫を得る）",
                "《聯手》(此數碼寶貝攻擊時，使我方1隻其他的數碼寶貝休息，在攻擊結束前，休息的數碼寶貝DP值會加在此數碼寶貝上，並獲得《S攻擊+1》)",
                "《联协》（当此数码宝贝进行攻击时，可将我方的另1只数码宝贝转换为休息状态，直到攻击结束为止，此数码宝贝增加被转换为休息状态的数码宝贝的DP，并获得《安防攻击+1》效果）",
            ),
        },
    ],
    effects: &[
        PLAY_USE.at(When::WhenDigivolving),
        PLAY_USE.at(When::WhenAttacking),
    ],
    properties: &[Property::Alliance],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Unmarked,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Alliance)],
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
        ..body("T540-012-SOURCE", "ハックモン", 4)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-012-HOST", "Host", 6)
    };
    static RECRUIT: CardDef = CardDef {
        colors: &[Color::White],
        play_cost: CardNumber::new(4),
        ..body("T540-012-RECRUIT", "ハックモン", 3)
    };
    static RED: CardDef = CardDef {
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        ..body("T540-012-RED", "ハックモン", 3)
    };
    static WRONG: CardDef = CardDef {
        colors: &[Color::White],
        play_cost: CardNumber::new(4),
        ..body("T540-012-WRONG", "Other", 3)
    };
    static OPTION: CardDef = CardDef {
        number: "T540-012-OPTION",
        name: "ハックモン",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(4),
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
        ..CardDef::EMPTY
    };
    #[test]
    fn real_special_digivolution_plays_or_uses_only_white_huckmon_text_and_shares_its_attack_once_limit()
     {
        let registry = Registry::new(vec![
            &CARD, &SOURCE, &RECRUIT, &RED, &WRONG, &OPTION, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for target in [&RECRUIT, &RED, &WRONG, &OPTION] {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                    game.players[seat].hand = vec![
                        CARD.number.into(),
                        target.number.into(),
                        target.number.into(),
                    ];
                    let mut engine = Engine::new(game, &registry);
                    let step = input(
                        &mut engine,
                        &registry,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }),
                    );
                    finish(&mut engine, &registry, step, accept);
                    let applied = accept
                        && (target.number == RECRUIT.number || target.number == OPTION.number);
                    let used = target.number == OPTION.number;
                    assert_eq!(
                        engine.committed().players[seat]
                            .hand
                            .iter()
                            .filter(|c| *c == target.number)
                            .count(),
                        if applied { 1 } else { 2 }
                    );
                    assert_eq!(
                        engine.committed().memory,
                        (7 - if applied { 1 - i32::from(used) } else { 0 })
                            * if seat == 0 { 1 } else { -1 }
                    );
                    if applied {
                        let step = input(
                            &mut engine,
                            &registry,
                            Ok(Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        finish(&mut engine, &registry, step, true);
                        assert_eq!(
                            engine.committed().players[seat]
                                .hand
                                .iter()
                                .filter(|c| *c == target.number)
                                .count(),
                            1
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn actual_attacks_use_alliance_from_top_or_inherited_and_declining_preserves_the_ally() {
        let registry = Registry::new(vec![&CARD, &HOST, &RECRUIT, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                for accept in [false, true] {
                    let mut game = setup(seat);
                    game.players[seat].battle = vec![
                        Instance::new(
                            1,
                            if inherited {
                                vec![CARD.number.into(), HOST.number.into()]
                            } else {
                                vec![CARD.number.into()]
                            },
                        ),
                        Instance::new(2, vec![RECRUIT.number.into()]),
                    ];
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
                        engine.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .unwrap()
                            .suspended,
                        accept
                    );
                    assert_eq!(
                        engine.committed().players[1 - seat].security.len(),
                        if accept { 3 } else { 4 }
                    );
                }
            }
        }
    }
    #[test]
    fn remaining_printed_timings_execute_through_public_inputs() {
        crate::state_selection_test_support::printed_timing_route(
            &CARD,
            crate::EffectTiming::WhenAttacking,
        );
    }
}
