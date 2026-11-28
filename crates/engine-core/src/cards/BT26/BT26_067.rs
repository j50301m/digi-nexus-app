//! BT26-067 Wizardmon / ウィザーモン — digimon; purple / red; Lv.4; DP 4000; play cost 4.
//! Form: 成熟期; Attribute: データ種; Traits: 魔人型 / ウィッチェルニー / イリアス / TS.
//! Digivolve: [{"colors": ["purple", "red"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2
//! [On Play] [When Digivolving] ＜Draw 1＞ and trash 1 card in your hand.[End of Your Turn] If you have a blue or yellow Digimon, by returning this Digimon to the bottom of the deck, you may play 1 red or blue Digimon card with the [Iliad] trait from your trash with the cost reduced by 4.
//! inherited_effect (en): ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.3:コスト2
//! 【登場時】【進化時】≪1ドロー≫し、自分の手札1枚を破棄する。【自分のターン終了時】青/黄の自分のデジモンがいるなら、このデジモンをデッキの下に戻すことで、自分のトラッシュから、特徴「イリアス」を持つ赤/青のデジモンカード1枚を支払うコスト-4で登場できる。
//! inherited_effect (ja): ≪道連れ≫（このデジモンだけがバトルで消滅したとき、バトルした相手のデジモンを消滅させる）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.3:消耗值2【登場時】【進化時】《1抽》、廢除我方手牌1張。【我方回合結束時】若場上存在我方藍色/黃色數碼寶貝，將此數碼寶貝放回卡組下面，從我方廢卡區中，1張擁有「伊利亞斯」特徵紅色/藍色的數碼寶貝卡耗費消耗值-4即可登場。
//! inherited_effect (zh-Hant): 《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.3：费用2
//! 【登场时】【进化时】《抽1张卡》，并丢弃我方的1张手牌。
//! 【我方的回合结束时】若我方的场上存在蓝色/黄色数码宝贝，则可将此数码宝贝放回到卡组最下方，并可以从我方的废弃区中，以需支付的费用-4登场1张拥有“伊利亚斯”特征的红色/蓝色数码宝贝卡牌。
//! inherited_effect (zh-Hans): 《同归于尽》（当因战斗仅有此数码宝贝被消灭时，消灭进行战斗的对方数码宝贝）
//! security_effect (zh-Hans): none
use crate::card_query::catalog::bt26_067 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_067::*;
static RETURN: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.all_digimons(Filter::your_digimon())
            .into_iter()
            .any(|id| {
                top_card_def(ctx.game, ctx.registry, id)
                    .is_some_and(|d| d.has_color(Color::Blue) || d.has_color(Color::Yellow))
            })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _| {
            let candidates = ctx
                .game
                .trash(ctx.controller)
                .iter()
                .enumerate()
                .filter(|(_, id)| {
                    ctx.registry.get(id).is_some_and(|d| {
                        d.is_digimon_card()
                            && query::ILIAD.matches(&d)
                            && (d.has_color(Color::Red) || d.has_color(Color::Blue))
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
                .and_then(|index| candidates.get(*index))
                .map_or(Outcome::Nothing, |(index, _)| {
                    Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Trash,
                        index: *index,
                        payment: Payment::PrintedCost { discount: 4 },
                        trigger_on_play: true,
                        enters_suspended: false,
                        then_grant: None,
                    }])
                }))
        }),
    }),
};
pub static CARD: CardDef = CardDef {
    number: "BT26-067",
    name: "ウィザーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[
        TypeTrait::WIZARD,
        TypeTrait::WITCHELNY,
        TypeTrait::ILIAD,
        TypeTrait::TS,
    ],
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜Draw 1＞ and trash 1 card in your hand.",
                "【登場時】【進化時】≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【登場時】【進化時】《1抽》、廢除我方手牌1張。",
                "【登场时】【进化时】《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] If you have a blue or yellow Digimon, by returning this Digimon to the bottom of the deck, you may play 1 red or blue Digimon card with the [Iliad] trait from your trash with the cost reduced by 4.",
                "【自分のターン終了時】青/黄の自分のデジモンがいるなら、このデジモンをデッキの下に戻すことで、自分のトラッシュから、特徴「イリアス」を持つ赤/青のデジモンカード1枚を支払うコスト-4で登場できる。",
                "【我方回合結束時】若場上存在我方藍色/黃色數碼寶貝，將此數碼寶貝放回卡組下面，從我方廢卡區中，1張擁有「伊利亞斯」特徵紅色/藍色的數碼寶貝卡耗費消耗值-4即可登場。",
                "【我方的回合结束时】若我方的场上存在蓝色/黄色数码宝贝，则可将此数码宝贝放回到卡组最下方，并可以从我方的废弃区中，以需支付的费用-4登场1张拥有“伊利亚斯”特征的红色/蓝色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)",
                "≪道連れ≫（このデジモンだけがバトルで消滅したとき、バトルした相手のデジモンを消滅させる）",
                "《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）",
                "《同归于尽》（当因战斗仅有此数码宝贝被消灭时，消灭进行战斗的对方数码宝贝）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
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
        ..body("T539-067-FILL", 3, 1000)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T539-067-BLUE", 5, 7000)
    };
    static TARGET: CardDef = CardDef {
        colors: &[Color::Red],
        traits: &[TypeTrait::ILIAD],
        play_cost: CardNumber::new(6),
        ..body("T539-067-TARGET", 4, 4000)
    };
    static WRONG: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::ILIAD],
        play_cost: CardNumber::new(6),
        ..body("T539-067-WRONG", 4, 4000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-067-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-067-ENEMY", 5, 10000)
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
    fn actual_play_and_evolution_draw_before_the_mandatory_hand_trash() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                if evolve {
                    g.players[seat].battle = vec![Instance::new(1, vec![FILL.number.into()])];
                }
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
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    11 - usize::from(evolve)
                );
                assert_eq!(e.committed().players[seat].hand.len(), usize::from(evolve));
                assert_eq!(e.committed().players[seat].trash.len(), 1);
            }
        }
    }
    #[test]
    fn end_turn_returns_self_only_with_a_blue_or_yellow_ally_then_pays_the_discounted_trash_play() {
        let r = Registry::new(vec![&CARD, &FILL, &BLUE, &TARGET, &WRONG, &SEC]);
        for seat in 0..2 {
            for blue in [false, true] {
                for valid in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![CARD.number.into()]),
                            Instance::new(
                                2,
                                vec![if blue { BLUE.number } else { FILL.number }.into()],
                            ),
                        ];
                        g.players[seat].trash =
                            vec![if valid { TARGET.number } else { WRONG.number }.into()];
                        let mut e = Engine::new(g, &r);
                        let step = input(&mut e, &r, Ok(Action::Pass));
                        finish(&mut e, &r, step, accept);
                        let returned = blue && accept;
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1),
                            !returned
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == TARGET.number)),
                            returned && valid
                        );
                        if returned {
                            assert_eq!(
                                e.committed().players[seat]
                                    .deck
                                    .first()
                                    .map(|c| c.number().as_str()),
                                Some(CARD.number)
                            );
                        }
                        assert_eq!(e.committed().turn, 1 - seat);
                        let expected = 3 + 2 * i32::from(returned && valid);
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 { -expected } else { expected }
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn inherited_retaliation_deletes_the_winning_battler_but_top_card_has_no_retaliation() {
        let r = Registry::new(vec![&CARD, &FILL, &BLUE, &ENEMY, &SEC]);
        for seat in 0..2 {
            for buried in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![if buried {
                    Instance::new(1, vec![CARD.number.into(), BLUE.number.into()])
                } else {
                    Instance::new(1, vec![CARD.number.into()])
                }];
                g.players[1 - seat].battle =
                    vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true)];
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
                assert!(e.committed().players[seat].battle.is_empty());
                assert_eq!(
                    e.committed().players[1 - seat].battle.len(),
                    usize::from(!buried)
                );
            }
        }
    }
}
