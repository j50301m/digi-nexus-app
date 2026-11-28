//! BT26-054 Andromon / アンドロモン — digimon; black / yellow; Lv.5; DP 7000; play cost 7.
//! Form: 完全体; Attribute: ワクチン種; Traits: サイボーグ型 / CS.
//! Digivolve: [{"colors": ["black", "yellow"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3
//! [On Play] [When Digivolving] You may play 1 [CS] trait Tamer card from your hand without paying the cost. This effect can't play cards with the same name as any of your Tamers.[All Turns] [Once Per Turn] When effects place [CS] trait Digimon cards in this Digimon's digivolution cards, this Digimon may digivolve into a [CS] trait Digimon card in the hand without paying the cost.
//! inherited_effect (en): [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「CS」を持つLv.4:コスト3
//! 【登場時】【進化時】自分の手札から、特徴「CS」を持つテイマーカード1枚をコストを支払わず登場できる。この効果では、自分のテイマーと同じ名称のカードは登場できない。【お互いのターン】[ターン1回]このデジモンの進化元に特徴「CS」を持つデジモンカードが効果で置かれたとき、このデジモンを手札の特徴「CS」を持つデジモンカードにコストを支払わず進化できる。
//! inherited_effect (ja): 【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「CS」特徵Lv.4:消耗值3【登場時】【進化時】從我方手牌中，1張擁有「CS」特徵的馴獸師卡不需耗費消耗值即可登場。以此效果，和我方馴獸師相同名稱的卡片無法登場。【雙方回合】［每回合1次］擁有「CS」特徵的數碼寶貝卡因效果放置在此數碼寶貝的進化元時，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「CS」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): 【對方回合】［每回合1次］對方數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“CS”特征的Lv.4：费用3
//! 【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张拥有“CS”特征的驯兽师卡牌。通过此效果无法登场与我方场上的驯兽师名称相同的卡牌。
//! 【双方的回合】[每回合1次]当拥有“CS”特征的数码宝贝卡牌因效果被置于此数码宝贝的进化源中时，可以不支付费用将此数码宝贝进化成手牌中拥有“CS”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。
//! security_effect (zh-Hans): none
//! Q&A: Q7056, Q7057.
use crate::card_query::catalog::bt26_054 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_054::*;
fn play(ctx: &ActivationCtx) -> RunResult {
    let tamers = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect::<Vec<_>>();
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| {
            d.is_tamer_card()
                && query::PLAY_CS.matches(&d)
                && !tamers
                    .iter()
                    .any(|id| ctx.game.shares_name_with_card(ctx.registry, id, d))
        },
        &PLAY,
    )
}
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::bt26_054::RESPECT.mode();
    let slots = ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &mode,
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && query::EVOLVE_CS.matches(&d),
    );
    if slots.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVOLVE, |ctx| {
        let cards = slots
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(hand_index) = ctx
            .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
            .first()
            .and_then(|i| slots.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn redirect(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    ctx.activate_selection(&REDIRECT, |_| {
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(host),
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-054",
    name: "アンドロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::CYBORG, TypeTrait::CS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
            traits: &["CS"],
            level: Some(4),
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
                "[On Play] [When Digivolving] You may play 1 [CS] trait Tamer card from your hand without paying the cost. This effect can't play cards with the same name as any of your Tamers.",
                "【登場時】【進化時】自分の手札から、特徴「CS」を持つテイマーカード1枚をコストを支払わず登場できる。この効果では、自分のテイマーと同じ名称のカードは登場できない。",
                "【登場時】【進化時】從我方手牌中，1張擁有「CS」特徵的馴獸師卡不需耗費消耗值即可登場。以此效果，和我方馴獸師相同名稱的卡片無法登場。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张拥有“CS”特征的驯兽师卡牌。通过此效果无法登场与我方场上的驯兽师名称相同的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects place [CS] trait Digimon cards in this Digimon's digivolution cards, this Digimon may digivolve into a [CS] trait Digimon card in the hand without paying the cost.",
                "【お互いのターン】[ターン1回]このデジモンの進化元に特徴「CS」を持つデジモンカードが効果で置かれたとき、このデジモンを手札の特徴「CS」を持つデジモンカードにコストを支払わず進化できる。",
                "【雙方回合】［每回合1次］擁有「CS」特徵的數碼寶貝卡因效果放置在此數碼寶貝的進化元時，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「CS」特徵的數碼寶貝卡。",
                "【双方的回合】[每回合1次]当拥有“CS”特征的数码宝贝卡牌因效果被置于此数码宝贝的进化源中时，可以不支付费用将此数码宝贝进化成手牌中拥有“CS”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターン1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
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
                run: |ctx| play(ctx),
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::UnderPlaced{placed,..} if placed_digimon_has_trait(placed,ctx.registry,&[&query::PLACED_CS])),
                )),
                run: |ctx| evolve(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| redirect(ctx),
            },
        ),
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
        ..body("T539-054-FILL", 3, 1000)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T539-054-BLUE", 5, 7000)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Black],
        ..body("T539-054-HOST", 4, 4000)
    };
    static TAMER: CardDef = CardDef {
        number: "T539-054-TAMER",
        name: "Unique",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::CS],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ALIAS: CardDef = CardDef {
        number: "T539-054-ALIAS",
        name: "Other",
        also_named: &["Unique"],
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static CS: CardDef = CardDef {
        traits: &[TypeTrait::CS],
        ..body("T539-054-CS", 4, 4000)
    };
    static TARGET: CardDef = CardDef {
        colors: &[Color::Black],
        traits: &[TypeTrait::CS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..body("T539-054-TARGET", 6, 9000)
    };
    static PLACER: CardDef = CardDef {
        number: "T539-054-PLACER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![
                        Op::PlaceHandCardUnderAsDigivolution {
                            host: ctx.game.test_reference(1),
                            hand_index: 0,
                            bottom: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static CYCLER: CardDef = CardDef {
        number: "T539-054-CYCLER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![
                        Op::PlaceOwnTopStackAsBottomDigivolution {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        traits: &[TypeTrait::CS],
        ..body("T539-054-TOP", 6, 10000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-054-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T539-054-ENEMY", 5, 10000)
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
    fn actual_play_or_evolution_plays_cs_tamers_except_live_name_alias_collisions() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TAMER, &ALIAS, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for collision in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].hand = vec![CARD.number.into(), TAMER.number.into()];
                        if evolve {
                            g.players[seat]
                                .battle
                                .push(Instance::new(1, vec![HOST.number.into()]))
                        }
                        if collision {
                            g.players[seat]
                                .battle
                                .push(Instance::new(2, vec![ALIAS.number.into()]))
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
                        finish(&mut e, &r, step, accept);
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == TAMER.number)),
                            accept && !collision
                        );
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 {
                                10 - if evolve { 4 } else { 7 }
                            } else {
                                -10 + if evolve { 4 } else { 7 }
                            }
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn a_declared_all_turns_borrower_receives_the_printed_placement_reaction() {
        static BORROWER: CardDef = CardDef {
            colors: &[Color::Black],
            effect_acquisitions: &[crate::EffectAcquisition {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                donors: crate::EffectDonors::Names(crate::AbsorbedNames::Exact(&["アンドロモン"])),
                subset: crate::EffectSubset::AllTurns,
            }],
            ..body("T539-054-BORROWER", 5, 7000)
        };
        static PLAIN: CardDef = CardDef {
            colors: &[Color::Black],
            ..body("T539-054-PLAIN", 5, 7000)
        };
        let r = Registry::new(vec![
            &CARD, &BORROWER, &PLAIN, &FILL, &CS, &TARGET, &PLACER, &SEC,
        ]);
        for seat in 0..2 {
            for borrow in [false, true] {
                let top = if borrow { &BORROWER } else { &PLAIN };
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into(), top.number.into()]),
                    Instance::new(2, vec![PLACER.number.into()]),
                ];
                g.players[seat].hand = vec![CS.number.into(), TARGET.number.into()];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                finish(&mut e, &r, step, true);
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(if borrow { TARGET.number } else { top.number }),
                    "seat={seat} borrow={borrow}",
                );
                assert_eq!(e.committed().memory, if seat == 0 { 10 } else { -10 });
            }
        }
    }
    #[test]
    fn qualifying_placement_and_exposing_andromon_by_cycle_both_allow_free_legal_evolution() {
        let r = Registry::new(vec![
            &CARD, &FILL, &CS, &TARGET, &TOP, &PLACER, &CYCLER, &SEC,
        ]);
        for seat in 0..2 {
            for cycle in [false, true] {
                for qualifies in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(
                            1,
                            if cycle {
                                vec![
                                    CARD.number.into(),
                                    if qualifies { TOP.number } else { FILL.number }.into(),
                                ]
                            } else {
                                vec![CARD.number.into()]
                            },
                        ),
                        Instance::new(
                            2,
                            vec![if cycle { CYCLER.number } else { PLACER.number }.into()],
                        ),
                    ];
                    g.players[seat].hand = if cycle {
                        vec![TARGET.number.into()]
                    } else {
                        vec![
                            if qualifies { CS.number } else { FILL.number }.into(),
                            TARGET.number.into(),
                        ]
                    };
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                    finish(&mut e, &r, step, true);
                    let host = e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap();
                    assert_eq!(
                        host.stack_top().map(String::as_str),
                        Some(if qualifies {
                            TARGET.number
                        } else {
                            CARD.number
                        })
                    );
                    assert_eq!(e.committed().memory, if seat == 0 { 10 } else { -10 });
                }
            }
        }
    }
    #[test]
    fn inherited_redirect_changes_player_attack_to_the_unsuspended_host_only_when_accepted() {
        let r = Registry::new(vec![&CARD, &FILL, &BLUE, &ENEMY, &SEC]);
        for seat in 0..2 {
            for buried in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(1 - seat);
                    g.players[seat].battle = vec![Instance::new(
                        1,
                        if buried {
                            vec![CARD.number.into(), BLUE.number.into()]
                        } else {
                            vec![CARD.number.into()]
                        },
                    )];
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 20,
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    finish(&mut e, &r, step, accept);
                    assert_eq!(
                        e.committed().players[seat].battle.is_empty(),
                        buried && accept
                    );
                    assert_eq!(
                        e.committed().players[seat].security.len(),
                        if buried && accept { 5 } else { 4 }
                    );
                }
            }
        }
    }
}
