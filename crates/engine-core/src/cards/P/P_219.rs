//! P-219 フレイムインフェルノ — option; colors purple; play/use cost 9.
//! Level None; DP None; None; None; traits 七大魔王.
//! Normal digivolution: [].
//! effect (en): When this card would be used, if your opponent has 10 or more cards in their trash, reduce the use cost by 3.[Main] Delete 1 of your opponent's level 6 or lower Digimon. Then, by deleting 1 of your [Evil] or [Fallen Angel] trait Digimon, you may play 1 [Creepymon] from your trash without paying the cost. The Digimon this effect played gains ＜Rush＞ and ＜Blocker＞ until your opponent's turn ends.
//! inherited_effect (en): none
//! security_effect (en): [Security] Activate this card's [Main] effects.
//! effect (ja): このカードを使用するとき、相手のトラッシュが10枚以上なら、支払う使用コスト-3。【メイン】Lv.6以下の相手のデジモン1体を消滅させる。その後、特徴に「小悪魔型」/「堕天使型」を持つ自分のデジモン1体を消滅させることで、自分のトラッシュから、「デーモン」1枚をコストを支払わずに登場できる。相手のターン終了まで、この効果で登場したデジモンは≪速攻≫と≪ブロッカー≫を得る。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードの【メイン】効果を発揮する。
//! effect (zh-Hant): 使用此張卡片時，若對方廢卡區的卡片10張以上，耗費消耗值-3。【主要】消滅對方1隻Lv.6以下的數碼寶貝。之後，消滅我方1隻擁有「小惡魔型」/「墮天使型」特徵的數碼寶貝，從我方廢卡區中，1張「究極魔獸」不需耗費消耗值即可登場。在對方回合結束前，以此效果登場的數碼寶貝獲得《速攻》和《格擋》。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】發揮這張卡片的【主要】效果。
//! effect (zh-Hans): 当将要使用此卡牌时，若对方的废弃区中有10张或更多卡牌，则需支付的费用-3。
//! effect (zh-Hans): 【主要】消灭对方1只等级不高于Lv.6的数码宝贝。此后，可消灭我方1只拥有“小恶魔型”/“堕天使型”特征的数码宝贝，并可以从我方的废弃区中，不支付费用登场1张“究极魔兽”。直到对方的回合结束为止，通过此效果登场的数码宝贝获得《速攻》和《阻挡者》效果。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】发动此卡牌的【主要】效果。

use crate::card_query::catalog::p_219 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_219::*;

fn discount(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.trash(1 - ctx.controller).len() >= 10 {
        Outcome::replace(Replace::ReduceUseCost(3))
    } else {
        Outcome::Nothing
    })
}
fn play(ctx: &Ctx) -> RunResult {
    let out = play_one_card_from_zones_step(ctx, &[Zone::Trash], |d| query::DAEMON.matches(&d))?;
    let Outcome::Sequence(ops) = out else {
        return Ok(Outcome::Nothing);
    };
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(ops, |ctx, applied| {
        let targets = applied.played().to_vec();
        if targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: targets.clone(),
                keyword: Kw::Rush,
                duration: until_their_turn_end(ctx),
            },
            Op::GrantKeyword {
                targets,
                keyword: Kw::Blocker,
                duration: until_their_turn_end(ctx),
            },
        ]))
    }))
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i)
                        .is_some_and(|d| query::IMP.matches(&d) || query::FALLEN.matches(&d))
                })
                .collect()
        },
        read: None,
        prompt: &COST,
    }),
    benefit: &EffectStage::Process(|ctx, _| play(ctx)),
});
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_level(6), false, &TARGET)?
            .into_iter()
            .map(|iid| Op::Delete { iid })
            .collect())
    },
    next: &PAY,
};

