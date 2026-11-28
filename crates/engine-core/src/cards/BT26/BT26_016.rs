//! BT26-016 Chronomon: Holy Mode / クロノモン：ホーリーモード — digimon; red / yellow; Lv.6; DP 12000; play cost 12.
//! Form: 究極体; Attribute: ワクチン種; Traits: 神人型 / イリアス / TS.
//! Digivolve: [{"colors": ["red", "yellow"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 3
//! ＜Piercing＞ ＜Engage＞ (At the end of your turn, this Digimon may attack.)[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may delete 1 of your opponent's Digimon with as much DP as this Digimon or less. Then, by returning 3 cards in trashes to the bottom of the deck, ＜Recovery +1＞.[All Turns] [Once Per Turn] When this Digimon would leave the battle area, by returning your top security card to the bottom of the deck, it doesn't leave.
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.5:コスト3
//! ≪貫通≫≪急襲≫（自分のターン終了時、このデジモンでアタックできる）【登場時】【進化時】【アタック時】[ターン1回]このデジモンのDP以下の相手のデジモン1体を消滅できる。その後、トラッシュ3枚をデッキの下に戻すことで、≪リカバリー+1≫。【お互いのターン】[ターン1回]このデジモンがバトルエリアを離れるとき、自分のセキュリティを上から1枚デッキの下に戻すことで、離れない。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.5:消耗值3《貫通》《突襲》（我方回合結束時，可使用此數碼寶貝進行攻擊）【登場時】【進化時】【攻擊時】［每回合1次］可以消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。之後，將3張廢卡區中的卡片放回卡組下面，《復活+1》。【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，從我方安全區最上面將1張卡片放回卡組下面，即不會離開。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.5：费用3
//! 《贯通》《急袭》（当我方的回合结束时，可以用此数码宝贝进行攻击）
//! 【登场时】【进化时】【攻击时】[每回合1次]可以消灭对方1只DP不高于此数码宝贝DP的数码宝贝。此后，可将双方废弃区中的合计3张卡牌放回到其卡组最下方，并《恢复+1》。
//! 【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可将我方安防区最上方的1张卡牌放回到卡组最下方，并使此数码宝贝不会离开。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q6976, Q6977, Q6978, Q6979, Q6980, Q6981.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_016::*;
static RECOVER: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashesToDeckBottom {
        count: 3,
        accept: |_| true,
        prompt: &RETURN,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(vec![]);
        };
        Ok(ctx
            .pick_digimon_prompt(
                Filter::opponent_digimon().max_dp(ctx.dp(&me)),
                true,
                &DELETE,
            )?
            .into_iter()
            .map(|iid| Op::Delete { iid })
            .collect())
    },
    next: &RECOVER,
};
static PROTECT: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PROTECT_GATE),
    payment: CostPlan::One(CostPart::ReturnOwnSecurityTopToDeckBottom),
    benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
});
static MAIN_BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    stages: &MAIN,
};

