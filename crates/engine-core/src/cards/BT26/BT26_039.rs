//! BT26-039 Sunflowmon / サンフラウモン — digimon; green; Lv.4; DP 6000; play cost 5.
//! Form: 成熟期; Attribute: データ種; Traits: 植物型 / セイバーズ.
//! Digivolve: [{"colors": ["green"], "cost": 2, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[DATA SQUAD] trait: Cost 2
//! [On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Yoshino Fujieda] from your hand without paying the cost.
//! inherited_effect (en): [When Attacking] [Once Per Turn] 1 of your opponent's Digimon can't unsuspend until their turn ends.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.3:コスト2
//! 【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、「藤枝淑乃」1枚をコストを支払わず登場できる。
//! inherited_effect (ja): 【アタック時】[ターン1回]相手のターン終了まで、相手のデジモン1体はアクティブにならない。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.3:消耗值2【登場時】【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「藤枝淑乃」不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.3：费用2
//! 【登场时】【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“藤枝淑乃”。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_039 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_039::*;
fn play(ctx: &ActivationCtx) -> RunResult {
    if ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
        > 1
    {
        return Ok(Outcome::Nothing);
    }
    Ok(ops_or_nothing(
        pick_free_play_from_zones_gated(
            ctx,
            &[Zone::Hand],
            |d| d.is_tamer_card() && query::YOSHINO.matches(&d),
            &PLAY,
        )?
        .into_iter()
        .collect(),
    ))
}
fn lock(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-039",
    name: "サンフラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::VEGETATION, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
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
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Yoshino Fujieda] from your hand without paying the cost.",
                "【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、「藤枝淑乃」1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「藤枝淑乃」不需耗費消耗值即可登場。",
                "【登场时】【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“藤枝淑乃”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon can't unsuspend until their turn ends.",
                "【アタック時】[ターン1回]相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【攻擊時】［每回合1次］在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【攻击时】[每回合1次]直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| lock(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-039-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-039-HOST",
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
        number: "T538-039-DELETE",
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
            let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static YOSHINO: CardDef = CardDef {
        number: "T538-039-YOSHINO",
        name: "藤枝淑乃",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    #[test]
    fn one_or_fewer_tamers_allows_named_free_play_but_two_does_not() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &YOSHINO]);
        for seat in 0..2 {
            for tamers in [0, 1, 2] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into(), YOSHINO.number.into()];
                g.players[seat].battle = (0..tamers)
                    .map(|i| Instance::new(i + 1, vec![YOSHINO.number.into()]))
                    .collect();
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].battle.len(),
                    tamers as usize + 1 + usize::from(tamers <= 1)
                );
                assert_eq!(
                    e.committed().players[seat].hand.len(),
                    usize::from(tamers == 2)
                );
                assert_eq!(e.committed().memory, if seat == 0 { 5 } else { -5 });
            }
        }
    }
    #[test]
    fn inherited_attack_locks_an_opponent_digimon() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &YOSHINO]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(20), Restriction::Unsuspend));
        }
    }
    static TRY_UNSUSPEND: CardDef = CardDef {
        number: "T538-039-TRY-UNSUSPEND",
        name: "Unsuspend partner",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Unsuspend {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn inherited_lock_refuses_actual_unsuspend_and_the_opponent_active_phase_then_expires() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TRY_UNSUSPEND]);
        for seat in 0..2 {
            let opp = 1 - seat;
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[opp].battle = vec![
                Instance::new(20, vec![HOST.number.into()]).with_suspended(true),
                Instance::new(21, vec![TRY_UNSUSPEND.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, false);
            assert!(
                e.committed().players[opp]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("active phase stayed locked")
                    .suspended
            );
            assert_eq!(
                input(&mut e, &r, Ok(Action::ActivateMain { iid: 21 })),
                StepResult::Idle
            );
            assert!(
                e.committed().players[opp]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("actual effect stayed locked")
                    .suspended
            );
            for _ in 0..2 {
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false);
            }
            assert!(
                !e.committed().players[opp]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("expired")
                    .suspended
            );
        }
    }
    static THIRD_SOURCE: CardDef = CardDef {
        number: "T538-039-THIRD-SOURCE",
        name: "Third level source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_digivolution_can_free_play_the_named_tamer() {
        let r = Registry::new(vec![&CARD, &FILL, &THIRD_SOURCE, &YOSHINO]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![THIRD_SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into(), YOSHINO.number.into()];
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
            finish(&mut e, &r, step, true);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some(YOSHINO.number))
            );
            assert_eq!(e.committed().memory, if seat == 0 { 8 } else { -8 });
        }
    }
}
