//! BT26-053 Wolvermon / ウルヴァモン — digimon; black; Lv.4; DP 5000; play cost 5.
//! Form: 成熟期; Attribute: ワクチン種; Traits: サイボーグ型 / グローイングドーン / ビートブレイク.
//! Digivolve: [{"colors": ["black"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Glowing Dawn] trait: Cost 2
//! ＜Blocker＞[All Turns] [Once Per Turn] When attack targets change, by trashing the bottom face-down card from under any of your Tamers, you may use 1 Option card with the [Glowing Dawn] trait and a use cost of 4 or less from your hand without paying the cost.
//! inherited_effect (en): ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.3:コスト2
//! ≪ブロッカー≫【お互いのターン】[ターン1回]アタックの対象が変更されたとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分の手札から、特徴「グローイングドーン」を持つ使用コスト4以下のオプションカード1枚をコストを支払わず使用できる。
//! inherited_effect (ja): ≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「灼熱黎明」特徵Lv.3:消耗值2《格擋》【雙方回合】［每回合1次］攻擊對象變更時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，並從我方手牌中，1張擁有「灼熱黎明」特徵使用消耗值4以下的行動卡不需耗費消耗值即可使用。
//! inherited_effect (zh-Hant): 《格擋》（此數碼寶貝在格擋時間可以進行格擋）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“光辉黎明”特征的Lv.3：费用2
//! 《阻挡者》
//! 【双方的回合】[每回合1次]当攻击对象被变更时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的手牌中，不支付费用使用1张拥有“光辉黎明”特征且费用不高于4的选项卡牌。
//! inherited_effect (zh-Hans): 《阻挡者》（此数码宝贝在阻挡时点中可以进行阻挡）
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_053 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_053::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut ops = vec![];
        free_option_use_step(
            ctx,
            FreeOptionSources::Hand,
            &mut ops,
            |d| {
                query::GD.matches(&d)
                    && ctx
                        .option_use_cost(ctx.controller, CardZone::Hand, &d)
                        .at_most(4)
            },
            &USE,
        )?;
        Ok(ops_or_nothing(ops))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-053",
    name: "ウルヴァモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::CYBORG,
        TypeTrait::GLOWING_DAWN,
        TypeTrait::BEATBREAK,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["グローイングドーン"],
            level: Some(3),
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
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change, by trashing the bottom face-down card from under any of your Tamers, you may use 1 Option card with the [Glowing Dawn] trait and a use cost of 4 or less from your hand without paying the cost.",
                "【お互いのターン】[ターン1回]アタックの対象が変更されたとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分の手札から、特徴「グローイングドーン」を持つ使用コスト4以下のオプションカード1枚をコストを支払わず使用できる。",
                "【雙方回合】［每回合1次］攻擊對象變更時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，並從我方手牌中，1張擁有「灼熱黎明」特徵使用消耗值4以下的行動卡不需耗費消耗值即可使用。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的手牌中，不支付费用使用1张拥有“光辉黎明”特征且费用不高于4的选项卡牌。",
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
    effects: &[Effect::staged(
        When::TargetSwitched,
        StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &PAY,
        },
    )],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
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
    static FILL: CardDef = CardDef {
        number: "T539-053-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T539-053-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T539-053-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(turn: Pid) -> Game {
        let mut g = Game::new();
        g.turn = turn;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if turn == 0 { 5 } else { -5 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(TAMER.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual decision");
            let a = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![1])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static ATTACKER: CardDef = CardDef {
        number: "T539-053-ATK",
        name: "Attacker",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static SWITCHER: CardDef = CardDef {
        number: "T539-053-SWITCH",
        name: "Switcher",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
                        target: AttackTarget::Digimon(ctx.game.test_reference(1)),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPTION_FOUR: CardDef = CardDef {
        number: "T539-053-O4",
        name: "Option4",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        traits: &[TypeTrait::GLOWING_DAWN],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static OPTION_FIVE: CardDef = CardDef {
        number: "T539-053-O5",
        name: "Option5",
        play_cost: CardNumber::new(5),
        card_type: CardType::Option,
        colors: &[Color::Black],
        traits: &[TypeTrait::GLOWING_DAWN],
        effects: OPTION_FOUR.effects,
        ..CardDef::EMPTY
    };
    static DIGIMON_FOUR: CardDef = CardDef {
        number: "T539-053-D4",
        name: "Digimon4",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        traits: &[TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_block_pays_one_stored_card_and_uses_only_a_matching_option_at_most_four() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &TAMER,
            &ATTACKER,
            &OPTION_FOUR,
            &OPTION_FIVE,
            &DIGIMON_FOUR,
        ]);
        for seat in 0..2 {
            for stored in [0, 1] {
                for accept in [false, true] {
                    for option in [OPTION_FOUR.number, OPTION_FIVE.number, DIGIMON_FOUR.number] {
                        let mut g = setup(1 - seat);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![CARD.number.into()]),
                            Instance::new(2, vec![TAMER.number.into()])
                                .with_stored_facedown(vec![FILL.number.into(); stored]),
                        ];
                        g.players[seat].hand = vec![option.into()];
                        g.players[1 - seat].battle =
                            vec![Instance::new(20, vec![ATTACKER.number.into()])];
                        let mut e = Engine::new(g, &r);
                        let step = input(
                            &mut e,
                            &r,
                            Ok(Action::Attack {
                                attacker: 20,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        finish(&mut e, &r, step, accept);
                        let paid = stored == 1 && accept;
                        let used = paid && option == OPTION_FOUR.number;
                        assert!(e.committed().players[1 - seat].battle.is_empty());
                        assert!(e.committed().players[seat].battle[0].suspended);
                        assert_eq!(
                            e.committed().players[seat].battle[1].face_down_ids().len(),
                            stored - usize::from(paid)
                        );
                        assert_eq!(e.committed().players[seat].hand.len(), usize::from(!used));
                        assert_eq!(
                            e.committed().players[seat]
                                .trash
                                .iter()
                                .filter(|c| c.as_str() == option)
                                .count(),
                            usize::from(used)
                        );
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 {
                                -5 + i32::from(used)
                            } else {
                                5 - i32::from(used)
                            }
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn two_actual_target_changes_use_the_shared_once_limit_and_buried_card_does_not_trigger() {
        let r = Registry::new(vec![&CARD, &FILL, &TAMER, &HOST, &SWITCHER, &OPTION_FOUR]);
        for seat in 0..2 {
            for buried in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![
                    Instance::new(
                        1,
                        if buried {
                            vec![CARD.number.into(), HOST.number.into()]
                        } else {
                            vec![CARD.number.into()]
                        },
                    ),
                    Instance::new(2, vec![TAMER.number.into()])
                        .with_stored_facedown(vec![FILL.number.into(); 2]),
                ];
                g.players[seat].hand = vec![OPTION_FOUR.number.into(); 2];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![SWITCHER.number.into()]),
                    Instance::new(21, vec![SWITCHER.number.into()]),
                ];
                let mut e = Engine::new(g, &r);
                for attacker in [20, 21] {
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker,
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    finish(&mut e, &r, step, true);
                }
                assert!(e.committed().players[1 - seat].battle.is_empty());
                assert_eq!(
                    e.committed().players[seat].battle[1].face_down_ids().len(),
                    if buried { 2 } else { 1 }
                );
                assert_eq!(
                    e.committed().players[seat].hand.len(),
                    if buried { 2 } else { 1 }
                );
                assert_eq!(e.committed().players[seat].security.len(), 5);
            }
        }
    }
    #[test]
    fn printed_inherited_blocker_blocks_in_a_real_attack() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &ATTACKER, &TAMER]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![ATTACKER.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert!(e.committed().players[seat].battle[0].suspended);
            assert_eq!(e.committed().players[seat].security.len(), 5);
        }
    }
}
