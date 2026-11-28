//! BT26-022 Sorcermon / ソーサリモン — digimon; blue / yellow; Lv.4; DP 4000; play cost 4.
//! Form: 成熟期; Attribute: ワクチン種; Traits: 魔人型 / ウィッチェルニー / イリアス / TS.
//! Digivolve: [{"colors": ["blue", "yellow"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2
//! [On Play] [When Digivolving] Add your top security card to the hand and ＜Recovery +1＞.[End of Your Turn] If you have a red or purple Digimon, by placing this Digimon as the bottom security card, you may play 1 blue or red [Iliad] trait Digimon card from your hand with the cost reduced by 4.
//! inherited_effect (en): ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it isn't deleted.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.3:コスト2
//! 【登場時】【進化時】自分のセキュリティを上から1枚手札に加え、≪リカバリー+1≫。【自分のターン終了時】赤/紫の自分のデジモンがいるなら、このデジモンをセキュリティの下に置くことで、自分の手札から、特徴「イリアス」を持つ青/赤のデジモンカード1枚を支払うコスト-4で登場できる。
//! inherited_effect (ja): ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から1枚破棄することで、消滅しない）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.3:消耗值2【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌，《復活+1》。【我方回合結束時】若場上存在我方紅色/紫色數碼寶貝，將此數碼寶貝放置在安全區下面，從我方手牌中，1張擁有「伊利亞斯」特徵藍色/紅色的數碼寶貝卡耗費登場消耗值-4即可登場。
//! inherited_effect (zh-Hant): 《壁壘》（此數碼寶貝在對戰中即將消滅時，從我方安全區最上面廢除1張卡片，即不會消滅）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.3：费用2
//! 【登场时】【进化时】将我方安防区最上方的1张卡牌加入手牌，并《恢复+1》。
//! 【我方的回合结束时】若我方的场上存在红色/紫色数码宝贝，则可将此数码宝贝置于安防区的最下方，并可以从我方的手牌中，以需支付的费用-4登场1张拥有“伊利亚斯”特征的蓝色/红色数码宝贝卡牌。
//! inherited_effect (zh-Hans): 《屏障》（当此数码宝贝因战斗将要被消灭时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会被消灭）
//! security_effect (zh-Hans): none
//! Q&A: Q6985.
use crate::card_query::catalog::bt26_022 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_022::*;
fn recover(ctx: &Ctx) -> RunResult {
    let take = ctx
        .game
        .security_len(ctx.controller)
        .checked_sub(1)
        .map(|index| Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![index],
        })
        .into_iter()
        .collect::<Vec<_>>();
    if take.is_empty() {
        return Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]));
    }
    Ok(Outcome::then_sequence(take, |ctx, _| {
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]))
    }))
}
static PAY: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.all_digimons(Filter::your_digimon()).iter().any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|card| card.has_color(Color::Red) || card.has_color(Color::Purple))
        })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST),
        payment: CostPlan::One(CostPart::FieldToSecurity {
            host: CostPlacementHost::This,
            top: false,
            face_up: false,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let candidates = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, id)| {
                    ctx.registry.get(id).is_some_and(|d| {
                        d.is_digimon_card()
                            && query::ILIAD.matches(&d)
                            && (d.has_color(Color::Blue) || d.has_color(Color::Red))
                    })
                })
                .map(|(i, id)| (i, id.clone()))
                .collect::<Vec<_>>();
            if candidates.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let picks = ctx.for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(
                    candidates.iter().map(|(_, c)| c.clone()).collect(),
                    0,
                    1,
                    &PLAY,
                ),
            )?;
            Ok(picks.first().and_then(|i| candidates.get(*i)).map_or(
                Outcome::Nothing,
                |(index, _)| {
                    Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index: *index,
                        payment: Payment::PrintedCost { discount: 4 },
                        trigger_on_play: true,
                        enters_suspended: false,
                        then_grant: None,
                    }])
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT26-022",
    name: "ソーサリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::WIZARD,
        TypeTrait::WITCHELNY,
        TypeTrait::ILIAD,
        TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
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
                "[On Play] [When Digivolving] Add your top security card to the hand and ＜Recovery +1＞.",
                "【登場時】【進化時】自分のセキュリティを上から1枚手札に加え、≪リカバリー+1≫。",
                "【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌，《復活+1》。",
                "【登场时】【进化时】将我方安防区最上方的1张卡牌加入手牌，并《恢复+1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] If you have a red or purple Digimon, by placing this Digimon as the bottom security card, you may play 1 blue or red [Iliad] trait Digimon card from your hand with the cost reduced by 4.",
                "【自分のターン終了時】赤/紫の自分のデジモンがいるなら、このデジモンをセキュリティの下に置くことで、自分の手札から、特徴「イリアス」を持つ青/赤のデジモンカード1枚を支払うコスト-4で登場できる。",
                "【我方回合結束時】若場上存在我方紅色/紫色數碼寶貝，將此數碼寶貝放置在安全區下面，從我方手牌中，1張擁有「伊利亞斯」特徵藍色/紅色的數碼寶貝卡耗費登場消耗值-4即可登場。",
                "【我方的回合结束时】若我方的场上存在红色/紫色数码宝贝，则可将此数码宝贝置于安防区的最下方，并可以从我方的手牌中，以需支付的费用-4登场1张拥有“伊利亚斯”特征的蓝色/红色数码宝贝卡牌。",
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
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| recover(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| recover(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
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
        number: "T538-022-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-022-HOST",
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
        number: "T538-022-DELETE",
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
            } else if !accept && matches!(d.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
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

    static ILIAD: CardDef = CardDef {
        number: "T538-022-ILIAD",
        name: "Iliad",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    static BOSS: CardDef = CardDef {
        number: "T538-022-BOSS",
        name: "Boss",
        card_type: CardType::Digimon,
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        ..CardDef::EMPTY
    };
    #[test]
    fn play_and_evolution_recover_even_with_no_security_to_add_to_hand() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &ILIAD, &BOSS]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for security in [0, 3] {
                    let mut g = setup(seat);
                    g.players[seat].security = vec![SecCard::down(HOST.number.into()); security];
                    g.players[seat].hand = vec![CARD.number.into()];
                    if evolve {
                        g.players[seat].battle = vec![Instance::new(1, vec![FILL.number.into()])];
                    }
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
                    assert_eq!(e.committed().players[seat].security.len(), security.max(1));
                    assert_eq!(
                        e.committed().players[seat].hand.len(),
                        usize::from(security > 0) + usize::from(evolve)
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        11 - usize::from(evolve)
                    );
                }
            }
        }
    }
    #[test]
    fn turn_end_places_this_card_under_security_before_discounted_iliad_play() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &ILIAD, &BOSS]);
        for seat in 0..2 {
            for condition in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    if condition {
                        g.players[seat]
                            .battle
                            .push(Instance::new(2, vec![HOST.number.into()]));
                    }
                    g.players[seat].hand = vec![ILIAD.number.into()];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::Pass));
                    finish(&mut e, &r, step, accept);
                    let paid = condition && accept;
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1),
                        !paid
                    );
                    assert_eq!(
                        e.committed().players[seat].security.len(),
                        5 + usize::from(paid)
                    );
                    assert_eq!(e.committed().players[seat].hand.len(), usize::from(!paid));
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 {
                            if paid { -4 } else { -3 }
                        } else if paid {
                            4
                        } else {
                            3
                        }
                    );
                    if paid {
                        assert_eq!(
                            e.committed().players[seat].security[0].card.as_str(),
                            CARD.number
                        );
                        assert!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == ILIAD.number))
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn inherited_barrier_pays_security_to_survive_a_losing_battle() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &ILIAD, &BOSS]);
        for seat in 0..2 {
            for accept in [false, true] {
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
                finish(&mut e, &r, step, accept);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    accept
                );
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    5 - usize::from(accept)
                );
            }
        }
    }
}
