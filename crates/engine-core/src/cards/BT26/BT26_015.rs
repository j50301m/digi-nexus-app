//! BT26-015 Butenmon / ブテンモン — digimon; red / yellow; Lv.5; DP 7000; play cost 7.
//! Form: 完全体; Attribute: ワクチン種; Traits: 神人型 / イリアス / TS.
//! Digivolve: [{"colors": ["red", "yellow"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3
//! [On Play] [When Digivolving] 1 of your opponent's Digimon gets -4000 DP until their turn ends. Then, by returning 1 card in your trash to the bottom of the deck, delete 1 of your opponent's 5000 DP or lower Digimon.[Your Turn] [Once Per Turn] When your effects add to decks, 1 of your Digimon may get +3000 DP until your opponent's turn ends and attack.
//! inherited_effect (en): [All Turns] [Once Per Turn] When your effects add to decks, this Digimon with [Chronomon] in its text may unsuspend.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.4:コスト3
//! 【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-4000。その後、自分のトラッシュ1枚をデッキの下に戻すことで、DP5000以下の相手のデジモン1体を消滅させる。【自分のターン】[ターン1回]デッキが自分の効果で増えたとき、相手のターン終了まで、自分のデジモン1体をDP+3000し、そのデジモンでアタックできる。
//! inherited_effect (ja): 【お互いのターン】[ターン1回]デッキが自分の効果で増えたとき、「クロノモン」の記述があるこのデジモンをアクティブにできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.4:消耗值3【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-4000。之後，將1張我方廢卡區中的卡片放回卡組下面，並消滅對方1隻DP值5000以下的數碼寶貝。【我方回合】［每回合1次］卡組卡片因我方效果增加時，在對方回合結束前，我方1隻數碼寶貝的DP值+3000、可以使用該數碼寶貝進行攻擊。
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］卡組卡片因我方效果增加時，有記載「柯羅諾獸」的此數碼寶貝可置為活動狀態。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.4：费用3
//! 【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-4000。此后，可将我方废弃区中的1张卡牌放回到卡组最下方，并消灭对方1只DP不高于5000的数码宝贝。
//! 【我方的回合】[每回合1次]当双方卡组中的卡牌因我方效果增加时，直到对方的回合结束为止，我方的1只数码宝贝可以DP+3000，并用该数码宝贝进行攻击。
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当双方卡组中的卡牌因我方效果增加时，可以将记述有“时空兽”的此数码宝贝转换为活跃状态。
//! security_effect (zh-Hans): none
//! Q&A: Q6970, Q6971, Q6972, Q6973, Q6974, Q6975.
use crate::card_query::catalog::bt26_015 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_015::*;
static PAYMENT: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        opponent: false,
        accept: |_| true,
        count: CostCardCount::Exact(1),
        auto_all: false,
        prompt: &RETURN,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_dp(5000), false, &DELETE)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    }),
});
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
            .into_iter()
            .map(|iid| Op::ModifyDp {
                iid,
                delta: -4000,
                duration: until_their_turn_end(ctx),
            })
            .collect())
    },
    next: &PAYMENT,
};
fn increase(ctx: &Ctx) -> bool {
    ctx.event
        .placements()
        .iter()
        .any(|p| p.increases_deck_by(ctx.controller))
}
fn attack(ctx: &ActivationCtx) -> RunResult {
    ctx.activate_selection(&ATTACK_GATE, |ctx| {
        let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &ATTACK_TARGET)?
        else {
            return Ok(Outcome::Nothing);
        };
        let attacker = iid.clone();
        Ok(Outcome::then_sequence(
            vec![Op::ModifyDp {
                iid,
                delta: 3000,
                duration: until_their_turn_end(ctx),
            }],
            move |_, _| {
                Ok(Outcome::Sequence(vec![Op::ForceAttack {
                    attacker,
                    end_of_turn: false,
                    suspend: true,
                    digimon_only: false,
                }]))
            },
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn inherited(ctx: &ActivationCtx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !top_card_def(ctx.game, ctx.registry, &iid).is_some_and(|d| query::CHRONOMON.matches(&d)) {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND, |_| {
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-015",
    name: "ブテンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::SHAMAN, TypeTrait::ILIAD, TypeTrait::TS],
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
            traits: &["TS"],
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -4000 DP until their turn ends. Then, by returning 1 card in your trash to the bottom of the deck, delete 1 of your opponent's 5000 DP or lower Digimon.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-4000。その後、自分のトラッシュ1枚をデッキの下に戻すことで、DP5000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-4000。之後，將1張我方廢卡區中的卡片放回卡組下面，並消滅對方1隻DP值5000以下的數碼寶貝。",
                "【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-4000。此后，可将我方废弃区中的1张卡牌放回到卡组最下方，并消灭对方1只DP不高于5000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your effects add to decks, 1 of your Digimon may get +3000 DP until your opponent's turn ends and attack.",
                "【自分のターン】[ターン1回]デッキが自分の効果で増えたとき、相手のターン終了まで、自分のデジモン1体をDP+3000し、そのデジモンでアタックできる。",
                "【我方回合】［每回合1次］卡組卡片因我方效果增加時，在對方回合結束前，我方1隻數碼寶貝的DP值+3000、可以使用該數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当双方卡组中的卡牌因我方效果增加时，直到对方的回合结束为止，我方的1只数码宝贝可以DP+3000，并用该数码宝贝进行攻击。",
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
                "[All Turns] [Once Per Turn] When your effects add to decks, this Digimon with [Chronomon] in its text may unsuspend.",
                "【お互いのターン】[ターン1回]デッキが自分の効果で増えたとき、「クロノモン」の記述があるこのデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］卡組卡片因我方效果增加時，有記載「柯羅諾獸」的此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当双方卡组中的卡牌因我方效果增加时，可以将记述有“时空兽”的此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
        Effect::new(
            When::DeckIncreased,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(increase)),
                run: attack,
            },
        ),
        Effect::new(
            When::DeckIncreased,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(increase)),
                run: inherited,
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
        number: "T538-015-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-015-HOST",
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
        number: "T538-015-DELETE",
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

    static CHRONO: CardDef = CardDef {
        number: "T538-015-CHRONO",
        name: "クロノモン",
        card_type: CardType::Digimon,
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        ..CardDef::EMPTY
    };
    static RETURN: CardDef = CardDef {
        number: "T538-015-RETURN",
        name: "Return",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[
            Effect::new(When::Main, RETURN_BOX),
            Effect::new(When::WhenOpponentAttacks, RETURN_BOX),
        ],
        ..CardDef::EMPTY
    };
    static RETURN_BOX: EffectBox = EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(Outcome::Sequence(vec![Op::Simultaneous(
                Simultaneous::ReturnTrashToDeck {
                    order: PlacementOrder::Choose,
                    selections: vec![(1 - ctx.controller, vec![0])],
                    bottom: true,
                },
            )]))
        },
    };
    #[test]
    fn on_play_reduces_dp_then_paid_return_deletes_and_deck_trigger_forces_attack() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &CHRONO, &RETURN]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].battle = vec![Instance::new(1, vec![FILL.number.into()])];
            g.players[seat].trash = vec![FILL.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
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
            assert!(e.committed().players[seat].trash.is_empty());
            assert_eq!(e.committed().players[seat].deck.len(), 13);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("attacker")
                    .suspended
            );
            assert_eq!(crate::effective_dp(e.game(), &r, 1), 6000);
        }
    }
    #[test]
    fn inherited_unsuspends_only_chronomon_text_on_either_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &CHRONO, &RETURN]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for chrono in [false, true] {
                    let mut g = setup(if own_turn { seat } else { 1 - seat });
                    g.players[seat].battle = vec![
                        Instance::new(
                            1,
                            vec![
                                CARD.number.into(),
                                if chrono { CHRONO.number } else { HOST.number }.into(),
                            ],
                        )
                        .with_suspended(true),
                        Instance::new(2, vec![RETURN.number.into()]),
                    ];
                    g.players[1 - seat].trash = vec![FILL.number.into()];
                    if !own_turn {
                        g.players[1 - seat]
                            .battle
                            .push(Instance::new(20, vec![FILL.number.into()]));
                    }
                    let mut e = Engine::new(g, &r);
                    let step = if own_turn {
                        input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }))
                    } else {
                        input(
                            &mut e,
                            &r,
                            Ok(Action::Attack {
                                attacker: 20,
                                target: crate::AttackTargetData::Player,
                            }),
                        )
                    };
                    finish(&mut e, &r, step, true);
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .expect("carrier")
                            .suspended,
                        !chrono
                    );
                }
            }
        }
    }
    static REVEAL_RETURN_DRIVER: CardDef = CardDef {
        number: "T538-015-REVEAL-RETURN",
        name: "Reveal return driver",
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
                    Ok(Outcome::reveal(
                        ctx.controller,
                        1,
                        RevealRemainder::DeckBottom,
                        |_, batch| {
                            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                                batch,
                                routes: vec![],
                                rest: RevealRemainder::DeckBottom,
                            }]))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn opponent_effect_and_reveal_return_do_not_fake_inherited_unsuspension() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST,
            &CHRONO,
            &RETURN,
            &REVEAL_RETURN_DRIVER,
        ]);
        for seat in 0..2 {
            for opponent_effect in [false, true] {
                let actor = if opponent_effect { 1 - seat } else { seat };
                let mut g = setup(actor);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into(), CHRONO.number.into()])
                        .with_suspended(true),
                ];
                let driver = if opponent_effect {
                    &RETURN
                } else {
                    &REVEAL_RETURN_DRIVER
                };
                g.players[actor]
                    .battle
                    .push(Instance::new(2, vec![driver.number.into()]));
                g.players[1 - actor].trash = vec![FILL.number.into()];
                let mut e = Engine::new(g, &r);
                assert_eq!(
                    input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 })),
                    StepResult::Idle
                );
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("carrier")
                        .suspended
                );
            }
        }
    }
    static FOUR_SOURCE: CardDef = CardDef {
        number: "T538-015-FOUR-SOURCE",
        name: "Fourth level source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_digivolution_reduces_dp_and_declining_return_keeps_the_independent_prefix() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &FOUR_SOURCE]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![FOUR_SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].trash = vec![FILL.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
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
            finish(&mut e, &r, step, false);
            assert_eq!(crate::effective_dp(e.game(), &r, 20), 5000);
            assert_eq!(
                e.committed().players[seat].trash,
                vec![FILL.number.to_string()]
            );
        }
    }
    static UNSUSPEND_AND_RETURN: CardDef = CardDef {
        number: "T538-015-RESET-RETURN",
        name: "Unsuspend then deck-growth partner",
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
                    Ok(Outcome::Sequence(vec![
                        Op::Unsuspend {
                            iid: ctx.game.test_reference(1),
                        },
                        Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
                            order: PlacementOrder::Choose,
                            selections: vec![(1 - ctx.controller, vec![0])],
                            bottom: true,
                        }),
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn top_deck_trigger_requires_own_effect_and_own_turn_and_does_not_count_reveal_return() {
        let r = Registry::new(vec![&CARD, &FILL, &RETURN, &REVEAL_RETURN_DRIVER]);
        for seat in 0..2 {
            for case in ["opponent-effect", "opponent-turn", "reveal-return"] {
                let actor = if case == "opponent-effect" || case == "opponent-turn" {
                    1 - seat
                } else {
                    seat
                };
                let mut g = setup(actor);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[1 - seat].trash = vec![FILL.number.into()];
                g.players[seat].trash = vec![FILL.number.into()];
                let mut action = Action::ActivateMain { iid: 2 };
                if case == "opponent-turn" {
                    g.players[seat]
                        .battle
                        .push(Instance::new(2, vec![RETURN.number.into()]));
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                    action = Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    };
                } else {
                    let driver = if case == "opponent-effect" {
                        &RETURN
                    } else {
                        &REVEAL_RETURN_DRIVER
                    };
                    g.players[actor]
                        .battle
                        .push(Instance::new(2, vec![driver.number.into()]));
                }
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step, true);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 7000);
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    5,
                    "no granted attack follows an ineligible increase"
                );
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("Butenmon")
                        .suspended
                );
            }
        }
    }
    #[test]
    fn top_deck_trigger_cannot_repeat_even_when_the_second_growth_has_a_ready_attacker() {
        let r = Registry::new(vec![&CARD, &FILL, &UNSUSPEND_AND_RETURN]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]).with_suspended(true),
                Instance::new(2, vec![UNSUSPEND_AND_RETURN.number.into()]),
            ];
            g.players[1 - seat].trash = vec![FILL.number.into(); 2];
            let mut e = Engine::new(g, &r);
            for event in 0..2 {
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
                finish(&mut e, &r, step, true);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 10000);
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    4,
                    "a second otherwise-legal attacker cannot get another granted attack"
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("actual attacker")
                        .suspended,
                    event == 0
                );
            }
        }
    }
}
