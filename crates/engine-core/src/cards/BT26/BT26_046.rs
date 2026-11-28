//! BT26-046 Gryphonmon / グリフォモン — digimon; green / blue; Lv.6; DP 11000; play cost 11.
//! Form: 究極体; Attribute: データ種; Traits: 幻獣型 / イリアス / TS.
//! Digivolve: [{"colors": ["green", "blue"], "cost": 3, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 3
//! When this card would be played, if there are 2 or more suspended Digimon, reduce the cost by 4.＜Piercing＞ ＜Vortex＞[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. 1 of their Digimon or Tamers can't unsuspend until their turn ends. Then, 1 of your Digimon can't be deleted in battle until their turn ends.(Rule) Trait: Has [Avian] Type.
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.5:コスト3
//! このカードが登場するとき、レスト状態のデジモンが2体以上いるなら、支払うコスト-4。≪貫通≫≪ヴォルテクス≫【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。その後、相手のターン終了まで、自分のデジモン1体はバトルで消滅しない。〈ルール〉特徴:タイプ「鳥型」を持つ。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.5:消耗值3這張卡片登場時，若場上存在休息狀態的數碼寶貝2隻以上，耗費的消耗值-4。《貫通》《渦旋》【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。之後，在對方回合結束前，我方1隻數碼寶貝不會在對戰中消滅。〈規則〉特徵:擁有「鳥型」類型。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.5：费用3
//! 当此卡牌将要登场时，若场上存在2只或更多休息状态的数码宝贝，则需支付的费用-4。
//! 《贯通》《旋风》
//! 【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。此后，直到对方的回合结束为止，我方的1只数码宝贝不会因战斗而被消灭。
//! <规则>特征：拥有类型“鸟型”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7039.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_046::*;
fn discount(ctx: &Ctx) -> RunResult {
    let Some((p, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *p != ctx.controller
        || card.as_str() != CARD.number
        || ctx
            .all_digimons(Filter::any_digimon().suspended(true))
            .len()
            < 2
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(4)))
}
fn enemies(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
fn safe(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::your_digimon(), false, &SAFE)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::GrantImmunity {
                targets: vec![iid],
                immunity: Immunity::DeletionInBattle,
                duration: until_their_turn_end(ctx),
            }])
        }))
}
fn lock(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_from_iids_prompt(enemies(ctx), 1, 1, &LOCK)?
        .into_iter()
        .map(|iid| Op::Restrict {
            iid,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        safe(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| safe(ctx)))
    }
}
fn main(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_from_iids_prompt(enemies(ctx), 1, 1, &SUSPEND)?
        .into_iter()
        .map(|iid| Op::Suspend { iid })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        lock(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT26-046",
    name: "グリフォモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MYTHICAL_BEAST, TypeTrait::ILIAD, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(5),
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
            heading: None,
            text: PromptText::new(
                "When this card would be played, if there are 2 or more suspended Digimon, reduce the cost by 4.",
                "このカードが登場するとき、レスト状態のデジモンが2体以上いるなら、支払うコスト-4。",
                "這張卡片登場時，若場上存在休息狀態的數碼寶貝2隻以上，耗費的消耗值-4。",
                "当此卡牌将要登场时，若场上存在2只或更多休息状态的数码宝贝，则需支付的费用-4。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Piercing＞ ＜Vortex＞",
                "≪貫通≫≪ヴォルテクス≫",
                "《貫通》《渦旋》",
                "《贯通》《旋风》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. 1 of their Digimon or Tamers can't unsuspend until their turn ends. Then, 1 of your Digimon can't be deleted in battle until their turn ends.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。その後、相手のターン終了まで、自分のデジモン1体はバトルで消滅しない。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。之後，在對方回合結束前，我方1隻數碼寶貝不會在對戰中消滅。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。此后，直到对方的回合结束为止，我方的1只数码宝贝不会因战斗而被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| discount(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
    ],
    properties: &[Property::Piercing, Property::Vortex],
    rule_traits: &["鳥型"],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-046-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-046-HOST",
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
        number: "T538-046-DELETE",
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

    static TAMER: CardDef = CardDef {
        number: "T538-046-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    #[test]
    fn two_suspended_digimon_discount_but_suspended_tamers_do_not_count() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            for digimon in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                let make = |iid| {
                    let mut i = Instance::new(
                        iid,
                        vec![if digimon { HOST.number } else { TAMER.number }.into()],
                    );
                    i.suspended = true;
                    i
                };
                g.players[seat].battle = vec![make(1), make(2)];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, false);
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        if digimon { 3 } else { -1 }
                    } else {
                        if digimon { -3 } else { 1 }
                    }
                );
                assert!(crate::has_keyword(
                    e.game(),
                    &r,
                    e.committed().players[seat].battle.last().unwrap().iid,
                    Property::Piercing
                ));
            }
        }
    }
    #[test]
    fn mixed_suspend_lock_and_battle_only_protection_do_not_stop_effect_deletion() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()]), {
                let mut i = Instance::new(2, vec![HOST.number.into()]);
                i.suspended = true;
                i
            }];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![TAMER.number.into()]),
                {
                    let mut i = Instance::new(21, vec![HOST.number.into()]);
                    i.suspended = true;
                    i
                },
                Instance::new(22, vec![DELETE.number.into()]),
            ];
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
            assert!(e.committed().players[1 - seat].battle[0].suspended);
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(20), Restriction::Unsuspend));
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, false);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 22 }));
            finish(&mut e, &r, step, false);
            assert!(
                !e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
        }
    }
    static LARGER: CardDef = CardDef {
        number: "T538-046-LARGER",
        name: "Larger foe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(13000),
        ..CardDef::EMPTY
    };
    #[test]
    fn selected_ally_survives_real_losing_battle_but_unselected_and_expired_allies_die() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &LARGER]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![HOST.number.into()]),
                Instance::new(2, vec![HOST.number.into()]),
                Instance::new(3, vec![HOST.number.into()]),
            ];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![LARGER.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 2,
                }),
            );
            finish(&mut e, &r, step, true);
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
                    .any(|i| i.iid == 1),
                "a real 9000-versus-13000 losing battle cannot delete the chosen ally"
            );
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 3,
                    target: crate::AttackTargetData::Digimon(20),
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(
                !e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3),
                "the other ally has no battle protection"
            );
            for _ in 0..2 {
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false);
            }
            assert_eq!(e.committed().turn, seat);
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
                !e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1),
                "the protection expired at the actual end of the opponent turn"
            );
        }
    }
    #[test]
    fn printed_piercing_checks_security_after_a_real_field_victory_and_vortex_works_on_its_play_turn()
     {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            for eot in [false, true] {
                let mut g = setup(seat);
                let mut carrier = Instance::new(1, vec![CARD.number.into()]);
                carrier.played_this_turn = eot;
                g.players[seat].battle = vec![carrier];
                let mut foe = Instance::new(20, vec![FILL.number.into()]);
                foe.suspended = true;
                g.players[1 - seat].battle = vec![foe];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(if eot {
                        Action::Pass
                    } else {
                        Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Digimon(20),
                        }
                    }),
                );
                finish(&mut e, &r, step, true);
                assert!(
                    !e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    4,
                    "real field victory leads to the printed Piercing check"
                );
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("carrier")
                        .suspended
                );
            }
        }
    }
}
