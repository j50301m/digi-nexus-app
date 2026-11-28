//! P-216 ワルもんざえモン — digimon; colors black; play/use cost 6.
//! Level 5; DP 6000; Ultimate; Virus; traits パペット型.
//! Normal digivolution: [{"colors": ["black"], "cost": 3, "level": 4}].
//! effect (en): ＜Blocker＞[On Play] You may play 1 [Dark Masters] trait Digimon card from your hand without paying the cost. The Digimon this effect played can't digivolve and is deleted at turn end.[On Deletion] You may play 1 face-up [Dark Masters] trait Digimon card from your security stack without paying the cost. At the end of your turn, delete the Digimon this effect played.
//! inherited_effect (en): ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! security_effect (en): none
//! effect (ja): ≪ブロッカー≫【登場時】自分の手札から、特徴に「ダークマスターズ」を持つデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンは進化できず、ターン終了時、消滅する。【消滅時】自分のセキュリティから、特徴に「ダークマスターズ」を持つ表向きのデジモンカード1枚をコストを支払わずに登場できる。自分のターン終了時、この効果で登場したデジモンを消滅させる。
//! inherited_effect (ja): ≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）
//! security_effect (ja): none
//! effect (zh-Hant): 《格擋》【登場時】從我方手牌中，1張擁有「黑暗四天王」特徵的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝無法進化，並在回合結束時消滅。【消滅時】從我方安全區中，1張擁有「黑暗四天王」特徵正面朝上的數碼寶貝卡不需耗費消耗值即可登場。我方回合結束時，消滅以此效果登場的數碼寶貝。
//! inherited_effect (zh-Hant): 《格擋》（此數碼寶貝在格擋時間可以進行格擋）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《阻挡者》
//! effect (zh-Hans): 【登场时】可以从我方的手牌中，不支付费用登场1张拥有“黑暗四天王”特征的数码宝贝卡牌。通过此效果登场的数码宝贝无法进化，且当回合结束时消灭。
//! effect (zh-Hans): 【消灭时】可以从我方的安防区中，不支付费用登场1张拥有“黑暗四天王”特征且正面朝上的数码宝贝卡牌。当我方的回合结束时，消灭通过此效果登场的数码宝贝。
//! inherited_effect (zh-Hans): 《阻挡者》（此数码宝贝在阻挡时点中可以进行阻挡）
//! security_effect (zh-Hans): none
//! Q5962: はい、消滅するタイミングになったたびに消滅します。 また、【登場時】効果で登場したデジモンがこの効果で消滅するときに、他の効果で消滅しなかった場合、以降も進化できないままです。
//! Q5963: ターン終了時に誘発した効果と、ターン終了時に消滅する保留処理は、同時誘発として扱い処理します。そのため、ターンプレイヤーから好きな順で処理することができます。

use crate::card_query::catalog::p_216 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_216::*;