pub static CARD: CardDef = CardDef {
    number: "P-219",
    name: "フレイムインフェルノ",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(9),
    traits: &[TypeTrait::SEVEN_GREAT_DEMON_LORDS],
    effects: &[
        Effect::incoming_option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| discount(ctx),
        }),
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-discount",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be used, if your opponent has 10 or more cards in their trash, reduce the use cost by 3.",
                "このカードを使用するとき、相手のトラッシュが10枚以上なら、支払う使用コスト-3。",
                "使用此張卡片時，若對方廢卡區的卡片10張以上，耗費消耗值-3。",
                "当将要使用此卡牌时，若对方的废弃区中有10张或更多卡牌，则需支付的费用-3。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's level 6 or lower Digimon. Then, by deleting 1 of your [Evil] or [Fallen Angel] trait Digimon, you may play 1 [Creepymon] from your trash without paying the cost. The Digimon this effect played gains ＜Rush＞ and ＜Blocker＞ until your opponent's turn ends.",
                "【メイン】Lv.6以下の相手のデジモン1体を消滅させる。その後、特徴に「小悪魔型」/「堕天使型」を持つ自分のデジモン1体を消滅させることで、自分のトラッシュから、「デーモン」1枚をコストを支払わずに登場できる。相手のターン終了まで、この効果で登場したデジモンは≪速攻≫と≪ブロッカー≫を得る。",
                "【主要】消滅對方1隻Lv.6以下的數碼寶貝。之後，消滅我方1隻擁有「小惡魔型」/「墮天使型」特徵的數碼寶貝，從我方廢卡區中，1張「究極魔獸」不需耗費消耗值即可登場。在對方回合結束前，以此效果登場的數碼寶貝獲得《速攻》和《格擋》。",
                "【主要】消灭对方1只等级不高于Lv.6的数码宝贝。此后，可消灭我方1只拥有“小恶魔型”/“堕天使型”特征的数码宝贝，并可以从我方的废弃区中，不支付费用登场1张“究极魔兽”。直到对方的回合结束为止，通过此效果登场的数码宝贝获得《速攻》和《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
    #[test]
    fn actual_on_play_or_option_main_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, false);
            assert!(
                !e.game().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10)
            );
        }
    }

    #[test]
    fn ten_opponent_trash_cards_reduce_the_actual_use_cost_by_three() {
        for count in [9, 10] {
            let (mut g, r) = setup(0);
            g.players[1].trash = vec![OTHER.number.into(); count];
            g.players[0].battle.clear();
            g.players[0]
                .battle
                .push(Instance::new(1, vec![MATCH.number.into()]));
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, true);
            assert_eq!(e.game().memory, if count >= 10 { 4 } else { 1 });
        }
    }

    #[test]
    fn main_and_security_pay_the_owned_fee_and_grant_only_the_played_daemon() {
        static FEE: CardDef = CardDef {
            number: "T537-MIDDLE-IMP-FEE",
            name: "Fee",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[TypeTrait::EVIL],
            ..CardDef::EMPTY
        };
        static DAEMON: CardDef = CardDef {
            number: "T537-MIDDLE-DAEMON",
            name: "デーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        for seat in 0..2 {
            for (security, accept) in [(false, true), (true, true), (false, false), (true, false)] {
                let (mut g, _) = setup(seat);
                let mut cards = crate::cards::all_cards();
                cards.extend([
                    &SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER, &FEE, &DAEMON,
                ]);
                let r = Registry::new(cards);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![FEE.number.into()]),
                    Instance::new(2, vec![DAEMON.number.into()]),
                ];
                g.players[seat].trash = vec![DAEMON.number.into()];
                if security {
                    g.turn = 1 - seat;
                    g.memory = if seat == 0 { -10 } else { 10 };
                    g.players[seat].hand.clear();
                    g.players[seat].security = vec![SecCard::down(CARD.number.into())];
                }
                let memory = if security {
                    g.memory
                } else if seat == 0 {
                    1
                } else {
                    -1
                };
                let mut e = Engine::new(g, &r);
                let action = crate::legal_actions(e.game(), &r)
                    .unwrap()
                    .into_iter()
                    .find(|a| {
                        if security {
                            matches!(a, Action::Attack { attacker: 10, target: crate::AttackTarget::Player })
                        } else {
                            matches!(a, Action::UseOption { player, hand_idx: 0 } if *player == seat)
                        }
                    })
                    .unwrap();
                input(&mut e, &r, Ok(action));
                finish(&mut e, &r, !accept);
                assert_eq!(
                    e.game().players[seat].battle.iter().any(|i| i.iid == 1),
                    !accept
                );
                assert_eq!(
                    e.game().players[seat].trash.iter().any(|c| c == FEE.number),
                    accept
                );
                assert!(
                    !e.game().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 10)
                );
                assert_eq!(e.game().memory, memory);
                let events: Vec<_> = e
                    .completed_steps()
                    .iter()
                    .flat_map(|s| s.events.iter())
                    .collect();
                assert!(events.iter().any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), .. } if *owner == seat && effect.card == CARD.number && effect.id == if security { "security-1" } else { "main-1" })));
                if security {
                    assert!(e.game().players[seat].security.is_empty());
                    assert!(events.iter().any(|event| matches!(event, crate::ClientEvent::SecurityChecked { player, revealed, .. } if *player == seat && revealed.card.as_deref() == Some(CARD.number))));
                }
                if !accept {
                    assert_eq!(
                        e.game().players[seat]
                            .battle
                            .iter()
                            .filter(|i| i.stack_top().is_some_and(|c| c == DAEMON.number))
                            .count(),
                        1
                    );
                    assert!(
                        e.game().players[seat]
                            .trash
                            .iter()
                            .any(|c| c == DAEMON.number)
                    );
                    assert!(!crate::has_keyword(e.game(), &r, 2, Property::Rush));
                    assert!(!crate::has_keyword(e.game(), &r, 2, Property::Blocker));
                    continue;
                }
                let played = e.game().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid != 2 && i.stack_top().is_some_and(|c| c == DAEMON.number))
                    .unwrap();
                let iid = played.iid;
                for keyword in [Property::Rush, Property::Blocker] {
                    assert!(crate::has_keyword(e.game(), &r, iid, keyword));
                    assert!(!crate::has_keyword(e.game(), &r, 2, keyword));
                }
                assert_eq!(
                    played
                        .buffs()
                        .iter()
                        .filter(|b| matches!(b.kind, BuffKind::Keyword(Kw::Rush | Kw::Blocker)))
                        .count(),
                    2
                );
                assert!(played.buffs().iter().all(|b| b.duration
                    == if security {
                        crate::Duration::ThisTurn
                    } else {
                        crate::Duration::UntilNextTurn
                    }));
                if !security {
                    assert!(crate::legal_actions(e.game(), &r).unwrap().contains(
                        &Action::Attack {
                            attacker: iid,
                            target: crate::AttackTarget::Player
                        }
                    ));
                    input(&mut e, &r, Ok(Action::Pass));
                    finish(&mut e, &r, false);
                    assert!(crate::has_keyword(e.game(), &r, iid, Property::Rush));
                    assert!(crate::has_keyword(e.game(), &r, iid, Property::Blocker));
                }
                input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, false);
                assert!(!crate::has_keyword(e.game(), &r, iid, Property::Rush));
                assert!(!crate::has_keyword(e.game(), &r, iid, Property::Blocker));
            }
        }
    }
}
