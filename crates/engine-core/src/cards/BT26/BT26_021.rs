//! BT26-021 Gekomon / ゲコモン — digimon; blue / purple; Lv.4; DP 4000; play cost 4.
//! Form: 成熟期; Attribute: ウィルス種; Traits: 両生類型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["blue", "purple"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2
//! [On Play] [When Digivolving] 1 of your [TS] trait Digimon's attack target can't change for the turn.[Main] [Once Per Turn] You may play 1 [TS] trait Tamer card from your trash with the cost reduced by 2.
//! inherited_effect (en): [All Turns] [Once Per Turn] When a Digimon attacks, by trashing 1 card in your hand, trash the bottom 2 digivolution cards of 1 of your opponent's Digimon.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.3:コスト2
//! 【登場時】【進化時】ターン終了まで、特徴「TS」を持つ自分のデジモン1体のアタックの対象は変更されない。【メイン】[ターン1回]自分のトラッシュから、特徴「TS」を持つテイマーカード1枚を支払うコスト-2で登場できる。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]デジモンがアタックしたとき、自分の手札1枚を破棄することで、相手のデジモン1体の進化元を下から2枚破棄する。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.3:消耗值2【登場時】【進化時】在回合結束前，我方1隻擁有「TS」特徵的數碼寶貝的攻擊對象無法變更。【主要】［每回合1次］從我方廢卡區中，1張擁有「TS」特徵的馴獸師卡耗費消耗值-2即可登場。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］數碼寶貝攻擊時，廢除我方手牌1張，並從下面廢除對方1隻數碼寶貝的進化元卡2張。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.3：费用2
//! 【登场时】【进化时】直到回合结束为止，我方1只拥有“TS”特征的数码宝贝的攻击对象不会被变更。
//! 【主要】[每回合1次]可以从我方的废弃区中，以需支付的费用-2登场1张拥有“TS”特征的驯兽师卡牌。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当数码宝贝进行攻击时，可丢弃我方的1张手牌，并丢弃对方1只数码宝贝最下方的2张进化源。
//! security_effect (zh-Hans): none
//! Q&A: Q6983, Q6984.
use crate::card_query::catalog::bt26_021 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_021::*;
fn protect(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(
            Filter::your_digimon().with_trait(&query::TARGET_TS),
            false,
            &TARGET,
        )?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::AttackTargetChange,
                duration: Duration::ThisTurn,
            }])
        }))
}
fn play(ctx: &ActivationCtx) -> RunResult {
    let candidates = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry
                .get(id)
                .is_some_and(|d| d.is_tamer_card() && query::PLAY_TS.matches(&d))
        })
        .map(|(i, id)| (i, id.clone()))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_zoned_prompt(
                candidates.iter().map(|(_, c)| c.clone()).collect(),
                vec![CardZone::Trash; candidates.len()],
                1,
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
                    payment: Payment::PrintedCost { discount: 2 },
                    trigger_on_play: true,
                    enters_suspended: false,
                    then_grant: None,
                }])
            }))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static INHERITED: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &UNDER)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                    iid,
                    count: Declared::Fixed(2),
                }])
            }))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-021",
    name: "ゲコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::AMPHIBIAN, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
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
                "[On Play] [When Digivolving] 1 of your [TS] trait Digimon's attack target can't change for the turn.",
                "【登場時】【進化時】ターン終了まで、特徴「TS」を持つ自分のデジモン1体のアタックの対象は変更されない。",
                "【登場時】【進化時】在回合結束前，我方1隻擁有「TS」特徵的數碼寶貝的攻擊對象無法變更。",
                "【登场时】【进化时】直到回合结束为止，我方1只拥有“TS”特征的数码宝贝的攻击对象不会被变更。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] You may play 1 [TS] trait Tamer card from your trash with the cost reduced by 2.",
                "【メイン】[ターン1回]自分のトラッシュから、特徴「TS」を持つテイマーカード1枚を支払うコスト-2で登場できる。",
                "【主要】［每回合1次］從我方廢卡區中，1張擁有「TS」特徵的馴獸師卡耗費消耗值-2即可登場。",
                "【主要】[每回合1次]可以从我方的废弃区中，以需支付的费用-2登场1张拥有“TS”特征的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a Digimon attacks, by trashing 1 card in your hand, trash the bottom 2 digivolution cards of 1 of your opponent's Digimon.",
                "【お互いのターン】[ターン1回]デジモンがアタックしたとき、自分の手札1枚を破棄することで、相手のデジモン1体の進化元を下から2枚破棄する。",
                "【雙方回合】［每回合1次］數碼寶貝攻擊時，廢除我方手牌1張，並從下面廢除對方1隻數碼寶貝的進化元卡2張。",
                "【双方的回合】[每回合1次]当数码宝贝进行攻击时，可丢弃我方的1张手牌，并丢弃对方1只数码宝贝最下方的2张进化源。",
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
                run: |ctx| protect(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| protect(ctx),
            },
        ),
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: play,
            },
        ),
        Effect::staged(
            When::WhenAnyDigimonAttacks,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED,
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
        number: "T538-021-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-021-HOST",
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
        number: "T538-021-DELETE",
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
        number: "T538-021-TAMER",
        name: "TS Tamer",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    #[test]
    fn play_and_evolution_protect_a_ts_attack_target_and_main_plays_trash_tamer() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            for evolve in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                if evolve {
                    g.players[seat]
                        .battle
                        .push(Instance::new(2, vec![FILL.number.into()]));
                }
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash = vec![TAMER.number.into()];
                let mut e = Engine::new(g, &r);
                let a = if evolve {
                    Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 2,
                    }
                } else {
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }
                };
                let step = input(&mut e, &r, Ok(a));
                finish(&mut e, &r, step, true);
                let b = CardBoard::test_full(e.game(), seat);
                assert!(b.restricted(&r, &b.test_reference(1), Restriction::AttackTargetChange));
                let card = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                    .expect("Gekomon")
                    .iid;
                let before = e.committed().memory;
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: card }));
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().memory,
                    before + if seat == 0 { -3 } else { 3 }
                );
                assert!(e.committed().players[seat].trash.is_empty());
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == TAMER.number))
                );
            }
        }
    }
    #[test]
    fn either_players_attack_trashes_two_bottom_sources_only_once_per_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            for own in [false, true] {
                let mut g = setup(if own { seat } else { 1 - seat });
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into(), HOST.number.into()]),
                    Instance::new(2, vec![HOST.number.into()]),
                ];
                g.players[seat].hand = vec![FILL.number.into(); 2];
                g.players[1 - seat].battle = vec![
                    Instance::new(
                        20,
                        vec![FILL.number.into(), FILL.number.into(), HOST.number.into()],
                    ),
                    Instance::new(
                        21,
                        vec![FILL.number.into(), FILL.number.into(), HOST.number.into()],
                    ),
                ];
                let mut e = Engine::new(g, &r);
                for attacker in if own { [1, 2] } else { [20, 21] } {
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
                assert_eq!(e.committed().players[seat].hand.len(), 1);
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 20)
                        .expect("first target")
                        .stack()
                        .len(),
                    1
                );
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 21)
                        .expect("second target")
                        .stack()
                        .len(),
                    3
                );
            }
        }
    }
    static REAL_BLOCKER: CardDef = CardDef {
        number: "T538-021-BLOCKER",
        name: "Actual blocker",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_target_lock_prevents_a_real_block_switch_and_expiry_restores_it() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &REAL_BLOCKER]);
        for seat in 0..2 {
            for expired in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![REAL_BLOCKER.number.into()])];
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
                if expired {
                    for _ in 0..2 {
                        let step = input(&mut e, &r, Ok(Action::Pass));
                        finish(&mut e, &r, step, false);
                    }
                }
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                if step == StepResult::AwaitDecision {
                    assert_eq!(
                        e.decision().expect("actual block").prompt.intent,
                        PickIntent::Block
                    );
                    step = answer(&mut e, &r, Answer::Iids(vec![20]));
                }
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if expired { 5 } else { 4 }
                );
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20),
                    !expired
                );
            }
        }
    }
}
