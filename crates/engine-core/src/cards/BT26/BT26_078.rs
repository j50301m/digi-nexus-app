//! BT26-078 Cherubimon / ケルビモン — digimon; purple / green; Lv.6; DP 13000; play cost 13.
//! Form: 究極体; Attribute: ワクチン種; Traits: 智天使型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["purple", "green"], "cost": 5, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 5
//! {Trash} [Your Turn] When any of your [Chronomon] text or [Titan] trait Digimon are played, if your opponent has 5 or more memory, by returning this card to the bottom of the deck, 1 of them gains ＜Rush＞ and ＜Execute＞ for the turn.[On Play] [When Digivolving] By deleting this Digimon, you may play 1 play cost 12 or lower [Chronomon] text or [Titan] trait card from your trash without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.5:コスト5
//! {トラッシュ}【自分のターン】「クロノモン」の記述があるか特徴「タイタン族」を持つ自分のデジモンが登場したとき、メモリーが相手側の5以上なら、このカードをデッキの下に戻すことで、ターン終了まで、そのデジモン1体は≪速攻≫と≪エグゼキュート≫を得る。【登場時】【進化時】このデジモンを消滅させることで、自分のトラッシュから、登場コスト12以下の、「クロノモン」の記述があるか特徴「タイタン族」を持つカード1枚をコストを支払わず登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.5:消耗值5｛廢卡區｝【我方回合】我方有記載「柯羅諾獸」或擁有「泰坦族」特徵的數碼寶貝登場時，若記憶體在對方的5以上，將這張卡片放回卡組下面，在回合結束前，其中1隻數碼寶貝獲得《速攻》和《執行》。【登場時】【進化時】消滅此數碼寶貝，從我方廢卡區中，1張登場消耗值12以下、有記載「柯羅諾獸」或擁有「泰坦族」特徵的卡片不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.5：费用5
//! {废弃区}【我方的回合】当我方记述有“时空兽”或拥有“泰坦族”特征的数码宝贝登场时，若内存值为对方的5或更多，则可将此卡牌放回到卡组的最下方，直到回合结束为止，其中的1只数码宝贝获得《速攻》和《处决》效果。
//! 【登场时】【进化时】可消灭此数码宝贝，并可以从我方的废弃区中，不支付费用登场1张登场费用不高于12，且记述有“时空兽”或拥有“泰坦族”特征的卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7105, Q7106, Q7107, Q7108, Q7208.
use crate::card_query::catalog::bt26_078 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_078::*;
fn arriving(ctx: &Ctx) -> Vec<Iid> {
    ctx.event
        .digimon_plays()
        .filter_map(|p| {
            let r = p.receipt();
            (r.player == ctx.controller
                && ctx.registry.get(&r.card).is_some_and(|d| {
                    query::GRANT_CHRONO.matches(&d) || query::GRANT_TITAN.matches(&d)
                }))
            .then(|| r.iid.clone())
        })
        .collect()
}
static GRANT: Capture<(), Iid> = Capture::new(
    |ctx, _| {
        Ok(ctx
            .pick_from_iids_prompt(arriving(ctx), 1, 1, &TARGET)?
            .first()
            .cloned())
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN),
        payment: CostPlan::One(CostPart::ReturnThisTrashToDeck { bottom: true }),
        benefit: &EffectStage::Process(|_, s| {
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![s.captured().clone()],
                    keyword: Kw::Rush,
                    duration: Duration::ThisTurn,
                },
                Op::GrantKeyword {
                    targets: vec![s.captured().clone()],
                    keyword: Kw::Execute,
                    duration: Duration::ThisTurn,
                },
            ]))
        }),
    }),
);
static TRASH: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.memory_for(ctx.controller) <= -5 && !arriving(ctx).is_empty(),
    then: &GRANT.stage(),
};
static SACRIFICE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE),
    payment: CostPlan::One(CostPart::DeleteSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            pick_free_play_from_zones_offered(
                ctx,
                &[Zone::Trash],
                |d| {
                    d.printed_play_cost().at_most(12)
                        && (query::PLAY_CHRONO.matches(&d) || query::PLAY_TITAN.matches(&d))
                },
                &PLAY,
            )?
            .into_iter()
            .collect(),
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-078",
    name: "ケルビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::CHERUB, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(5),
            cost: 5,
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
                "{Trash} [Your Turn]",
                "{トラッシュ}【自分のターン】",
                "｛廢卡區｝【我方回合】",
                "{废弃区}【我方的回合】",
            )),
            text: PromptText::new(
                "{Trash} [Your Turn] When any of your [Chronomon] text or [Titan] trait Digimon are played, if your opponent has 5 or more memory, by returning this card to the bottom of the deck, 1 of them gains ＜Rush＞ and ＜Execute＞ for the turn.",
                "{トラッシュ}【自分のターン】「クロノモン」の記述があるか特徴「タイタン族」を持つ自分のデジモンが登場したとき、メモリーが相手側の5以上なら、このカードをデッキの下に戻すことで、ターン終了まで、そのデジモン1体は≪速攻≫と≪エグゼキュート≫を得る。",
                "｛廢卡區｝【我方回合】我方有記載「柯羅諾獸」或擁有「泰坦族」特徵的數碼寶貝登場時，若記憶體在對方的5以上，將這張卡片放回卡組下面，在回合結束前，其中1隻數碼寶貝獲得《速攻》和《執行》。",
                "{废弃区}【我方的回合】当我方记述有“时空兽”或拥有“泰坦族”特征的数码宝贝登场时，若内存值为对方的5或更多，则可将此卡牌放回到卡组的最下方，直到回合结束为止，其中的1只数码宝贝获得《速攻》和《处决》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By deleting this Digimon, you may play 1 play cost 12 or lower [Chronomon] text or [Titan] trait card from your trash without paying the cost.",
                "【登場時】【進化時】このデジモンを消滅させることで、自分のトラッシュから、登場コスト12以下の、「クロノモン」の記述があるか特徴「タイタン族」を持つカード1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】消滅此數碼寶貝，從我方廢卡區中，1張登場消耗值12以下、有記載「柯羅諾獸」或擁有「泰坦族」特徵的卡片不需耗費消耗值即可登場。",
                "【登场时】【进化时】可消灭此数码宝贝，并可以从我方的废弃区中，不支付费用登场1张登场费用不高于12，且记述有“时空兽”或拥有“泰坦族”特征的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH,
            },
        ),
        Effect::staged(
            When::OnPlayOrDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SACRIFICE,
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
        ..body("T539-078-FILL", 3, 1000)
    };
    static TITAN: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::TITAN],
        play_cost: CardNumber::new(7),
        ..body("T539-078-TITAN", 4, 4000)
    };
    static WRONG: CardDef = CardDef {
        colors: &[Color::Purple],
        play_cost: CardNumber::new(7),
        ..body("T539-078-WRONG", 4, 4000)
    };
    static TARGET: CardDef = CardDef {
        number: "T539-078-TARGET",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::TITAN],
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static COSTLY: CardDef = CardDef {
        number: "T539-078-COSTLY",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::TITAN],
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-078-HOST", 5, 7000)
    };
    static EOT_PLAYER: CardDef = CardDef {
        number: "T539-078-EOTPLAYER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::PrintedCost { discount: 0 },
                        trigger_on_play: true,
                        enters_suspended: false,
                        then_grant: None,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PLAYER: CardDef = CardDef {
        number: "T539-078-PLAYER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::PrintedCost { discount: 0 },
                        trigger_on_play: true,
                        enters_suspended: false,
                        then_grant: None,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-078-SEC",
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
    fn trash_return_requires_the_matching_play_and_five_opponent_memory_then_grants_exactly_that_arrival()
     {
        let r = Registry::new(vec![&CARD, &FILL, &TITAN, &WRONG, &PLAYER, &SEC]);
        for seat in 0..2 {
            for memory in [2, 3] {
                for qualifies in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.memory = if seat == 0 { memory } else { -memory };
                        g.players[seat].battle = vec![Instance::new(1, vec![PLAYER.number.into()])];
                        g.players[seat].hand = vec![
                            if qualifies {
                                TITAN.number
                            } else {
                                WRONG.number
                            }
                            .into(),
                        ];
                        g.players[seat].trash = vec![CARD.number.into()];
                        let mut e = Engine::new(g, &r);
                        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
                        finish(&mut e, &r, step, accept);
                        let returned = memory == 2 && qualifies && accept;
                        for keyword in [Kw::Rush, Kw::Execute] {
                            assert_eq!(e.events().iter().any(|ev|matches!(ev,ClientEvent::KeywordChanged{card,keyword:k} if *k==keyword&&card.card.as_deref()==Some(TITAN.number))),returned);
                        }
                        assert_eq!(
                            e.committed().players[seat]
                                .trash
                                .iter()
                                .any(|c| c.as_str() == CARD.number),
                            !returned
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .deck
                                .first()
                                .map(|c| c.number().as_str())
                                == Some(CARD.number),
                            returned
                        );
                        assert_eq!(
                            e.events()
                                .iter()
                                .filter(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
                                .count(),
                            0,
                            "granting a keyword during Main does not itself declare an attack"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn play_or_evolution_self_sacrifice_can_revive_a_titan_tamer_up_to_twelve_only() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &TARGET, &COSTLY, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for valid in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].hand = vec![CARD.number.into()];
                        g.players[seat].trash =
                            vec![if valid { TARGET.number } else { COSTLY.number }.into()];
                        if evolve {
                            g.players[seat].battle =
                                vec![Instance::new(1, vec![HOST.number.into()])]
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
                                .any(|i| i.stack_top().is_some_and(|c| c == TARGET.number)),
                            accept && valid
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == CARD.number)),
                            !accept
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn q7208_an_end_turn_arrival_does_not_retroactively_trigger_new_execute() {
        let r = Registry::new(vec![&CARD, &FILL, &TITAN, &EOT_PLAYER, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![EOT_PLAYER.number.into()])];
            g.players[seat].hand = vec![TITAN.number.into()];
            g.players[seat].trash = vec![CARD.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == TITAN.number))
            );
            assert!(
                !e.committed().players[seat]
                    .trash
                    .iter()
                    .any(|c| c.as_str() == CARD.number)
            );
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
            );
        }
    }

    #[test]
    fn actual_opponent_turn_battle_revival_cannot_activate_this_your_turn_trash_effect() {
        let r = Registry::new(
            [
                "BT26-078", "BT26-056", "BT26-069", "BT1-084", "BT26-034", "BT26-036",
            ]
            .map(|number| crate::cards::card(number).expect("formal card"))
            .to_vec(),
        );
        for owner in 0..2 {
            let opponent = 1 - owner;
            let mut g = Game::new();
            g.turn = opponent;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = if opponent == 0 { 5 } else { -5 };
            g.next_iid = 100;
            for player in &mut g.players {
                player.deck = vec!["BT26-036".into(); 12];
                player.security = vec![SecCard::down("BT26-034".into()); 5];
            }
            g.players[owner].battle = vec![Instance::new(1, vec!["BT26-056".into()])];
            g.players[owner].trash = vec![CARD.number.into(), "BT26-069".into()];
            g.players[opponent].battle = vec![Instance::new(20, vec!["BT1-084".into()])];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            for _ in 0..64 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                    Answer::Number(0)
                } else if d.prompt.intent == PickIntent::Block {
                    Answer::Iids(vec![1])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
            assert_eq!(e.committed().turn, opponent);
            assert!(
                e.committed().players[owner]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|n| n == "BT26-069")),
                "actual Cerberusmon deletion must revive Dobermon"
            );
            assert!(
                e.committed().players[owner]
                    .trash
                    .iter()
                    .any(|n| n == CARD.number),
                "Your Turn trash source must remain dormant on the opponent's turn"
            );
            assert!(!e.events().iter().any(|event|matches!(event,ClientEvent::KeywordChanged{card,keyword:Kw::Rush|Kw::Execute} if card.card.as_deref()==Some("BT26-069"))));
        }
    }
}
