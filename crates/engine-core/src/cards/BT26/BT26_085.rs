//! BT26-085 Giant Slayer / 巨神兵器 — digimon; white; no level; DP 14000; play cost 12.
//! Form: None; Attribute: NODATA; Traits: TS.
//! Digivolve: [].
//! effect (en): ＜Collision＞ ＜Reboot＞ ＜Blocker＞[On Play] Until your opponent's turn ends, your opponent's effects can't reduce this Digimon's DP or trash its stacked cards.[All Turns] When this Digimon would leave the battle area, by digivolving it into [Chronomon: Destroy Mode] in the hand or trash without paying the cost, it doesn't leave.
//! [Special Play Condition] Assembly -5: 5 different-level cards w/[Chronomon] in text or w/[Shaman] trait
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): ≪衝突≫≪再起動≫≪ブロッカー≫【登場時】相手のターン終了まで、このデジモンは相手の効果でDPをマイナスされず、重ねられているカードは破棄されない。【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンを手札/トラッシュの「クロノモン：デストロイモード」にコストを支払わず進化させることで、離れない。
//! [特殊登場] アセンブリ-5:「クロノモン」の記述があるか特徴「神人型」を持つLv.の異なるカード5枚
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 《衝突》《再起動》《格擋》【登場時】在對方回合結束前，此數碼寶貝不會因對方的效果減少DP值、疊放的卡片也不會被廢除。【雙方回合】此數碼寶貝即將離開戰鬥區時，使此數碼寶貝不需耗費消耗值進化成手牌/廢卡區中的「柯羅諾獸：毀滅型態」，即不會離開。集結-5:有記載「柯羅諾獸」或擁有「神人型」特徵Lv.不同的卡片5張
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《冲突》《重启》《阻挡者》
//! 【登场时】直到对方的回合结束为止，此数码宝贝不会因对方的效果而减少DP，且重叠的卡牌不会因对方效果而被丢弃。
//! 【双方的回合】当此数码宝贝将要离开战斗区时，可不支付费用将此数码宝贝进化成手牌/废弃区中的“时空兽：毁灭形态”，并使其不会离开。
//! 【组装-5：5张记述有“时空兽”或拥有“神人型”特征且Lv.数值不同的卡牌】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7129, Q7130, Q7210.
use crate::card_query::catalog::bt26_085 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_085::*;
static KEEP: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&EVOLVE),
    payment: CostPlan::One(CostPart::Digivolve {
        host: CostPlacementHost::This,
        card: CostEvolutionCard::HandOrTrash {
            accept: |d| query::DESTROY.matches(&d),
            prompt: &EVOLVE,
        },
        payment: &Payment::WithoutPaying,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-085",
    name: "巨神兵器",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(12),
    attribute: Attribute::NoData,
    traits: &[TypeTrait::TS],
    digivolve: &[],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Collision＞ ＜Reboot＞ ＜Blocker＞",
                "≪衝突≫≪再起動≫≪ブロッカー≫",
                "《衝突》《再起動》《格擋》",
                "《冲突》《重启》《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Until your opponent's turn ends, your opponent's effects can't reduce this Digimon's DP or trash its stacked cards.",
                "【登場時】相手のターン終了まで、このデジモンは相手の効果でDPをマイナスされず、重ねられているカードは破棄されない。",
                "【登場時】在對方回合結束前，此數碼寶貝不會因對方的效果減少DP值、疊放的卡片也不會被廢除。",
                "【登场时】直到对方的回合结束为止，此数码宝贝不会因对方的效果而减少DP，且重叠的卡牌不会因对方效果而被丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, by digivolving it into [Chronomon: Destroy Mode] in the hand or trash without paying the cost, it doesn't leave.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンを手札/トラッシュの「クロノモン：デストロイモード」にコストを支払わず進化させることで、離れない。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，使此數碼寶貝不需耗費消耗值進化成手牌/廢卡區中的「柯羅諾獸：毀滅型態」，即不會離開。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可不支付费用将此数码宝贝进化成手牌/废弃区中的“时空兽：毁灭形态”，并使其不会离开。",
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
                run: |ctx| {
                    Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |iid| {
                        Outcome::Sequence(vec![
                            Op::GrantImmunity {
                                targets: vec![iid.clone()],
                                immunity: Immunity::DpReductionByOpponentEffects,
                                duration: until_their_turn_end(ctx),
                            },
                            Op::GrantImmunity {
                                targets: vec![iid],
                                immunity: Immunity::DigivolutionTrashByEffects,
                                duration: until_their_turn_end(ctx),
                            },
                        ])
                    }))
                },
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &KEEP,
            },
        ),
    ],
    properties: &[Property::Collision, Property::Reboot, Property::Blocker],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::DifferentLevels {
            count: 5,
            is: |d| query::ASSEMBLY_CHRONO.matches(&d) || query::ASSEMBLY_SHAMAN.matches(&d),
            max_level: None,
        },
    }),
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
        ..body("T539-085-FILL", 3, 1000)
    };
    static DELETE: CardDef = CardDef {
        number: "T539-085-DELETE",
        card_type: CardType::Tamer,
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
    static M2: CardDef = CardDef {
        traits: &[TypeTrait::SHAMAN],
        ..body("T539-085-M2", 2, 1000)
    };
    static M3: CardDef = CardDef {
        traits: &[TypeTrait::SHAMAN],
        ..body("T539-085-M3", 3, 1000)
    };
    static M4: CardDef = CardDef {
        traits: &[TypeTrait::SHAMAN],
        ..body("T539-085-M4", 4, 1000)
    };
    static M5: CardDef = CardDef {
        traits: &[TypeTrait::SHAMAN],
        ..body("T539-085-M5", 5, 1000)
    };
    static M6: CardDef = CardDef {
        traits: &[TypeTrait::SHAMAN],
        ..body("T539-085-M6", 6, 1000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-085-SEC",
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
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                let ids = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&ids, &ids).unwrap())
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a)
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn opponent_deletion_can_be_paid_by_actual_destroy_mode_evolution_from_hand_or_trash() {
        let destroy = &crate::cards::card_bt26_060::CARD;
        let r = Registry::new(vec![&CARD, destroy, &FILL, &DELETE, &SEC]);
        for seat in 0..2 {
            for trash in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(1 - seat);
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    if trash {
                        g.players[seat].trash = vec![destroy.number.into()]
                    } else {
                        g.players[seat].hand = vec![destroy.number.into()]
                    }
                    g.players[1 - seat].battle =
                        vec![Instance::new(20, vec![DELETE.number.into()])];
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                    finish(&mut e, &r, step, accept);
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == 1),
                        accept
                    );
                    if accept {
                        assert_eq!(
                            e.committed().players[seat].battle[0]
                                .stack_top()
                                .map(String::as_str),
                            Some(destroy.number)
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn q7210_assembly_requires_five_existing_distinct_levels_and_cannot_use_this_level_less_card() {
        let r = Registry::new(vec![&CARD, &FILL, &M2, &M3, &M4, &M5, &M6, &SEC]);
        for seat in 0..2 {
            for valid in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash = vec![
                    M2.number.into(),
                    M3.number.into(),
                    M4.number.into(),
                    M5.number.into(),
                    if valid { M6.number } else { CARD.number }.into(),
                ];
                let action = Action::Assembly {
                    player: seat,
                    hand_idx: 0,
                    trash_indices: vec![],
                };
                let mut e = Engine::new(g, &r);
                if !valid {
                    assert!(
                        !crate::legal_actions(e.game(), &r)
                            .unwrap()
                            .contains(&action)
                    );
                    continue;
                }
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().players[seat].battle[0].stack().len(), 6);
                assert_eq!(e.committed().memory, if seat == 0 { 3 } else { -3 });
                assert!(
                    crate::collect_modifiers(
                        e.game(),
                        &r,
                        e.committed().players[seat].battle[0].iid
                    )
                    .contains(&Modifier::Immune(Immunity::DpReductionByOpponentEffects))
                );
            }
        }
    }

    #[test]
    fn actual_collision_forces_a_plain_blocker_then_reboot_and_printed_blocker_work_on_the_opponents_turn()
     {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for top in [CARD.number, FILL.number] {
                let real = top == CARD.number;
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![top.into()])];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![FILL.number.into()]),
                    Instance::new(21, vec![FILL.number.into()]),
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
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20),
                    !real
                );
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if real { 5 } else { 4 }
                );
                assert!(e.committed().players[seat].battle[0].suspended);
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().turn, 1 - seat);
                assert_eq!(e.committed().players[seat].battle[0].suspended, !real);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 21,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if real { 5 } else { 4 }
                );
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 21),
                    !real
                );
            }
        }
    }
    static HARASS: CardDef = CardDef {
        number: "T539-085-HARASS",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let target = ctx
                        .all_digimons(Filter::your_digimon())
                        .into_iter()
                        .chain(ctx.all_digimons(Filter::opponent_digimon()))
                        .next();
                    Ok(target.map_or(Outcome::Nothing, |iid| {
                        Outcome::Sequence(vec![
                            Op::ModifyDp {
                                iid: iid.clone(),
                                delta: -3000,
                                duration: Duration::ThisTurn,
                            },
                            Op::TrashTopDigivolution { iid, count: 1 },
                        ])
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn on_play_protection_blocks_opponent_dp_and_stack_trash_but_allows_own_effects_and_expires() {
        let r = Registry::new(vec![&CARD, &M2, &M3, &M4, &M5, &M6, &HARASS, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].trash = vec![
                M2.number.into(),
                M3.number.into(),
                M4.number.into(),
                M5.number.into(),
                M6.number.into(),
            ];
            g.players[seat].battle = vec![Instance::new(2, vec![HARASS.number.into()])];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HARASS.number.into()])];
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
            let host = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|n| n == CARD.number))
                .unwrap()
                .iid;
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, host), 11000);
            assert_eq!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == host)
                    .unwrap()
                    .stack()
                    .len(),
                5
            );
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, host), 14000);
            assert_eq!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == host)
                    .unwrap()
                    .stack()
                    .len(),
                5
            );
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true);
            assert_eq!(crate::effective_dp(e.game(), &r, host), 11000);
            assert_eq!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == host)
                    .unwrap()
                    .stack()
                    .len(),
                4
            );
        }
    }
}
