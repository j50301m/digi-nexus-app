//! BT26-014 Darumamon / ダルマモン — digimon; red / yellow; Lv.5; DP 7000; play cost 7.
//! Form: 完全体; Attribute: ワクチン種; Traits: 突然変異型 / シャンバラ / TB.
//! Digivolve: [{"colors": ["red", "yellow"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[Shambala] trait: Cost 3
//! [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 7000 DP or less.[On Deletion] You may return 1 [Shambala] trait card from your trash to the hand. Then, you may play 1 [TB] trait Digimon card with 6000 DP or less from your hand without paying the cost.
//! [Special Play Condition] Assembly -2: Lv.4 or lower [TB] trait card
//! inherited_effect (en): [On Deletion] You may play 1 [TB] trait Digimon card with 6000 DP or less from your hand without paying the cost.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「シャンバラ」を持つLv.4:コスト3
//! 【登場時】【進化時】DP7000以下の相手のデジモン1体を消滅させる。【消滅時】自分のトラッシュから、特徴「シャンバラ」を持つカード1枚を手札に戻せる。その後、自分の手札から、特徴「TB」を持つDP6000以下のデジモンカード1枚をコストを支払わず登場できる。
//! [特殊登場] アセンブリ-2:特徴「TB」を持つLv.4以下のカード
//! inherited_effect (ja): 【消滅時】自分の手札から、特徴「TB」を持つDP6000以下のデジモンカード1枚をコストを支払わず登場できる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「香巴拉」特徵Lv.4:消耗值3【登場時】【進化時】消滅對方1隻DP值7000以下的數碼寶貝。【消滅時】從我方廢卡區中，可將1張擁有「香巴拉」特徵的卡片放回手牌。之後，從我方手牌中，1張擁有「TB」特徵DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。集結-2:擁有「TB」特徵Lv.4以下的卡片
//! inherited_effect (zh-Hant): 【消滅時】從我方手牌中，1張擁有「TB」特徵DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“香巴拉”特征的Lv.4：费用3
//! 【登场时】【进化时】消灭对方1只DP不高于7000的数码宝贝。
//! 【消灭时】可以从我方的废弃区中，将1张拥有“香巴拉”特征的卡牌放回到手牌中。此后，可以从我方的手牌中，不支付费用登场1张拥有“TB”特征且DP不高于6000的数码宝贝卡牌。
//! 【组装-2：拥有“TB”特征且等级不高于Lv.4的卡牌】
//! inherited_effect (zh-Hans): 【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“TB”特征且DP不高于6000的数码宝贝卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q6969.
use crate::card_query::catalog::bt26_014 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_014::*;
fn delete(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon().max_dp(7000), false, &DELETE)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
fn play(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        pick_free_play_from_zones_offered(
            ctx,
            &[Zone::Hand],
            |d| d.is_digimon_card() && d.printed_dp().at_most(6000) && query::PLAY_TB.matches(&d),
            &PLAY,
        )?
        .into_iter()
        .collect(),
    ))
}
fn on_deletion(ctx: &Ctx) -> RunResult {
    let cards = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::SHAMBALA.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect::<Vec<_>>();
    let Some(index) = ctx
        .pick_from_cards_zoned_prompt(
            cards.iter().map(|(_, c)| c.clone()).collect(),
            vec![CardZone::Trash; cards.len()],
            0,
            1,
            &RETURN,
        )?
        .first()
        .and_then(|i| cards.get(*i))
        .map(|(i, _)| *i)
    else {
        return play(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Trash,
            indices: vec![index],
        }],
        |ctx, _| play(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-014",
    name: "ダルマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::MUTANT, TypeTrait::SHAMBALA, TypeTrait::TB],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(4),
            cost: 3,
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 7000 DP or less.",
                "【登場時】【進化時】DP7000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值7000以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于7000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may return 1 [Shambala] trait card from your trash to the hand. Then, you may play 1 [TB] trait Digimon card with 6000 DP or less from your hand without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴「シャンバラ」を持つカード1枚を手札に戻せる。その後、自分の手札から、特徴「TB」を持つDP6000以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方廢卡區中，可將1張擁有「香巴拉」特徵的卡片放回手牌。之後，從我方手牌中，1張擁有「TB」特徵DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，将1张拥有“香巴拉”特征的卡牌放回到手牌中。此后，可以从我方的手牌中，不支付费用登场1张拥有“TB”特征且DP不高于6000的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [TB] trait Digimon card with 6000 DP or less from your hand without paying the cost.",
                "【消滅時】自分の手札から、特徴「TB」を持つDP6000以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方手牌中，1張擁有「TB」特徵DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“TB”特征且DP不高于6000的数码宝贝卡牌。",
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
                run: |ctx| delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        pick_free_play_from_zones_gated(
                            ctx,
                            &[Zone::Hand],
                            |d| {
                                d.is_digimon_card()
                                    && d.printed_dp().at_most(6000)
                                    && query::INHERITED_TB.matches(&d)
                            },
                            &PLAY,
                        )?
                        .into_iter()
                        .collect(),
                    ))
                },
            },
        ),
    ],
    assembly: Some(AssemblyReq {
        discount: 2,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            is: |d| query::ASSEMBLY_TB.matches(&d) && d.printed_level().at_most(4),
            count: 1,
            level: None,
        }]),
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-014-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-014-HOST",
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
        number: "T538-014-DELETE",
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
        assert!(e.refusals().is_empty(), "{:?}", e.refusals());
    }

    static PLAY: CardDef = CardDef {
        number: "T538-014-PLAY",
        name: "Playable",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        traits: &[TypeTrait::TB],
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T538-014-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn on_play_and_evolution_delete_seven_thousand_dp_but_not_nine_thousand() {
        for seat in 0..2 {
            for evolve in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                if evolve {
                    g.players[seat].battle = vec![Instance::new(
                        1,
                        vec![crate::cards::card_bt26_012::CARD.number.into()],
                    )];
                }
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![TARGET.number.into()]),
                    Instance::new(21, vec![HOST.number.into()]),
                ];
                let r = Registry::new(vec![
                    &CARD,
                    &FILL,
                    &HOST,
                    &DELETE,
                    &PLAY,
                    &TARGET,
                    &crate::cards::card_bt26_012::CARD,
                ]);
                let mut e = Engine::new(g, &r);
                let a = if evolve {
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
                let step = input(&mut e, &r, Ok(a));
                finish(&mut e, &r, step, true);
                assert!(
                    !e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 21)
                );
            }
        }
    }
    #[test]
    fn deletion_can_return_itself_and_still_finish_the_free_play() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &PLAY, &TARGET]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].hand = vec![PLAY.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![DELETE.number.into()])];
            let mut e = Engine::new(g, &r);
            let before = e.committed().memory;
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].hand.len(), 1);
            assert_eq!(e.committed().players[seat].hand[0], CARD.number);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == PLAY.number))
            );
            assert_eq!(e.committed().memory, before);
        }
    }
    #[test]
    fn inherited_deletion_plays_tb_from_hand_and_assembly_uses_a_lower_level_tb() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &PLAY, &TARGET]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[seat].hand = vec![PLAY.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![DELETE.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[seat].hand.is_empty());
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(PLAY.number)
            );
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].trash = vec![PLAY.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Assembly {
                    player: seat,
                    hand_idx: 0,
                    trash_indices: vec![],
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().memory, if seat == 0 { 5 } else { -5 });
            assert_eq!(
                e.committed().players[seat].battle[0].stack(),
                vec![PLAY.number.to_string(), CARD.number.to_string()]
            );
        }
    }
}
