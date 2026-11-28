//! BT26-071 Flarerizamon / フレアリザモン — digimon; purple / red; Lv.4; DP 5000; play cost 4.
//! Form: 成熟期; Attribute: データ種; Traits: 火炎竜型 / NSo.
//! Digivolve: [{"colors": ["purple", "red"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSo] trait: Cost 2
//! [On Play] [When Digivolving] By deleting 1 of your Digimon, delete 1 of your opponent's level 4 or lower Digimon.
//! inherited_effect (en): ＜Raid＞ (When this Digimon attacks, you may change the attack target to 1 of your opponent's unsuspended Digimon with the highest DP.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「NSo」を持つLv.3:コスト2
//! 【登場時】【進化時】自分のデジモン1体を消滅させることで、Lv.4以下の相手のデジモン1体を消滅させる。
//! inherited_effect (ja): ≪突進≫（このデジモンがアタックしたとき、アタックの対象を最もDPの高いアクティブ状態の相手のデジモン1体に変更できる）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「NSo」特徵Lv.3:消耗值2【登場時】【進化時】消滅我方1隻數碼寶貝，並消滅對方1隻Lv.4以下的數碼寶貝。
//! inherited_effect (zh-Hant): 《突進》（此數碼寶貝攻擊時，可將攻擊對象變為對手1隻DP值最高活動狀態的數碼寶貝）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“NSo”特征的Lv.3：费用2
//! 【登场时】【进化时】可消灭我方的1只数码宝贝，并消灭对方1只等级不高于Lv.4的数码宝贝。
//! inherited_effect (zh-Hans): 《突进》（当此数码宝贝进行攻击时，可以将攻击对象变更为对方1只DP最高的活跃状态数码宝贝）
//! security_effect (zh-Hans): none
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_071::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
        read: None,
        prompt: &SACRIFICE,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let target =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE)?;
        Ok(ops_or_nothing(
            target.map(|iid| Op::Delete { iid }).into_iter().collect(),
        ))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT26-071",
    name: "フレアリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::FIRE_DRAGON, TypeTrait::NSO],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["NSo"],
            level: Some(3),
            cost: 2,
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
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By deleting 1 of your Digimon, delete 1 of your opponent's level 4 or lower Digimon.",
                "【登場時】【進化時】自分のデジモン1体を消滅させることで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅我方1隻數碼寶貝，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】可消灭我方的1只数码宝贝，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Raid＞ (When this Digimon attacks, you may change the attack target to 1 of your opponent's unsuspended Digimon with the highest DP.)",
                "≪突進≫（このデジモンがアタックしたとき、アタックの対象を最もDPの高いアクティブ状態の相手のデジモン1体に変更できる）",
                "《突進》（此數碼寶貝攻擊時，可將攻擊對象變為對手1隻DP值最高活動狀態的數碼寶貝）",
                "《突进》（当此数码宝贝进行攻击时，可以将攻击对象变更为对方1只DP最高的活跃状态数码宝贝）",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::OnPlayOrDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &PAY,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = body("T539-071-FILL", 3, 1000);
    static HOST: CardDef = body("T539-071-HOST", 5, 9000);
    static FOE4: CardDef = body("T539-071-FOE4", 4, 7000);
    static FOE5: CardDef = body("T539-071-FOE5", 5, 7000);
    static SEC: CardDef = CardDef {
        number: "T539-071-SEC",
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
    fn finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        accept: bool,
        self_pay: bool,
    ) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let choice = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind() {
                let target = if d.prompt.label.as_ref() == Some(SACRIFICE.text()) {
                    if self_pay { 1 } else { 2 }
                } else {
                    20
                };
                assert!(options.contains(&target));
                Answer::Iids(vec![target])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_play_or_evolution_requires_real_sacrifice_and_continues_after_self_deletion() {
        let r = Registry::new(vec![&CARD, &FILL, &FOE4, &FOE5, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for accept in [false, true] {
                    for self_pay in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].hand = vec![CARD.number.into()];
                        g.players[seat].battle = vec![Instance::new(2, vec![FILL.number.into()])];
                        if evolve {
                            g.players[seat]
                                .battle
                                .insert(0, Instance::new(1, vec![FILL.number.into()]));
                        }
                        g.players[1 - seat].battle = vec![
                            Instance::new(20, vec![FOE4.number.into()]),
                            Instance::new(21, vec![FOE5.number.into()]),
                        ];
                        let mut e = Engine::new(g, &r);
                        let action = if evolve {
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
                        let step = input(&mut e, &r, Ok(action));
                        let ownid = if evolve { 1 } else { 100 };
                        let mut step = step;
                        for _ in 0..48 {
                            if step != StepResult::AwaitDecision {
                                break;
                            }
                            let d = e.decision().unwrap();
                            let a = if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                                Answer::Optional(None)
                            } else if let DecisionKind::ChooseDigimon { options, .. } =
                                d.kind.selection_kind()
                            {
                                let target = if d.prompt.label.as_ref() == Some(SACRIFICE.text()) {
                                    if self_pay { ownid } else { 2 }
                                } else {
                                    20
                                };
                                assert!(options.contains(&target));
                                Answer::Iids(vec![target])
                            } else {
                                crate::card_test_choices::first_complete_selection(&d.kind)
                            };
                            step = answer(&mut e, &r, a);
                        }
                        assert_eq!(step, StepResult::Idle);
                        assert_eq!(
                            e.committed().players[1 - seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 20),
                            !accept
                        );
                        assert!(
                            e.committed().players[1 - seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 21)
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == if self_pay { ownid } else { 2 }),
                            !accept
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn inherited_raid_uses_the_shared_declaration_window_and_does_not_exist_on_top() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &FOE4, &SEC]);
        for seat in 0..2 {
            for buried in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![if buried {
                    Instance::new(1, vec![CARD.number.into(), HOST.number.into()])
                } else {
                    Instance::new(1, vec![CARD.number.into()])
                }];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FOE4.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, true, false);
                assert_eq!(
                    e.committed().players[1 - seat].battle.len(),
                    usize::from(!buried)
                );
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if buried { 5 } else { 4 }
                );
            }
        }
    }
}
