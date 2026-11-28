//! BT26-043 Piximon / ピッコロモン — digimon; green; Lv.5; DP 6000; play cost 6.
//! Form: 完全体; Attribute: データ種; Traits: 妖精型 / DM / Ver.4.
//! Digivolve: [{"colors": ["green"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[DM] trait: Cost 3
//! ＜Blocker＞[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, by placing your deck's top card face down as this Digimon's bottom digivolution card, for each of this Digimon's face-down digivolution cards, 1 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.
//! inherited_effect (en): [All Turns] [Once Per Turn] When any of your Digimon are played, you may suspend 1 of your opponent's Digimon.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「DM」を持つLv.4:コスト3
//! ≪ブロッカー≫【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、このデジモンの裏向きの進化元1枚ごとに、相手のデジモン/テイマー1体はアクティブにならない。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]自分のデジモンが登場したとき、相手のデジモン1体をレストできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「DM」特徵Lv.4:消耗值3《格擋》【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝每有1張背面朝上的進化元卡，對方1隻數碼寶貝/馴獸師無法為活動狀態。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］我方數碼寶貝登場時，可使對方1隻數碼寶貝休息。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“DM”特征的Lv.4：费用3
//! 《阻挡者》
//! 【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，可将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方，直到对方的回合结束为止，此数码宝贝每持有1张正面朝下的进化源，对方的1只数码宝贝/驯兽师无法转换为活跃状态。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当我方的数码宝贝登场时，可以将对方的1只数码宝贝转换为休息状态。
//! security_effect (zh-Hans): none
//! Q&A: Q7034.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_043::*;
fn enemy_fields(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::PlaceOwnDeckTopFacedownUnderSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let count = facedown_digivolution_count(ctx.game, &host).min(u8::MAX as usize) as u8;
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(enemy_fields(ctx), count, count, &LOCK)?
                .into_iter()
                .map(|iid| Op::Restrict {
                    iid,
                    restriction: Restriction::Unsuspend,
                    duration: until_their_turn_end(ctx),
                })
                .collect(),
        ))
    }),
});
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_from_iids_prompt(enemy_fields(ctx), 1, 1, &SUSPEND)?
            .into_iter()
            .map(|iid| Op::Suspend { iid })
            .collect())
    },
    next: &PAY,
};
fn inherited(ctx: &ActivationCtx) -> RunResult {
    let candidates = ctx.all_digimons(Filter::opponent_digimon());
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(candidates, 1, 1, &INHERITED)?
                .into_iter()
                .map(|iid| Op::Suspend { iid })
                .collect(),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn own_play(ctx: &Ctx) -> bool {
    ctx.event
        .digimon_plays()
        .any(|p| p.receipt().player == ctx.controller)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-043",
    name: "ピッコロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    form: Form::Ultimate,
    attribute: Attribute::Data,
    traits: &[TypeTrait::FAIRY, TypeTrait::DM, TypeTrait::VER_4],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["DM"],
            level: Some(4),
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
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》"),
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, by placing your deck's top card face down as this Digimon's bottom digivolution card, for each of this Digimon's face-down digivolution cards, 1 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、このデジモンの裏向きの進化元1枚ごとに、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝每有1張背面朝上的進化元卡，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，可将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方，直到对方的回合结束为止，此数码宝贝每持有1张正面朝下的进化源，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon are played, you may suspend 1 of your opponent's Digimon.",
                "【お互いのターン】[ターン1回]自分のデジモンが登場したとき、相手のデジモン1体をレストできる。",
                "【雙方回合】［每回合1次］我方數碼寶貝登場時，可使對方1隻數碼寶貝休息。",
                "【双方的回合】[每回合1次]当我方的数码宝贝登场时，可以将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(own_play)),
                run: inherited,
            },
        ),
    ],
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-043-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-043-HOST",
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
        number: "T538-043-DELETE",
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
    }

    static TAMER: CardDef = CardDef {
        number: "T538-043-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    #[test]
    fn paid_deck_top_placement_locks_as_many_mixed_targets_as_post_payment_facedown_cards() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![TAMER.number.into()]),
                    Instance::new(21, vec![HOST.number.into()]),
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
                finish(&mut e, &r, step, accept);
                assert!(e.committed().players[1 - seat].battle[0].suspended);
                assert_eq!(
                    e.committed().players[seat].battle[0].face_down_ids().len(),
                    usize::from(accept)
                );
                let b = CardBoard::test_full(e.game(), seat);
                assert_eq!(
                    b.restricted(&r, &b.test_reference(20), Restriction::Unsuspend),
                    accept
                );
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    12 - usize::from(accept)
                );
                assert!(crate::has_keyword(
                    e.game(),
                    &r,
                    e.committed().players[seat].battle[0].iid,
                    Property::Blocker
                ));
            }
        }
    }
    #[test]
    fn inherited_own_play_suspends_an_opponent_digimon() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[seat].hand = vec![FILL.number.into()];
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
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[1 - seat].battle[0].suspended);
        }
    }
    #[test]
    fn inherited_opponent_play_cannot_suspend_or_consume_the_next_own_play_use() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[seat].hand = vec![FILL.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            g.players[1 - seat].hand = vec![FILL.number.into()];
            let mut e = Engine::new(g, &r);
            assert_eq!(
                input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: 1 - seat,
                        idx: 0
                    })
                ),
                StepResult::Idle
            );
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("enemy")
                    .suspended
            );
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            let step = input(
                &mut e,
                &r,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("enemy")
                    .suspended
            );
        }
    }
    #[test]
    fn printed_top_blocker_pays_a_real_block_but_a_buried_piximon_does_not_offer_it() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            for top in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    if top {
                        vec![CARD.number.into()]
                    } else {
                        vec![CARD.number.into(), HOST.number.into()]
                    },
                )];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                if top {
                    assert_eq!(step, StepResult::AwaitDecision);
                    assert_eq!(e.decision().expect("real blocker").chooser, seat);
                    assert_eq!(
                        e.decision().expect("real blocker").prompt.intent,
                        PickIntent::Block
                    );
                    step = answer(&mut e, &r, Answer::Iids(vec![1]));
                } else {
                    assert_eq!(step, StepResult::Idle);
                }
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if top { 5 } else { 4 }
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("defender")
                        .suspended,
                    top
                );
                assert_eq!(
                    e.events()
                        .iter()
                        .any(|ev| matches!(ev, ClientEvent::Blocked { .. })),
                    top
                );
            }
        }
    }

    static EVOLUTION_SOURCE: CardDef = CardDef {
        number: "T538-043-SOURCE",
        name: "Evolution source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_evolution_keeps_the_suspend_prefix_and_locks_the_paid_facedown_count() {
        let r = Registry::new(vec![&CARD, &FILL, &EVOLUTION_SOURCE, &TAMER, &HOST]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                let host = Instance::new(1, vec![EVOLUTION_SOURCE.number.into()])
                    .with_facedown_digivolution(vec![FILL.number.into()]);
                g.players[seat].battle = vec![host];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![TAMER.number.into()]),
                    Instance::new(21, vec![HOST.number.into()]),
                ];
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
                assert!(e.committed().players[1 - seat].battle[0].suspended);
                assert_eq!(
                    e.committed().players[seat].battle[0].face_down_ids().len(),
                    1 + usize::from(accept)
                );
                let b = CardBoard::test_full(e.game(), seat);
                for target in [20, 21] {
                    assert_eq!(
                        b.restricted(&r, &b.test_reference(target), Restriction::Unsuspend),
                        accept
                    );
                }
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    11 - usize::from(accept)
                );
                assert_eq!(e.committed().players[seat].hand.len(), 1);
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(CARD.number)
                );
            }
        }
    }
}