pub static CARD: CardDef = CardDef {
    number: "BT26-016",
    name: "クロノモン：ホーリーモード",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::SHAMAN, TypeTrait::ILIAD, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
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
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Piercing＞ ＜Engage＞ (At the end of your turn, this Digimon may attack.)",
                "≪貫通≫≪急襲≫（自分のターン終了時、このデジモンでアタックできる）",
                "《貫通》《突襲》（我方回合結束時，可使用此數碼寶貝進行攻擊）",
                "《贯通》《急袭》（当我方的回合结束时，可以用此数码宝贝进行攻击）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may delete 1 of your opponent's Digimon with as much DP as this Digimon or less. Then, by returning 3 cards in trashes to the bottom of the deck, ＜Recovery +1＞.",
                "【登場時】【進化時】【アタック時】[ターン1回]このデジモンのDP以下の相手のデジモン1体を消滅できる。その後、トラッシュ3枚をデッキの下に戻すことで、≪リカバリー+1≫。",
                "【登場時】【進化時】【攻擊時】［每回合1次］可以消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。之後，將3張廢卡區中的卡片放回卡組下面，《復活+1》。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以消灭对方1只DP不高于此数码宝贝DP的数码宝贝。此后，可将双方废弃区中的合计3张卡牌放回到其卡组最下方，并《恢复+1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, by returning your top security card to the bottom of the deck, it doesn't leave.",
                "【お互いのターン】[ターン1回]このデジモンがバトルエリアを離れるとき、自分のセキュリティを上から1枚デッキの下に戻すことで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，從我方安全區最上面將1張卡片放回卡組下面，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可将我方安防区最上方的1张卡牌放回到卡组最下方，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        MAIN_BOX.at(When::OnPlay),
        MAIN_BOX.at(When::WhenDigivolving),
        MAIN_BOX.at(When::WhenAttacking),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PROTECT,
            },
        ),
    ],
    properties: &[Property::Piercing, Property::Engage],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-016-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-016-HOST",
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
        number: "T538-016-DELETE",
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
    fn finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        accept: bool,
        expected: &[Refusal],
    ) {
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
        assert_eq!(e.refusals(), expected);
    }

    #[test]
    fn play_returns_three_cards_split_across_both_trashes_before_recovering() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE]);
        for seat in 0..2 {
            for enough in [false, true] {
                let mut g = setup(seat);
                g.memory = if seat == 0 { 10 } else { -10 };
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash = vec![FILL.number.into()];
                g.players[1 - seat].trash = vec![HOST.number.into(); if enough { 2 } else { 1 }];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, true, &[]);
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if enough { 6 } else { 5 }
                );
                assert_eq!(
                    e.committed().players[seat].trash.len(),
                    usize::from(!enough)
                );
                assert_eq!(
                    e.committed().players[1 - seat].trash.len(),
                    usize::from(!enough)
                );
                assert_eq!(
                    e.committed().players[1 - seat].deck.len(),
                    if enough { 13 } else { 11 }
                );
            }
        }
    }
    #[test]
    fn leave_protection_returns_blind_top_security_only_once_per_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![DELETE.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                finish(
                    &mut e,
                    &r,
                    step,
                    accept,
                    if accept {
                        &[Refusal {
                            iid: Some(1),
                            reason: FailReason::Prevented,
                        }]
                    } else {
                        &[]
                    },
                );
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
                assert_eq!(
                    e.committed().players[seat].deck.len(),
                    12 + usize::from(accept)
                );
                if accept {
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                    finish(&mut e, &r, step, true, &[]);
                    assert!(e.committed().players[seat].battle.is_empty());
                    assert_eq!(e.committed().players[seat].security.len(), 4);
                }
            }
        }
    }
    const fn foil(number: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number,
            name: "Foil",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        }
    }
    static EXACT: CardDef = CardDef {
        number: "T538-016-EXACT",
        dp: CardNumber::new(12000),
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..foil("T538-016-EXACT", 5, 12000)
    };
    static ABOVE: CardDef = CardDef {
        number: "T538-016-ABOVE",
        dp: CardNumber::new(13000),
        ..foil("T538-016-ABOVE", 5, 13000)
    };
    static BOOST: CardDef = CardDef {
        number: "T538-016-BOOST",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::ModifyDp {
                        iid: ctx.game.test_reference(1),
                        delta: 2000,
                        duration: Duration::ThisTurn,
                    }]))
                },
            },
        )],
        ..foil("T538-016-BOOST", 3, 3000)
    };
    #[test]
    fn actual_current_dp_bounds_deletion_and_skipped_deletion_still_recovers() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &EXACT, &ABOVE, &BOOST]);
        for seat in 0..2 {
            for boost in [false, true] {
                for decline in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![CARD.number.into()]),
                        Instance::new(2, vec![BOOST.number.into()]),
                    ];
                    g.players[1 - seat].battle = vec![
                        Instance::new(20, vec![EXACT.number.into()]),
                        Instance::new(21, vec![ABOVE.number.into()]),
                    ];
                    g.players[seat].trash = vec![FILL.number.into()];
                    g.players[1 - seat].trash = vec![HOST.number.into(); 2];
                    let mut e = Engine::new(g, &r);
                    if boost {
                        assert_eq!(
                            input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 })),
                            StepResult::Idle
                        );
                    }
                    assert_eq!(
                        input(
                            &mut e,
                            &r,
                            Ok(Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Player
                            })
                        ),
                        StepResult::AwaitDecision
                    );
                    let DecisionKind::ChooseDigimon { options, .. } = e
                        .decision()
                        .expect("actual delete selection")
                        .kind
                        .selection_kind()
                    else {
                        panic!("expected deletion targets")
                    };
                    assert!(options.contains(&20), "equal current DP is included");
                    assert_eq!(
                        options.contains(&21),
                        boost,
                        "actual added DP changes the boundary"
                    );
                    let selected = if boost { 21 } else { 20 };
                    let step = answer(
                        &mut e,
                        &r,
                        Answer::Iids(if decline { vec![] } else { vec![selected] }),
                    );
                    finish(&mut e, &r, step, true, &[]);
                    assert_eq!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .any(|i| i.iid == selected),
                        decline
                    );
                    assert_eq!(
                        e.committed().players[seat].security.len(),
                        6,
                        "the independently payable return3 recovers even when deletion was skipped"
                    );
                }
            }
        }
    }
    #[test]
    fn returning_the_actual_deleted_card_cancels_its_pending_on_deletion() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &EXACT, &ABOVE]);
        for seat in 0..2 {
            for pay in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![EXACT.number.into()]),
                    Instance::new(21, vec![ABOVE.number.into()]),
                ];
                g.players[seat].trash = vec![FILL.number.into(); 2];
                let mut e = Engine::new(g, &r);
                assert_eq!(
                    input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player
                        })
                    ),
                    StepResult::AwaitDecision
                );
                let step = answer(&mut e, &r, Answer::Iids(vec![20]));
                finish(&mut e, &r, step, pay, &[]);
                assert!(
                    !e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
                assert_eq!(
                    e.committed().players[1 - seat].hand.len(),
                    usize::from(!pay),
                    "Q6977: actual return removes the pending original card; declined return lets its Draw1 resolve"
                );
                assert_eq!(
                    e.committed().players[1 - seat].deck.len(),
                    if pay { 13 } else { 11 }
                );
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if pay { 6 } else { 5 }
                );
            }
        }
    }
    #[test]
    fn printed_piercing_checks_security_after_battle_without_using_the_delete_prefix() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![HOST.number.into()]).with_suspended(true)];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(20),
                }),
            );
            for _ in 0..12 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("actual pick");
                let requested = if d.prompt.label.as_ref()
                    == Some(crate::decision::prompt::catalog::bt26_016::DELETE.text())
                {
                    Answer::Iids(vec![])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, requested);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            assert!(
                e.events().iter().any(|ev| matches!(
                    ev,
                    ClientEvent::Deleted {
                        cause: Cause::Battle,
                        ..
                    }
                )),
                "actual battle, not the preceding optional effect, caused deletion"
            );
        }
    }
    #[test]
    fn printed_engage_attacks_at_actual_turn_end_and_keeps_summoning_sickness() {
        let r = Registry::new(vec![&CARD, &FILL]);
        for seat in 0..2 {
            for sick in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle =
                    vec![Instance::new(1, vec![CARD.number.into()]).with_played_this_turn(sick)];
                let mut e = Engine::new(g, &r);
                let mut step = input(&mut e, &r, Ok(Action::Pass));
                for _ in 0..20 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("real turn-end attack");
                    let requested = match d.kind.selection_kind() {
                        DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                        DecisionKind::ChooseMode {
                            labels, decline, ..
                        } => Answer::Number(
                            (0..labels.len())
                                .find(|i| Some(*i) != *decline)
                                .expect("offered attack mode") as i32,
                        ),
                        _ => crate::card_test_choices::first_complete_selection(&d.kind),
                    };
                    step = answer(&mut e, &r, requested);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(e.committed().turn, 1 - seat);
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if sick { 5 } else { 4 }
                );
                assert_eq!(e.committed().players[seat].battle[0].suspended, !sick);
            }
        }
    }
    #[test]
    fn actual_evolution_then_attack_shares_the_delete_recovery_frame_use() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].trash = vec![FILL.number.into(); 3];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![FILL.number.into()]),
                Instance::new(21, vec![FILL.number.into()]),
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
            finish(&mut e, &r, step, true, &[]);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert_eq!(e.committed().players[seat].security.len(), 6);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true, &[]);
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 21),
                "the attack cannot reuse the evolution's once-per-turn deletion"
            );
            assert_eq!(e.committed().players[seat].security.len(), 6);
        }
    }
}
