//! BT26-027 Petermon / ピーターモン — digimon; yellow / green; Lv.4; DP 5000; play cost 4.
//! Form: 成熟期; Attribute: データ種; Traits: 妖精型 / WG.
//! Digivolve: [{"colors": ["yellow", "green"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[WG] trait: Cost 2
//! [Start of Opponent's Main Phase] [On Play] By suspending 1 of your Digimon with the [Vegetation], [Fairy] or [WG] trait, give 1 of your opponent's Digimon ＜Security A. -2＞ until their turn ends.
//! inherited_effect (en): ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「WG」を持つLv.3:コスト2
//! 【相手のメインフェイズ開始時】【登場時】特徴「植物型」/「妖精型」/「WG」を持つ自分のデジモン1体をレストさせることで、相手のターン終了まで、相手のデジモン1体に≪Sアタック-2≫を与える。
//! inherited_effect (ja): ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「WG」特徵Lv.3:消耗值2【對方主要階段開始時】【登場時】使我方1隻擁有「植物型」/「妖精型」/「WG」特徵的數碼寶貝休息，在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-2》。
//! inherited_effect (zh-Hant): 《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“WG”特征的Lv.3：费用2
//! 【对方的主要阶段开始时】【登场时】可将我方1只拥有“植物型”/“妖精型”/“WG”特征的数码宝贝转换为休息状态，直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-2》效果。
//! inherited_effect (zh-Hans): 《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_027 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_027::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                        query::VEGETATION.matches(&d)
                            || query::FAIRY.matches(&d)
                            || query::WG.matches(&d)
                    })
                })
                .collect()
        },
        prompt: &FEE,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
            .map_or(Outcome::Nothing, |target| {
                Outcome::Sequence(vec![Op::GrantKeyword {
                    targets: vec![target],
                    keyword: Kw::SecurityAttack(-2),
                    duration: until_their_turn_end(ctx),
                }])
            }))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-027",
    name: "ピーターモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::FAIRY, TypeTrait::WG],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["WG"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Opponent's Main Phase] [On Play]",
                "【相手のメインフェイズ開始時】【登場時】",
                "【對方主要階段開始時】【登場時】",
                "【对方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Opponent's Main Phase] [On Play] By suspending 1 of your Digimon with the [Vegetation], [Fairy] or [WG] trait, give 1 of your opponent's Digimon ＜Security A. -2＞ until their turn ends.",
                "【相手のメインフェイズ開始時】【登場時】特徴「植物型」/「妖精型」/「WG」を持つ自分のデジモン1体をレストさせることで、相手のターン終了まで、相手のデジモン1体に≪Sアタック-2≫を与える。",
                "【對方主要階段開始時】【登場時】使我方1隻擁有「植物型」/「妖精型」/「WG」特徵的數碼寶貝休息，在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-2》。",
                "【对方的主要阶段开始时】【登场时】可将我方1只拥有“植物型”/“妖精型”/“WG”特征的数码宝贝转换为休息状态，直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-2》效果。",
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
    effects: &[
        Effect::staged(
            When::StartOfOpponentMainPhase,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
    ],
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
        number: "T538-027-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-027-HOST",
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
        number: "T538-027-DELETE",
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

    static FAIRY: CardDef = CardDef {
        number: "T538-027-FAIRY",
        name: "Fairy",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        traits: &[TypeTrait::FAIRY],
        ..CardDef::EMPTY
    };
    static BOSS: CardDef = CardDef {
        number: "T538-027-BOSS",
        name: "Boss",
        card_type: CardType::Digimon,
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        ..CardDef::EMPTY
    };
    #[test]
    fn on_play_suspends_a_fairy_as_payment_then_grants_security_minus_two() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &FAIRY, &BOSS]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].battle = vec![Instance::new(1, vec![FAIRY.number.into()])];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, accept);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("payment")
                        .suspended,
                    accept
                );
                assert_eq!(
                    crate::has_keyword(e.game(), &r, 20, Property::SecurityAttack(-2)),
                    accept
                );
            }
        }
    }
    #[test]
    fn opponent_main_start_payment_stops_real_security_checks_and_expires() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &FAIRY, &BOSS]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(1 - seat);
                g.phase = Phase::Breeding;
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]).with_suspended(true),
                    Instance::new(2, vec![FAIRY.number.into()]),
                ];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                finish(&mut e, &r, step, accept);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .expect("payment")
                        .suspended,
                    accept
                );
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if accept { 5 } else { 4 }
                );
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, true);
                assert!(!crate::has_keyword(
                    e.game(),
                    &r,
                    20,
                    Property::SecurityAttack(-2)
                ));
            }
        }
    }
    #[test]
    fn inherited_barrier_trashes_security_to_stop_a_battle_deletion() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &FAIRY, &BOSS]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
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
            assert_eq!(e.committed().players[seat].security.len(), 4);
        }
    }
}
