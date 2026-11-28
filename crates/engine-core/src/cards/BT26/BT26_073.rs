//! BT26-073 Aegiochusmon: Dark / アイギオテュースモン：ダーク — digimon; purple / red; Lv.5; DP 8000; play cost 8.
//! Form: 完全体; Attribute: ワクチン種; Traits: 神人型 / イリアス / TS.
//! Digivolve: [{"colors": ["purple", "red"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Aegiomon]: Cost 3
//! [On Play] [When Digivolving] By deleting this Digimon or returning 1 [Shaman] or [TS] trait card from your trash to the bottom of the deck, delete 1 of your opponent's level 5 or lower Digimon.[On Deletion] You may play 1 [TS] trait card with a play cost of 5 or less from your hand or trash without paying the cost.(Rule) Trait: Has [Wizard] Type.
//! [Special Play Condition] Assembly -2: Lv.4 or lower Digimon card w/[Chronomon] in text or w/[TS] trait
//! inherited_effect (en): ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「アイギオモン」:コスト3
//! 【登場時】【進化時】このデジモンを消滅させるか、自分のトラッシュから、特徴「神人型」/「TS」を持つカード1枚をデッキの下に戻すことで、Lv.5以下の相手のデジモン1体を消滅させる。【消滅時】自分の手札/トラッシュから、特徴「TS」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。〈ルール〉特徴:タイプ「魔人型」を持つ。
//! [特殊登場] アセンブリ-2:Lv.4以下の、「クロノモン」の記述があるか特徴「TS」を持つデジモンカード
//! inherited_effect (ja): ≪Sアタック+1≫（このデジモンがチェックする枚数+1）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「埃癸奧獸」:消耗值3【登場時】【進化時】消滅此數碼寶貝、或從我方廢卡區中，將1張擁有「神人型」/「TS」特徵的卡片放回卡組下面，並消滅對方1隻Lv.5以下的數碼寶貝。【消滅時】從我方手牌/廢卡區中，1張擁有「TS」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。〈規則〉特徵:擁有「魔人型」類型。集結-2:Lv.4以下、有記載「柯羅諾獸」或擁有「TS」特徵的數碼寶貝卡
//! inherited_effect (zh-Hant): 《S攻擊+1》（此數碼寶貝進行確認的張數+1）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“埃癸奥兽”：费用3
//! 【登场时】【进化时】可消灭此数码宝贝，或可从我方的废弃区中，将1张拥有“神人型”/“TS”特征的卡牌放回到卡组最下方，并消灭对方1只等级不高于Lv.5的数码宝贝。
//! 【消灭时】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“TS”特征且登场费用不高于5的卡牌。
//! <规则>特征：拥有类型“魔人型”。
//! 【组装-2：等级不高于Lv.4，且记述有“时空兽”或拥有“TS”特征的数码宝贝卡牌】
//! inherited_effect (zh-Hans): 《安防攻击+1》（此数码宝贝判定的张数+1）
//! security_effect (zh-Hans): none
//! Q&A: Q7098, Q7099.
use crate::card_query::catalog::bt26_073 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_073::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::Either {
        first: (&SELF, AlternativeCost::DeleteSelf),
        second: (
            &RETURN,
            AlternativeCost::ReturnOwnTrashToDeck {
                accept: |d| query::SHAMAN.matches(&d) || query::RETURN_TS.matches(&d),
            },
        ),
        prompt: &PAYMENT,
    },
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &DELETE)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT26-073",
    name: "アイギオテュースモン：ダーク",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::SHAMAN, TypeTrait::ILIAD, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("アイギオモン"),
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
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By deleting this Digimon or returning 1 [Shaman] or [TS] trait card from your trash to the bottom of the deck, delete 1 of your opponent's level 5 or lower Digimon.",
                "【登場時】【進化時】このデジモンを消滅させるか、自分のトラッシュから、特徴「神人型」/「TS」を持つカード1枚をデッキの下に戻すことで、Lv.5以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅此數碼寶貝、或從我方廢卡區中，將1張擁有「神人型」/「TS」特徵的卡片放回卡組下面，並消滅對方1隻Lv.5以下的數碼寶貝。",
                "【登场时】【进化时】可消灭此数码宝贝，或可从我方的废弃区中，将1张拥有“神人型”/“TS”特征的卡牌放回到卡组最下方，并消灭对方1只等级不高于Lv.5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [TS] trait card with a play cost of 5 or less from your hand or trash without paying the cost.",
                "【消滅時】自分の手札/トラッシュから、特徴「TS」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方手牌/廢卡區中，1張擁有「TS」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“TS”特征且登场费用不高于5的卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Security A. +1＞ (This Digimon checks 1 additional security card.)",
                "≪Sアタック+1≫（このデジモンがチェックする枚数+1）",
                "《S攻擊+1》（此數碼寶貝進行確認的張數+1）",
                "《安防攻击+1》（此数码宝贝判定的张数+1）",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlayOrDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(
                        ctx,
                        &[Zone::Hand, Zone::Trash],
                        |d| query::PLAY_TS.matches(&d) && d.printed_play_cost().at_most(5),
                        &PLAY,
                    )
                },
            },
        ),
    ],
    rule_traits: &["魔人型"],
    assembly: Some(AssemblyReq {
        discount: 2,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            count: 1,
            is: |d| {
                d.is_digimon_card()
                    && d.printed_level().at_most(4)
                    && (query::CHRONOMON.matches(&d) || query::ASSEMBLY_TS.matches(&d))
            },
        }]),
    }),
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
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
        ..body("T539-073-FILL", 3, 1000)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T539-073-BLUE", 5, 7000)
    };
    static MATERIAL: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::TS],
        play_cost: CardNumber::new(3),
        ..body("T539-073-MAT", 4, 4000)
    };
    static HIGH_MATERIAL: CardDef = CardDef {
        traits: &[TypeTrait::TS],
        ..body("T539-073-HIGHMAT", 5, 6000)
    };
    static RECRUIT: CardDef = CardDef {
        number: "T539-073-RECRUIT",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::TS],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-073-LOW", 5, 4000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-073-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-073-ENEMY", 6, 10000)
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
        delete_self: bool,
    ) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 + 1 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::ChooseGrouped { combos, zones, .. } =
                d.kind.selection_kind()
            {
                Answer::Indices(
                    combos
                        .iter()
                        .find(|c| {
                            c.iter().any(|i| {
                                zones.get(*i)
                                    == Some(&if delete_self {
                                        CardZone::Battle
                                    } else {
                                        CardZone::Trash
                                    })
                            })
                        })
                        .expect("offered route")
                        .clone(),
                )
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
    fn self_deletion_or_trash_return_both_pay_and_only_deletion_plays_a_ts_recruit() {
        let r = Registry::new(vec![&CARD, &FILL, &MATERIAL, &RECRUIT, &LOW, &ENEMY, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for delete_self in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].hand = vec![CARD.number.into(), RECRUIT.number.into()];
                        g.players[seat].trash = vec![MATERIAL.number.into()];
                        if evolve {
                            g.players[seat].battle =
                                vec![Instance::new(1, vec![MATERIAL.number.into()])]
                        };
                        g.players[1 - seat].battle = vec![
                            Instance::new(20, vec![LOW.number.into()]),
                            Instance::new(21, vec![ENEMY.number.into()]),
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
                        finish(&mut e, &r, step, accept, delete_self);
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
                                .any(|i| i.stack_top().is_some_and(|c| c == CARD.number)),
                            !(accept && delete_self)
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == RECRUIT.number)),
                            accept && delete_self
                        );
                        if accept && !delete_self {
                            assert_eq!(
                                e.committed().players[seat]
                                    .deck
                                    .first()
                                    .map(|c| c.number().as_str()),
                                Some(MATERIAL.number)
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn assembly_requires_a_level_four_or_lower_digimon_for_both_text_and_ts_routes() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &MATERIAL,
            &HIGH_MATERIAL,
            &RECRUIT,
            &SEC,
        ]);
        for seat in 0..2 {
            for n in [
                MATERIAL.number,
                HIGH_MATERIAL.number,
                RECRUIT.number,
                FILL.number,
            ] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash = vec![n.into()];
                let action = Action::Assembly {
                    player: seat,
                    hand_idx: 0,
                    trash_indices: vec![],
                };
                let mut e = Engine::new(g, &r);
                let legal = crate::legal_actions(e.game(), &r).unwrap();
                if n != MATERIAL.number {
                    assert!(!legal.contains(&action));
                    continue;
                }
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step, false, false);
                assert_eq!(e.committed().memory, if seat == 0 { 4 } else { -4 });
                assert_eq!(
                    e.committed().players[seat].battle[0].stack(),
                    vec![MATERIAL.number.to_owned(), CARD.number.to_owned()]
                );
            }
        }
    }
    #[test]
    fn inherited_security_attack_adds_one_check_only_when_buried() {
        let r = Registry::new(vec![&CARD, &FILL, &BLUE, &SEC]);
        for seat in 0..2 {
            for buried in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(
                    1,
                    if buried {
                        vec![CARD.number.into(), BLUE.number.into()]
                    } else {
                        vec![CARD.number.into()]
                    },
                )];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, false, false);
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    4 - usize::from(buried)
                );
            }
        }
    }
}
