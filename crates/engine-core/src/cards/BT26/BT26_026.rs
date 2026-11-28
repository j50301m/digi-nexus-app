//! BT26-026 Cougarmon / クーガモン — digimon; yellow; Lv.4; DP 4000; play cost 4.
//! Form: 成熟期; Attribute: ウィルス種; Traits: 哺乳類型 / グローイングドーン / ビートブレイク.
//! Digivolve: [{"colors": ["yellow"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Glowing Dawn] trait: Cost 2
//! ＜Barrier＞[When Attacking] [Once Per Turn] By trashing the bottom face-down card from under any of your Tamers or your top security card, you may use 1 Option card with the [Glowing Dawn] trait from your hand with the cost reduced by 2.
//! inherited_effect (en): ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.3:コスト2
//! ≪防壁≫【アタック時】[ターン1回]自分のテイマーの下にある裏向きのカードを下から1枚か、自分のセキュリティを上から1枚破棄することで、自分の手札から、特徴「グローイングドーン」を持つオプションカード1枚を支払うコスト-2で使用できる。
//! inherited_effect (ja): ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「灼熱黎明」特徵Lv.3:消耗值2《壁壘》【攻擊時】［每回合1次］從最下面廢除1張我方馴獸師下面背面朝上的卡片、或從我方安全區最上面廢除1張卡片，從我方手牌中，1張擁有「灼熱黎明」特徵的行動卡耗費消耗值-2即可使用。
//! inherited_effect (zh-Hant): 《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“光辉黎明”特征的Lv.3：费用2
//! 《屏障》
//! 【攻击时】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，或可丢弃我方安防区最上方的1张卡牌，并可以从我方的手牌中，以需支付的费用-2使用1张拥有“光辉黎明”特征的选项卡牌。
//! inherited_effect (zh-Hans): 《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_026 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_026::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::Either {
        first: (
            &STORED,
            AlternativeCost::TrashOwnTamerStored {
                count: StoredAlternativeCount::One,
            },
        ),
        second: (&SECURITY, AlternativeCost::TrashOwnSecurityTop),
        prompt: &PAYMENT,
    },
    benefit: &EffectStage::Process(|ctx, _| {
        let mut ops = vec![];
        play_or_use_discounted_step(
            ctx,
            &mut ops,
            PlayUsePermission::UseOnly,
            |d| query::GLOWING_DAWN.matches(&d),
            2,
            &USE,
        )?;
        Ok(ops_or_nothing(ops))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-026",
    name: "クーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::MAMMAL,
        TypeTrait::GLOWING_DAWN,
        TypeTrait::BEATBREAK,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
            text: PromptText::new("＜Barrier＞", "≪防壁≫", "《壁壘》", "《屏障》"),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By trashing the bottom face-down card from under any of your Tamers or your top security card, you may use 1 Option card with the [Glowing Dawn] trait from your hand with the cost reduced by 2.",
                "【アタック時】[ターン1回]自分のテイマーの下にある裏向きのカードを下から1枚か、自分のセキュリティを上から1枚破棄することで、自分の手札から、特徴「グローイングドーン」を持つオプションカード1枚を支払うコスト-2で使用できる。",
                "【攻擊時】［每回合1次］從最下面廢除1張我方馴獸師下面背面朝上的卡片、或從我方安全區最上面廢除1張卡片，從我方手牌中，1張擁有「灼熱黎明」特徵的行動卡耗費消耗值-2即可使用。",
                "【攻击时】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，或可丢弃我方安防区最上方的1张卡牌，并可以从我方的手牌中，以需支付的费用-2使用1张拥有“光辉黎明”特征的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)",
                "≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）",
                "《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）",
                "《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &PAY,
        },
    )],
    properties: &[Property::Barrier],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-026-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-026-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::SHAMAN, TypeTrait::TB, TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T538-026-DELETE",
        name: "Delete",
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
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> Game {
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
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual pause");
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(
            e.refusals()
                .iter()
                .all(|r| r.iid == Some(1) && r.reason == FailReason::Prevented),
            "{:?}",
            e.refusals()
        );
    }

    static TAMER: CardDef = CardDef {
        number: "T538-026-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T538-026-OPTION",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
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
    static WRONG: CardDef = CardDef {
        number: "T538-026-WRONG",
        name: "Wrong type",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static BOSS: CardDef = CardDef {
        number: "T538-026-BOSS",
        name: "Boss",
        card_type: CardType::Digimon,
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        ..CardDef::EMPTY
    };
    #[test]
    fn either_payment_is_complete_and_only_an_option_can_use_the_discount() {
        let r = Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &TAMER, &OPTION, &WRONG, &BOSS,
        ]);
        for seat in 0..2 {
            for stored in [false, true] {
                for option in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                        if stored {
                            g.players[seat].battle.push(
                                Instance::new(10, vec![TAMER.number.into()])
                                    .with_stored_facedown(vec![FILL.number.into()]),
                            );
                        }
                        g.players[seat].hand =
                            vec![if option { OPTION.number } else { WRONG.number }.into()];
                        let mut e = Engine::new(g, &r);
                        let step = input(
                            &mut e,
                            &r,
                            Ok(Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        finish(&mut e, &r, step, accept);
                        assert_eq!(
                            e.committed().players[seat].hand.len(),
                            usize::from(!(option && accept))
                        );
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 {
                                10 - i32::from(option && accept)
                            } else {
                                -10 + i32::from(option && accept)
                            }
                        );
                        assert_eq!(
                            e.committed().players[seat].security.len(),
                            if !stored && accept { 4 } else { 5 }
                        );
                        if stored {
                            assert_eq!(
                                e.committed().players[seat]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 10)
                                    .expect("Tamer")
                                    .stored_facedown()
                                    .len(),
                                usize::from(!accept)
                            );
                        }
                        assert_eq!(
                            e.committed().players[seat]
                                .trash
                                .iter()
                                .any(|c| c.as_str() == OPTION.number),
                            option && accept
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn barrier_is_active_on_top_and_as_an_inherited_effect() {
        let r = Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &TAMER, &OPTION, &WRONG, &BOSS,
        ]);
        for seat in 0..2 {
            for inherited in [false, true] {
                let mut g = setup(seat);
                let stack = if inherited {
                    vec![CARD.number.into(), HOST.number.into()]
                } else {
                    vec![CARD.number.into()]
                };
                g.players[seat].battle = vec![Instance::new(1, stack)];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![BOSS.number.into()]).with_suspended(true)];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(20),
                    }),
                );
                finish(&mut e, &r, step, true);
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1)
                );
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if inherited { 4 } else { 3 }
                );
            }
        }
    }
}
