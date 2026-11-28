//! BT26-055 Giromon / ギロモン — digimon; black; Lv.5; DP 7000; play cost 7.
//! Form: 完全体; Attribute: ワクチン種; Traits: 機雷型 / DM / Ver.3.
//! Digivolve: [{"colors": ["black"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[DM] trait: Cost 3
//! ＜Fragment《2》＞[On Play] [When Digivolving] [Counter] [Once Per Turn] You may place 1 card in your hand face down as this Digimon's bottom digivolution card. Then, you may delete 1 of your Digimon with the [Ver.3] trait and all of your opponent's Digimon with the lowest play cost.
//! inherited_effect (en): [All Turns] [Once Per Turn] When this Digimon would leave the battle area, trash your opponent's top security card.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「DM」を持つLv.4:コスト3
//! ≪フラグメント《2》≫【登場時】【進化時】【カウンター】[ターン1回]自分の手札1枚をこのデジモンの進化元の下に裏向きで置ける。その後、特徴「Ver.3」を持つ自分のデジモン1体と最も登場コストの低い相手のデジモン全てを消滅できる。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]このデジモンがバトルエリアを離れるとき、相手のセキュリティを上から1枚破棄する。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「DM」特徵Lv.4:消耗值3《破碎《2》》【登場時】【進化時】【反擊】［每回合1次］可將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面。之後，可以消滅我方1隻擁有「Ver.3」特徵的數碼寶貝和對方全數登場消耗值最低的數碼寶貝。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，從對方安全區最上面廢除1張卡片。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“DM”特征的Lv.4：费用3
//! 《碎片<2>》
//! 【登场时】【进化时】【反击】[每回合1次]可以将我方1张手牌正面朝下置于此数码宝贝的进化源最下方。此后，可以消灭我方1只拥有“Ver.3”特征的数码宝贝和对方所有登场费用最低的数码宝贝。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，丢弃对方安防区最上方的1张卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7058.
use crate::card_query::catalog::bt26_055 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_055::*;
fn deletion(ctx: &Ctx) -> RunResult {
    let own = ctx.all_digimons(Filter::your_digimon().with_trait(&query::VER3));
    let enemies = extreme_play_cost_iids(
        ctx,
        ctx.all_digimons(Filter::opponent_digimon()),
        Extreme::Lowest,
    );
    if own.is_empty() && enemies.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.optional_selection(&DELETE, |ctx| {
        let mut targets = ctx.pick_from_iids_prompt(own, 1, 1, &DELETE)?;
        targets.extend(enemies);
        Ok(Outcome::Sequence(
            Simultaneous::Delete { targets }.into_ops(),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return Ok(vec![]);
        };
        let Some(index) = ctx
            .pick_cards_prompt(ctx.controller, CardZone::Hand, 0, 1, &STORE)?
            .first()
            .copied()
        else {
            return Ok(vec![]);
        };
        Ok(vec![Op::PlaceFacedownAsDigivolution {
            player: ctx.controller,
            host,
            source: FacedownSource::Hand { index },
        }])
    },
    next: &EffectStage::Process(|ctx, _| deletion(ctx)),
};
static BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    stages: &MAIN,
};

pub static CARD: CardDef = CardDef {
    number: "BT26-055",
    name: "ギロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::MINE, TypeTrait::DM, TypeTrait::VER_3],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
            id: "fragment",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Fragment《2》＞",
                "≪フラグメント《2》≫",
                "《破碎《2》》",
                "《碎片<2>》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [Counter] [Once Per Turn]",
                "【登場時】【進化時】【カウンター】[ターン1回]",
                "【登場時】【進化時】【反擊】［每回合1次］",
                "【登场时】【进化时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [Counter] [Once Per Turn] You may place 1 card in your hand face down as this Digimon's bottom digivolution card. Then, you may delete 1 of your Digimon with the [Ver.3] trait and all of your opponent's Digimon with the lowest play cost.",
                "【登場時】【進化時】【カウンター】[ターン1回]自分の手札1枚をこのデジモンの進化元の下に裏向きで置ける。その後、特徴「Ver.3」を持つ自分のデジモン1体と最も登場コストの低い相手のデジモン全てを消滅できる。",
                "【登場時】【進化時】【反擊】［每回合1次］可將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面。之後，可以消滅我方1隻擁有「Ver.3」特徵的數碼寶貝和對方全數登場消耗值最低的數碼寶貝。",
                "【登场时】【进化时】【反击】[每回合1次]可以将我方1张手牌正面朝下置于此数码宝贝的进化源最下方。此后，可以消灭我方1只拥有“Ver.3”特征的数码宝贝和对方所有登场费用最低的数码宝贝。",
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
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, trash your opponent's top security card.",
                "【お互いのターン】[ターン1回]このデジモンがバトルエリアを離れるとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        BOX.at(When::OnPlayOrDigivolving),
        BOX.at(When::Counter),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
    ],
    properties: &[Property::Fragment { count: 2 }],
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
        ..body("T539-055-FILL", 3, 1000)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T539-055-BLUE", 5, 7000)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Black],
        ..body("T539-055-HOST", 4, 4000)
    };
    static OWN: CardDef = CardDef {
        traits: &[TypeTrait::VER_3],
        ..body("T539-055-OWN", 4, 4000)
    };
    static LOW: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..body("T539-055-LOW", 3, 3000)
    };
    static HIGH: CardDef = CardDef {
        play_cost: CardNumber::new(6),
        ..body("T539-055-HIGH", 4, 5000)
    };
    static LEAVER: CardDef = CardDef {
        number: "T539-055-LEAVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::ReturnToHand {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-055-SEC",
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
    fn finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        store: bool,
        delete: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if d.prompt.label.as_ref() == Some(STORE.text()) && !store {
                Answer::Indices(vec![])
            } else if d.prompt.label.as_ref() == Some(DELETE.text()) && !delete {
                Answer::Optional(None)
            } else if d.prompt.label.as_ref() == Some(DELETE.text()) {
                Answer::Iids(vec![2])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a)
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn play_and_evolution_can_decline_storage_but_still_delete_own_and_all_lowest_cost_ties() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &OWN, &LOW, &HIGH, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for store in [false, true] {
                    for delete in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
                        g.players[seat].battle = vec![Instance::new(2, vec![OWN.number.into()])];
                        if evolve {
                            g.players[seat]
                                .battle
                                .push(Instance::new(1, vec![HOST.number.into()]))
                        };
                        g.players[1 - seat].battle = vec![
                            Instance::new(20, vec![LOW.number.into()]),
                            Instance::new(21, vec![LOW.number.into()]),
                            Instance::new(22, vec![HIGH.number.into()]),
                        ];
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
                        finish(&mut e, &r, step, store, delete);
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 2),
                            !delete
                        );
                        assert_eq!(
                            e.committed().players[1 - seat].battle.len(),
                            if delete { 1 } else { 3 }
                        );
                        assert!(
                            e.committed().players[1 - seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 22)
                        );
                        let h = e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                            .unwrap();
                        assert_eq!(h.stored_facedown().len(), usize::from(store));
                    }
                }
            }
        }
    }
    #[test]
    fn real_counter_deletes_attacker_and_only_one_counter_can_resolve_in_that_attack() {
        let r = Registry::new(vec![&CARD, &FILL, &OWN, &LOW, &HIGH, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(3, vec![CARD.number.into()]),
                Instance::new(2, vec![OWN.number.into()]),
            ];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![LOW.number.into()]),
                Instance::new(21, vec![LOW.number.into()]),
                Instance::new(22, vec![HIGH.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, false, true);
            assert_eq!(e.committed().players[seat].battle.len(), 2);
            assert_eq!(e.committed().players[1 - seat].battle.len(), 1);
            assert_eq!(e.committed().players[seat].security.len(), 5);
        }
    }
    #[test]
    fn inherited_would_leave_trashes_security_for_return_to_hand_without_leaking_from_top() {
        let r = Registry::new(vec![&CARD, &FILL, &BLUE, &LEAVER, &SEC]);
        for seat in 0..2 {
            for buried in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(
                        1,
                        if buried {
                            vec![CARD.number.into(), BLUE.number.into()]
                        } else {
                            vec![CARD.number.into()]
                        },
                    ),
                    Instance::new(10, vec![LEAVER.number.into()]),
                ];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 10 }));
                finish(&mut e, &r, step, false, false);
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1)
                );
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    5 - usize::from(buried)
                );
            }
        }
    }
    #[test]
    fn apocalymon_borrows_giromon_and_can_delete_lowest_enemies_without_an_own_ver3() {
        let apocalymon = crate::cards::card("BT15-102").unwrap();
        let r = Registry::new(vec![&CARD, apocalymon, &FILL, &LOW, &HIGH, &SEC]);
        for seat in 0..2 {
            for execute in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![apocalymon.number.into()])];
                g.players[seat].trash = vec![CARD.number.into()];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]),
                    Instance::new(21, vec![LOW.number.into()]),
                    Instance::new(22, vec![HIGH.number.into()]),
                ];
                let mut e = Engine::new(g, &r);
                let mut step = input(&mut e, &r, Ok(Action::Pass));
                let mut deletion_offered = false;
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else if d.prompt.label.as_ref() == Some(STORE.text()) {
                        Answer::Indices(vec![])
                    } else if d.prompt.label.as_ref() == Some(DELETE.text()) {
                        deletion_offered = true;
                        if execute {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        } else {
                            Answer::Optional(None)
                        }
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(deletion_offered, "the possible enemy half remains optional");
                let game = e.committed();
                assert_eq!(
                    game.players[1 - seat].battle.len(),
                    if execute { 1 } else { 3 }
                );
                assert!(game.players[1 - seat].battle.iter().any(|i| i.iid == 22));
                assert_eq!(game.players[seat].battle.len(), 1);
                assert_eq!(
                    game.players[seat].battle[0].stack(),
                    &[CARD.number, apocalymon.number]
                );
            }
        }
    }
    #[test]
    fn fragment_pays_two_facedown_sources_before_preventing_a_lost_battle() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &SEC,
            crate::cards::card("BT1-084").unwrap(),
        ]);
        for owner in 0..2 {
            for under in 0..=2 {
                for accept in [false, true] {
                    let mut g = setup(owner);
                    g.players[owner].battle = vec![
                        Instance::new(1, vec![CARD.number.into()])
                            .with_facedown_digivolution(vec![FILL.number.into(); under]),
                    ];
                    g.players[1 - owner].battle =
                        vec![Instance::new(20, vec!["BT1-084".into()]).with_suspended(true)];
                    let mut e = Engine::new(g, &r);
                    let mut step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Digimon(20),
                        }),
                    );
                    for _ in 0..48 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let d = e.decision().unwrap();
                        let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                            Answer::Number(0)
                        } else if !accept
                            && d.prompt.cause_deletion.is_some()
                            && matches!(d.kind.selection_kind(), DecisionKind::ChooseCards { .. })
                        {
                            Answer::Indices(vec![])
                        } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(None)
                        } else if d.prompt.intent == PickIntent::Block {
                            Answer::Iids(vec![])
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                        step = answer(&mut e, &r, a);
                    }
                    assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
                    let survived = under == 2 && accept;
                    let host = e.committed().players[owner]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1);
                    assert_eq!(
                        host.is_some(),
                        survived,
                        "owner={owner} under={under} accept={accept}"
                    );
                    if let Some(host) = host {
                        assert_eq!(host.stack().len(), 1);
                        assert!(host.suspended);
                    }
                    assert_eq!(
                        e.committed().players[owner]
                            .trash
                            .iter()
                            .filter(|n| *n == FILL.number)
                            .count(),
                        under
                    );
                    assert_eq!(
                        e.committed().players[owner]
                            .trash
                            .iter()
                            .any(|n| n == CARD.number),
                        !survived
                    );
                    assert!(
                        e.committed().players[1 - owner]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20)
                    );
                }
            }
        }
    }
}
