//! BT26-059 Plutomon / プルートモン — digimon; black / purple; Lv.6; DP 13000; play cost 13.
//! Form: 究極体; Attribute: ウィルス種; Traits: 神人型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["black", "purple"], "cost": 5, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 4
//! When this card would be played, if your hand has fewer cards than your opponent's, reduce the cost by 6.[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, if it's your turn, you may play 1 [Titan] trait Digimon card from your trash with the cost reduced by 7. This effect can't play [Plutomon].[All Turns] [Once Per Turn] When hands are trashed from, you may delete all of your opponent's lowest level Digimon.
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.5:コスト4
//! このカードが登場するとき、自分の手札が相手より少ないなら、支払うコスト-6。【登場時】【進化時】【アタック時】[ターン1回]自分の手札1枚を破棄することで、自分のターンなら、自分のトラッシュから、特徴「タイタン族」を持つデジモンカード1枚を支払うコスト-7で登場できる。この効果では、「プルートモン」は登場できない。【お互いのターン】[ターン1回]手札が破棄されたとき、最もLv.の低い相手のデジモン全てを消滅できる。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.5:消耗值4這張卡片登場時，若我方手牌張數比對方少，耗費的消耗值-6。【登場時】【進化時】【攻擊時】［每回合1次］廢除我方手牌1張，若是我方回合，從我方廢卡區中，1張擁有「泰坦族」特徵的數碼寶貝卡耗費消耗值-7即可登場。「普路托獸」無法以此效果登場。【雙方回合】［每回合1次］手牌被廢除時，可以消滅對方全數Lv.最低的數碼寶貝。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.5：费用4
//! 当此卡牌将要登场时，若我方持有的手牌少于对方，则需支付的费用-6。
//! 【登场时】【进化时】【攻击时】[每回合1次]可丢弃我方的1张手牌，且若在我方的回合中，则可以从我方的废弃区中，以需支付的费用-7登场1张拥有“泰坦族”特征的数码宝贝卡牌。通过此效果无法登场“普路托兽”。
//! 【双方的回合】[每回合1次]当双方的手牌被丢弃时，可以消灭对方所有Lv.数值最低的数码宝贝。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7074, Q7075, Q7076, Q7077, Q7078.
use crate::card_query::catalog::bt26_059 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_059::*;
fn discount(ctx: &Ctx) -> RunResult {
    let Some((p, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *p != ctx.controller
        || card.as_str() != CARD.number
        || ctx.game.hand_len(ctx.controller) >= ctx.game.hand_len(1 - ctx.controller)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(6)))
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return Ok(Outcome::Nothing);
        }
        let candidates = ctx
            .game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, id)| {
                ctx.registry.get(id).is_some_and(|d| {
                    d.is_digimon_card() && query::TITAN.matches(&d) && !query::PLUTO.matches(&d)
                })
            })
            .map(|(i, id)| (i, id.clone()))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(
                candidates.iter().map(|(_, id)| id.clone()).collect(),
                0,
                1,
                &PLAY,
            ),
        )?;
        Ok(picks
            .first()
            .and_then(|i| candidates.get(*i))
            .map_or(Outcome::Nothing, |(index, _)| {
                Outcome::Sequence(vec![Op::PlayCardFromZone {
                    player: ctx.controller,
                    zone: Zone::Trash,
                    index: *index,
                    payment: Payment::PrintedCost { discount: 7 },
                    trigger_on_play: true,
                    enters_suspended: false,
                    then_grant: None,
                }])
            }))
    }),
});
fn delete(ctx: &ActivationCtx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(ids.iter().map(|i| ctx.level(i)));
    let targets = ids
        .into_iter()
        .filter(|i| ctx.level(i).equal_to(min))
        .collect::<Vec<_>>();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE, |_| {
        Ok(Outcome::Sequence(
            Simultaneous::Delete { targets }.into_ops(),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static REACT: EffectBox = EffectBox {
    turn: TurnScope::Always,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| delete(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "BT26-059",
    name: "プルートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::SHAMAN, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(5),
            cost: 4,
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
                "When this card would be played, if your hand has fewer cards than your opponent's, reduce the cost by 6.",
                "このカードが登場するとき、自分の手札が相手より少ないなら、支払うコスト-6。",
                "這張卡片登場時，若我方手牌張數比對方少，耗費的消耗值-6。",
                "当此卡牌将要登场时，若我方持有的手牌少于对方，则需支付的费用-6。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, if it's your turn, you may play 1 [Titan] trait Digimon card from your trash with the cost reduced by 7. This effect can't play [Plutomon].",
                "【登場時】【進化時】【アタック時】[ターン1回]自分の手札1枚を破棄することで、自分のターンなら、自分のトラッシュから、特徴「タイタン族」を持つデジモンカード1枚を支払うコスト-7で登場できる。この効果では、「プルートモン」は登場できない。",
                "【登場時】【進化時】【攻擊時】［每回合1次］廢除我方手牌1張，若是我方回合，從我方廢卡區中，1張擁有「泰坦族」特徵的數碼寶貝卡耗費消耗值-7即可登場。「普路托獸」無法以此效果登場。",
                "【登场时】【进化时】【攻击时】[每回合1次]可丢弃我方的1张手牌，且若在我方的回合中，则可以从我方的废弃区中，以需支付的费用-7登场1张拥有“泰坦族”特征的数码宝贝卡牌。通过此效果无法登场“普路托兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When hands are trashed from, you may delete all of your opponent's lowest level Digimon.",
                "【お互いのターン】[ターン1回]手札が破棄されたとき、最もLv.の低い相手のデジモン全てを消滅できる。",
                "【雙方回合】［每回合1次］手牌被廢除時，可以消滅對方全數Lv.最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当双方的手牌被丢弃时，可以消灭对方所有Lv.数值最低的数码宝贝。",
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
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PAY,
            },
        ),
        REACT.at(When::HandTrashedByEffect),
        REACT.at(When::OpponentHandTrashedByEffect),
    ],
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
        ..body("T539-059-FILL", 3, 1000)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-059-HOST", 5, 7000)
    };
    static TARGET: CardDef = CardDef {
        traits: &[TypeTrait::TITAN],
        play_cost: CardNumber::new(9),
        ..body("T539-059-TARGET", 4, 4000)
    };
    static LOW: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-059-LOW", 3, 3000)
    };
    static TRASHER: CardDef = CardDef {
        number: "T539-059-TRASHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                        player: ctx.controller,
                        indices: vec![0],
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PLAYER: CardDef = CardDef {
        number: "T539-059-PLAYER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: 1 - ctx.controller,
                        zone: Zone::Trash,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        enters_suspended: false,
                        then_grant: None,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-059-SEC",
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
                Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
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
    fn q7074_play_discount_compares_hand_before_removing_the_declared_card() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for other_hand in [1, 2, 3] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
                g.players[1 - seat].hand = vec![FILL.number.into(); other_hand];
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
                let expected = if other_hand > 2 { 3 } else { -3 };
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 { expected } else { -expected }
                );
            }
        }
    }
    #[test]
    fn paid_evolution_plays_just_trashed_titan_at_minus_seven_and_rejects_its_own_name() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TARGET, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                g.players[seat].hand = vec![CARD.number.into(), TARGET.number.into()];
                g.players[seat].trash = vec![CARD.number.into()];
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                        Answer::Optional(None)
                    } else if d.prompt.label.as_ref() == Some(HAND.text()) {
                        Answer::Indices(vec![0])
                    } else if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                        Answer::Optional(None)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .filter(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                        .count(),
                    1
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == TARGET.number)),
                    accept
                );
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        5 - 2 * i32::from(accept)
                    } else {
                        -5 + 2 * i32::from(accept)
                    }
                );
            }
        }
    }
    #[test]
    fn q7076_opponent_turn_can_pay_hand_fee_but_cannot_play_the_benefit() {
        let r = Registry::new(vec![&CARD, &FILL, &TARGET, &PLAYER, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].trash = vec![CARD.number.into(), TARGET.number.into()];
            g.players[seat].hand = vec![FILL.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(10, vec![PLAYER.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 10 }));
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[seat].hand.is_empty());
            assert!(
                !e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == TARGET.number))
            );
        }
    }
    #[test]
    fn either_players_hand_trash_deletes_every_lowest_tie_under_one_shared_once_limit() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &LOW, &TRASHER, &SEC]);
        for seat in 0..2 {
            for first_owner in [seat, 1 - seat] {
                let mut g = setup(first_owner);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(2, vec![TRASHER.number.into()]),
                ];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]),
                    Instance::new(21, vec![LOW.number.into()]),
                    Instance::new(22, vec![HOST.number.into()]),
                    Instance::new(23, vec![TRASHER.number.into()]),
                ];
                g.players[first_owner].hand = vec![FILL.number.into(); 2];
                let mut e = Engine::new(g, &r);
                let action = Action::ActivateMain {
                    iid: if first_owner == seat { 2 } else { 23 },
                };
                let step = input(&mut e, &r, Ok(action.clone()));
                finish(&mut e, &r, step, true);
                assert!(
                    !e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20 || i.iid == 21)
                );
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 22)
                );
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step, true);
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 22)
                );
            }
        }
    }
    #[test]
    fn q7077_real_grankuwagamon_play_combines_its_own_four_discount_with_this_seven() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST,
            &crate::cards::card_bt26_045::CARD,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
            g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
            g.players[1 - seat].hand = vec![FILL.number.into(); 4];
            g.players[seat].trash = vec!["BT26-045".into()];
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
                    .any(|i| i.stack_top().is_some_and(|c| c == "BT26-045"))
            );
            assert_eq!(e.committed().memory, if seat == 0 { 5 } else { -5 });
        }
    }
}
