//! BT26-057 Bearcatmon / ベアキャットモン — digimon; black / red; Lv.5; DP 8000; play cost absent (D).
//! Form: 完全体; Attribute: ワクチン種; Traits: 獣人型 / グローイングドーン / ビートブレイク.
//! Digivolve: [{"colors": ["black", "red"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[Glowing Dawn] trait: Cost 3
//! [When Digivolving] By trashing the bottom face-down card from under any of your Tamers, until your opponent's turn ends, their Digimon effects don't affect this Digimon, and it gets +3000 DP.[All Turns] [Once Per Turn] When attack targets change or effects trash cards from under your Tamers, this Digimon may unsuspend.
//! [DUAL Effect] ＜Use Req. ([Glowing Dawn] trait)＞ (Specified cards let you ignore color requirements.) [Main] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, give 1 of their Digimon "[Start of Your Main Phase] This Digimon attacks." until their turn ends.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.4:コスト3
//! 【進化時】自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、相手のターン終了まで、このデジモンは相手のデジモンの効果を受けず、DP+3000。【お互いのターン】[ターン1回]アタックの対象が変更されたときか、自分のテイマーの下のカードが効果で破棄されたとき、このデジモンをアクティブにできる。
//! [デュアル効果] ≪使用条件《特徴「グローイングドーン」》≫（指定のカードで色条件を無視できる）【メイン】相手のデジモン1体を≪退化1≫。その後、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「灼熱黎明」特徵Lv.4:消耗值3【進化時】從最下面廢除1張我方馴獸師下面背面朝上的卡片，在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響、DP值+3000。【雙方回合】［每回合1次］攻擊對象變更時，或我方馴獸師下面的卡片因效果被廢除時，此數碼寶貝可置為活動狀態。
//! [DUAL顔色]黑[DUAL消耗値]4《使用條件《「灼熱黎明」特徵》》（以指定的卡片可以無視顏色條件）【主要】將對方1隻數碼寶貝《退化1》。之後，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“光辉黎明”特征的Lv.4：费用3
//! 【进化时】可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响，且DP+3000。
//! 【双方的回合】[每回合1次]当攻击对象被变更时，或当我方驯兽师下方的卡牌因效果被丢弃时，可以将此数码宝贝转换为活跃状态。
//! 选项：贯穿重击
//! 《使用条件《特征“光辉黎明”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】将对方的1只数码宝贝《退化1》。此后，直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7060, Q7061, Q7062, Q7063, Q7064, Q7065, Q7066.
use crate::card_query::catalog::bt26_057 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_057::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(iid) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::GrantImmunity {
                targets: vec![iid.clone()],
                immunity: Immunity::OpponentDigimonEffects,
                duration: until_their_turn_end(ctx),
            },
            Op::ModifyDp {
                iid,
                delta: 3000,
                duration: until_their_turn_end(ctx),
            },
        ]))
    }),
});
static REACT: EffectBox = EffectBox {
    turn: TurnScope::Always,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: Some(EffectCondition::AtTrigger(|ctx| {
        matches!(&ctx.event, Event::TargetSwitched { .. })
            || ctx
                .event
                .tamer_stored_trashes()
                .any(|(_, p)| p == ctx.controller)
    })),
    run: |ctx| {
        let Some(iid) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        ctx.activate_selection(&UNSUSPEND, |_| {
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
        })
        .map(|o| o.unwrap_or(Outcome::Nothing))
    },
};
static DUAL: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEVOLVE)?
            .into_iter()
            .map(|iid| Op::DeDigivolve { iid, max: 1 })
            .collect())
    },
    next: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::GrantEffect {
                    targets: vec![iid],
                    source: "BT26-057".into(),
                    effect_idx: 3,
                    expires: until_their_turn_end(ctx),
                }])
            }))
    }),
};
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_GD.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-057",
    name: "ベアキャットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::BEASTKIN,
        TypeTrait::GLOWING_DAWN,
        TypeTrait::BEATBREAK,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["グローイングドーン"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By trashing the bottom face-down card from under any of your Tamers, until your opponent's turn ends, their Digimon effects don't affect this Digimon, and it gets +3000 DP.",
                "【進化時】自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、相手のターン終了まで、このデジモンは相手のデジモンの効果を受けず、DP+3000。",
                "【進化時】從最下面廢除1張我方馴獸師下面背面朝上的卡片，在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響、DP值+3000。",
                "【进化时】可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change or effects trash cards from under your Tamers, this Digimon may unsuspend.",
                "【お互いのターン】[ターン1回]アタックの対象が変更されたときか、自分のテイマーの下のカードが効果で破棄されたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］攻擊對象變更時，或我方馴獸師下面的卡片因效果被廢除時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，或当我方驯兽师下方的卡牌因效果被丢弃时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "dual-main",
            registrations: &[4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, give 1 of their Digimon \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.",
                "【メイン】相手のデジモン1体を≪退化1≫。その後、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【主要】將對方1隻數碼寶貝《退化1》。之後，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【主要】将对方的1只数码宝贝《退化1》。此后，直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "forced-attack",
            registrations: &[3],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        REACT.at(When::TargetSwitched),
        REACT.at(When::AnyUnderTamerTrashed),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |attacker| {
                        Outcome::Sequence(vec![Op::ForceAttack {
                            attacker,
                            end_of_turn: false,
                            suspend: true,
                            digimon_only: false,
                        }])
                    }))
                },
            },
        ),
    ],
    properties: &[Property::ArtsDigivolve],
    use_requirement: Some(use_requirement),
    dual: Some(DualSide {
        name: "ペネトレイトブロウ",
        colors: &[Color::Black],
        use_cost: CardNumber::new(4),
        option_effect: &[Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &DUAL,
        })],
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(n: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number: n,
            name: n,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-057-FILL", 3, 1000)
    };
    static HOST: CardDef = CardDef {
        traits: &[TypeTrait::GLOWING_DAWN],
        colors: &[Color::Black],
        ..body("T539-057-HOST", 4, 4000)
    };
    static STORE: CardDef = CardDef {
        number: "T539-057-STORE",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static PAYER: CardDef = CardDef {
        number: "T539-057-PAYER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashUnderTamerFacedownBottom {
                        tamer: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static ENEMYTOP: CardDef = CardDef {
        ..body("T539-057-TOP", 5, 7000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-057-SEC",
        card_type: CardType::Tamer,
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
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_evolution_requires_stored_payment_before_dp_immunity_and_can_unsuspend_from_the_same_payment()
     {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &STORE, &SEC]);
        for seat in 0..2 {
            for stored in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![HOST.number.into()]).with_suspended(true),
                        Instance::new(2, vec![STORE.number.into()])
                            .with_stored_facedown(vec![FILL.number.into(); usize::from(stored)]),
                    ];
                    g.players[seat].hand = vec![CARD.number.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }),
                    );
                    finish(&mut e, &r, step, accept);
                    let paid = stored && accept;
                    assert_eq!(
                        crate::effective_dp(e.game(), &r, 1),
                        8000 + 3000 * i32::from(paid)
                    );
                    assert_eq!(
                        crate::collect_modifiers(e.game(), &r, 1)
                            .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
                        paid
                    );
                    assert_eq!(e.committed().players[seat].battle[0].suspended, !paid);
                }
            }
        }
    }
    #[test]
    fn real_stored_payment_unsuspends_once_and_cannot_reuse_the_same_box_on_a_later_payment() {
        let r = Registry::new(vec![&CARD, &FILL, &STORE, &PAYER, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle =
                vec![
                    Instance::new(1, vec![CARD.number.into()]).with_suspended(true),
                    Instance::new(2, vec![STORE.number.into()])
                        .with_stored_facedown(vec![FILL.number.into(); 2]),
                    Instance::new(3, vec![PAYER.number.into()]),
                ];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
            finish(&mut e, &r, step, true);
            assert!(!e.committed().players[seat].battle[0].suspended);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[seat].battle[0].suspended);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[seat].battle[0].suspended);
        }
    }
    #[test]
    fn dual_use_devolves_then_grants_a_real_forced_attack_at_the_opponents_main_start() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &STORE, &ENEMYTOP, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(2, vec![STORE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(
                20,
                vec![HOST.number.into(), ENEMYTOP.number.into()],
            )];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: seat,
                    hand_idx: 0,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(
                e.committed().players[1 - seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(HOST.number)
            );
            assert_eq!(e.committed().memory, if seat == 0 { 6 } else { -6 });
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            let mut step = if crate::legal_actions(e.game(), &r)
                .unwrap()
                .contains(&Action::AdvancePhase)
            {
                input(&mut e, &r, Ok(Action::AdvancePhase))
            } else {
                StepResult::Idle
            };
            for _ in 0..64 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let a = if matches!(
                    d.kind.selection_kind(),
                    DecisionKind::ChoosePendingEffect { .. } | DecisionKind::ChooseMode { .. }
                ) {
                    Answer::Number(0)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a)
            }
            assert_eq!(step, StepResult::Idle);
            assert!(e.committed().players[1 - seat].battle[0].suspended);
            assert_eq!(e.committed().players[seat].security.len(), 4);
        }
    }
    #[test]
    fn a_real_block_changes_the_target_and_can_unsuspend_bearcatmon() {
        let r = Registry::new(vec![&CARD, &crate::cards::card_bt26_053::CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]).with_suspended(true),
                    Instance::new(2, vec!["BT26-053".into()]),
                ];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                assert_eq!(step, StepResult::AwaitDecision);
                assert_eq!(e.decision().unwrap().prompt.intent, PickIntent::Block);
                let step = answer(&mut e, &r, Answer::Iids(vec![2]));
                finish(&mut e, &r, step, accept);
                assert_eq!(e.committed().players[seat].battle[0].suspended, !accept);
                assert!(e.committed().players[seat].battle[1].suspended);
                assert!(e.committed().players[1 - seat].battle.is_empty());
                assert_eq!(e.committed().players[seat].security.len(), 5);
            }
        }
    }
}