fn schedule(ctx: &Ctx, applied: &Applied, from_hand: bool) -> RunResult {
    let Some(iid) = applied.played().first().cloned() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = vec![Op::ScheduleFutureLeave {
        repeat: true,
        iid: iid.clone(),
        when_turn_count: ctx.game.turn_count(),
        kind: FutureLeaveKind::Delete,
        at: FutureLeaveAt::OwnTurnEnd,
    }];
    if from_hand {
        ops.push(Op::ScheduleFutureLeave {
            repeat: true,
            iid: iid.clone(),
            when_turn_count: ctx.game.turn_count(),
            kind: FutureLeaveKind::Delete,
            at: FutureLeaveAt::OpponentTurnEnd,
        });
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Digivolve,
            duration: Duration::Permanent,
        })
    }
    Ok(Outcome::Sequence(ops))
}
fn hand(ctx: &ActivationCtx) -> RunResult {
    let out = play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| d.is_digimon_card() && query::DARK.matches(&d),
        &GATE,
    )?;
    let Outcome::Sequence(ops) = out else {
        return Ok(Outcome::Nothing);
    };
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(ops, |ctx, a| schedule(ctx, a, true)))
}
fn security(ctx: &ActivationCtx) -> RunResult {
    let cards: Vec<_> = ctx
        .game
        .security_face_up(ctx.controller)
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.is_digimon_card() && query::DARK_SECURITY.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let Some(index) = ctx
            .for_play(
                ctx.controller,
                CardZone::Security,
                ctx.pick_from_cards_prompt(
                    cards.iter().map(|(_, c)| c.clone()).collect(),
                    1,
                    1,
                    &PLAY,
                ),
            )?
            .first()
            .and_then(|i| cards.get(*i))
            .map(|(i, _)| *i)
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Security,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }],
            |ctx, a| schedule(ctx, a, false),
        ))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "P-216",
    name: "ワルもんざえモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    play_cost: CardNumber::new(6),
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::PUPPET],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    effect_texts: &[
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
                "[On Play] You may play 1 [Dark Masters] trait Digimon card from your hand without paying the cost. The Digimon this effect played can't digivolve and is deleted at turn end.",
                "【登場時】自分の手札から、特徴に「ダークマスターズ」を持つデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンは進化できず、ターン終了時、消滅する。",
                "【登場時】從我方手牌中，1張擁有「黑暗四天王」特徵的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝無法進化，並在回合結束時消滅。",
                "【登场时】可以从我方的手牌中，不支付费用登场1张拥有“黑暗四天王”特征的数码宝贝卡牌。通过此效果登场的数码宝贝无法进化，且当回合结束时消灭。",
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
                "[On Deletion] You may play 1 face-up [Dark Masters] trait Digimon card from your security stack without paying the cost. At the end of your turn, delete the Digimon this effect played.",
                "【消滅時】自分のセキュリティから、特徴に「ダークマスターズ」を持つ表向きのデジモンカード1枚をコストを支払わずに登場できる。自分のターン終了時、この効果で登場したデジモンを消滅させる。",
                "【消滅時】從我方安全區中，1張擁有「黑暗四天王」特徵正面朝上的數碼寶貝卡不需耗費消耗值即可登場。我方回合結束時，消滅以此效果登場的數碼寶貝。",
                "【消灭时】可以从我方的安防区中，不支付费用登场1张拥有“黑暗四天王”特征且正面朝上的数码宝贝卡牌。当我方的回合结束时，消灭通过此效果登场的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Blocker＞", "≪ブロッカー≫", "《格擋》", "《阻挡者》\n"),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Blocker＞ (This Digimon can block in the blocker timing.)",
                "≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）",
                "《格擋》（此數碼寶貝在格擋時間可以進行格擋）",
                "《阻挡者》（此数码宝贝在阻挡时点中可以进行阻挡）",
            ),
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-SOURCE",
        name: "シードラモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::XROS_HEART,
            TypeTrait::CS,
            TypeTrait::CHRONICLE,
            TypeTrait::TS,
            TypeTrait::MINERAL,
            TypeTrait::DM,
            TypeTrait::COMPOSITE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-MIDDLE-MATCH",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        attribute: Attribute::Social,
        traits: &[
            TypeTrait::TS,
            TypeTrait::TITAN,
            TypeTrait::DARK_MASTERS,
            TypeTrait::X_ANTIBODY,
            TypeTrait::CHRONICLE,
            TypeTrait::DM,
            TypeTrait::CS,
            TypeTrait::MINERAL,
            TypeTrait::THREE_MUSKETEERS,
            TypeTrait::XROS_HEART,
            TypeTrait::COMPOSITE,
            TypeTrait::LIBERATOR,
            TypeTrait::NAVI,
        ],
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        number: "T537-MIDDLE-ENEMY",
        name: "Enemy",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T537-MIDDLE-OTHER",
        name: "Other",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-MIDDLE-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-MIDDLE-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER]);
        let r = Registry::new(cards);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.turn = seat;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.ensure_next_iid(100);
        for p in &mut g.players {
            p.deck = vec![MATCH.number.into(); 20];
            p.security = vec![SecCard::down(OTHER.number.into()); 5];
        }
        g.players[seat].battle = vec![
            Instance::new(1, vec![SOURCE.number.into()]),
            Instance::new(2, vec![MATCH.number.into()]),
        ];
        g.players[1 - seat].battle = vec![
            Instance::new(10, vec![ENEMY.number.into()]),
            Instance::new(11, vec![OTHER.number.into()]),
        ];
        g.players[seat].hand = vec![CARD.number.into(), MATCH.number.into()];
        g.players[seat].trash = vec![
            MATCH.number.into(),
            SOURCE.number.into(),
            OTHER.number.into(),
        ];
        (g, r)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => common::greedy_role_answer(roles),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped {
                groups,
                combos,
                allow_none,
                ..
            } => Answer::Indices(if decline && *allow_none {
                vec![]
            } else if let Some(c) = combos.first() {
                c.clone()
            } else {
                groups
                    .iter()
                    .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                    .copied()
                    .collect()
            }),
            other => panic!("unhandled actual decision {other:?}"),
        }
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        for _ in 0..80 {
            let Some(d) = e.decision().cloned() else {
                return;
            };
            assert!(!matches!(
                answer(e, r, pick(&d.kind, decline)),
                StepResult::Failed(_)
            ));
        }
        panic!("actual choices did not finish")
    }
    fn play<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        let p = e.game().turn;
        let a = if CARD.card_type == CardType::Option {
            Action::UseOption {
                player: p,
                hand_idx: 0,
            }
        } else {
            Action::PlayFromHand { player: p, idx: 0 }
        };
        assert!(!matches!(input(e, r, Ok(a)), StepResult::Failed(_)));
        finish(e, r, decline);
    }
    fn owned<'a>(e: &'a Engine<'_>, seat: Pid) -> &'a crate::Player {
        &e.game().players[seat]
    }
    fn top_count(e: &Engine<'_>, seat: Pid, number: &str) -> usize {
        owned(e, seat)
            .battle
            .iter()
            .filter(|i| i.stack_top().is_some_and(|c| c == number))
            .count()
    }
    fn main_phase<'r>(e: &mut Engine<'r>, r: &'r Registry) {
        for _ in 0..5 {
            if e.game().phase == Phase::Main {
                return;
            }
            input(e, r, Ok(Action::AdvancePhase));
            finish(e, r, true);
        }
        panic!("Main phase was not reached")
    }
    #[test]
    fn actual_on_play_or_option_main_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, false);
            assert_eq!(top_count(&e, seat, MATCH.number), 2);
            let played = owned(&e, seat)
                .battle
                .iter()
                .find(|i| i.iid >= 100 && i.stack_top().is_some_and(|c| c == MATCH.number))
                .unwrap()
                .iid;
            assert_eq!(
                e.game()
                    .pending_future_leaves
                    .iter()
                    .filter(|f| f.iid == played && f.repeat)
                    .count(),
                2
            );
            assert!(crate::restriction_active(
                e.game(),
                &r,
                played,
                Restriction::Digivolve
            ));
        }
    }
    #[test]
    fn declining_the_optional_fee_or_play_preserves_cards_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert_eq!(owned(&e, seat).hand.len(), 1);
        }
    }

    fn delete_self<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        input(e, r, Ok(Action::ActivateMain { iid: 10 }));
        finish(e, r, decline);
    }
    #[test]
    fn deletion_plays_face_up_security_and_schedules_only_own_end() {
        let (mut g, r) = setup(0);
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        g.players[0].security = vec![
            SecCard::down(MATCH.number.into()),
            SecCard::up(MATCH.number.into()),
        ];
        g.players[1].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
        let mut e = Engine::new(g, &r);
        delete_self(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, MATCH.number), 1);
        assert_eq!(owned(&e, 0).security.len(), 1);
        let played = owned(&e, 0).battle[0].iid;
        assert_eq!(
            e.game()
                .pending_future_leaves
                .iter()
                .filter(|f| f.iid == played && f.repeat && f.at == FutureLeaveAt::OwnTurnEnd)
                .count(),
            1
        );
        assert!(!crate::restriction_active(
            e.game(),
            &r,
            played,
            Restriction::Digivolve
        ));
    }
    #[test]
    fn face_down_dark_master_is_not_a_deletion_play_candidate() {
        let (mut g, r) = setup(0);
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        g.players[0].security = vec![SecCard::down(MATCH.number.into())];
        g.players[1].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
        let mut e = Engine::new(g, &r);
        delete_self(&mut e, &r, false);
        assert!(owned(&e, 0).battle.is_empty());
        assert_eq!(owned(&e, 0).security.len(), 1);
    }

    #[test]
    fn q5962_prevented_end_deletion_repeats_on_both_players_later_ends() {
        static WARD: CardDef = CardDef {
            number: "T537-MIDDLE-WARD",
            name: "Ward",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::WouldLeaveBoard,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Event::WouldLeaveBoard { members } = &ctx.event else {
                            return Ok(Outcome::Nothing);
                        };
                        let targets = members
                            .iter()
                            .filter(|m| m.facts.as_ref().is_some_and(|f| f.owner == ctx.controller))
                            .map(|m| m.iid.clone())
                            .collect::<Vec<_>>();
                        Ok(if targets.is_empty() {
                            Outcome::Nothing
                        } else {
                            Outcome::replace(Replace::PreventLeaves { targets })
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let (mut g, _) = setup(0);
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER, &WARD]);
        let r = Registry::new(cards);
        g.players[0]
            .battle
            .push(Instance::new(4, vec![WARD.number.into()]));
        let mut e = Engine::new(g, &r);
        play(&mut e, &r, false);
        let played = owned(&e, 0)
            .battle
            .iter()
            .find(|i| i.iid >= 100 && i.stack_top().is_some_and(|c| c == MATCH.number))
            .unwrap()
            .iid;
        for _ in 0..4 {
            main_phase(&mut e, &r);
            input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, false);
            assert!(owned(&e, 0).battle.iter().any(|i| i.iid == played));
            assert!(crate::restriction_active(
                e.game(),
                &r,
                played,
                Restriction::Digivolve
            ));
            assert!(e.completed_steps().iter().flat_map(|s|s.events.iter()).any(|v|matches!(v,crate::ClientEvent::EffectActivated{source,..}if source.card.as_deref()==Some(WARD.number))));
        }
    }

    static NORMAL_SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-NORMAL-SOURCE",
        name: "Normal Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(4),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static WRONG_LEVEL: CardDef = CardDef {
        number: "T537-MIDDLE-WRONG-LEVEL",
        name: "Wrong Level",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    #[test]
    fn printed_normal_evolution_uses_the_actual_player_action_at_both_seats() {
        for seat in 0..2 {
            let (mut g, _) = setup(seat);
            let mut cards = crate::cards::all_cards();
            cards.extend([
                &SOURCE,
                &MATCH,
                &ENEMY,
                &OTHER,
                &TAMER,
                &DRIVER,
                &NORMAL_SOURCE,
                &WRONG_LEVEL,
            ]);
            let r = Registry::new(cards);
            g.players[seat].battle = vec![Instance::new(1, vec![NORMAL_SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            let a = Action::Digivolve {
                player: seat,
                hand_idx: 0,
                target: 1,
            };
            assert!(crate::legal_actions(&g, &r).unwrap().contains(&a));
            let mut e = Engine::new(g, &r);
            input(&mut e, &r, Ok(a));
            finish(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
        }
    }
    #[test]
    fn a_wrong_level_without_special_requirements_has_no_evolution_action() {
        let (mut g, _) = setup(0);
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE,
            &MATCH,
            &ENEMY,
            &OTHER,
            &TAMER,
            &DRIVER,
            &NORMAL_SOURCE,
            &WRONG_LEVEL,
        ]);
        let r = Registry::new(cards);
        g.players[0].battle = vec![Instance::new(1, vec![WRONG_LEVEL.number.into()])];
        g.players[0].hand = vec![CARD.number.into()];
        assert!(
            !crate::legal_actions(&g, &r)
                .unwrap()
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
    }

    #[test]
    fn blocker_is_live_on_top_and_remains_inherited_under_a_non_blocker() {
        for seat in 0..2 {
            let (mut g, r) = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].hand = vec!["BT4-074".into()];
            let mut e = Engine::new(g, &r);
            assert!(crate::has_keyword(e.game(), &r, 1, Property::Blocker));
            assert!(!crate::has_keyword(e.game(), &r, 10, Property::Blocker));
            let action = crate::legal_actions(e.game(), &r).unwrap().into_iter()
                .find(|a| matches!(a, Action::Digivolve { player, hand_idx: 0, target: 1 } if *player == seat)).unwrap();
            input(&mut e, &r, Ok(action));
            finish(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, "BT4-074"), 1);
            assert_eq!(e.game().memory, if seat == 0 { 7 } else { -7 });
            assert!(crate::has_keyword(e.game(), &r, 1, Property::Blocker));
            assert!(!crate::has_keyword(e.game(), &r, 10, Property::Blocker));
        }
    }
}
