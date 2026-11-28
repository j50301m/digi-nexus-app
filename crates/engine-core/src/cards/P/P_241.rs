//! P-241 大空勇仁 — tamer; green; play 4; Lv None; DP None.
//! Form: None; Attribute: None; Traits: アプリドライヴァー/アプモン.
//! Digivolve: [].
//! effect: 【自分のターン開始時】メモリーが2以下なら、3にする。【自分のターン】自分のデジモンがリンクしたとき、このテイマーをレストさせることで、ターン終了まで、特徴「アプモン」を持つ自分のデジモン1体は≪ヴォルテクス≫を得て、DP+3000。その後、自分のデジモン1体を手札のデジモンカードにアプ合体できる。〈ルール〉特徴:「リヴァイアサン」を持つ。
//! security_effect: 【セキュリティ】このカードをコストを支払わず登場させる。
//! Q&A: Q6927.
use crate::card_query::catalog::p_241 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_241::*;
fn start(ctx: &Ctx) -> RunResult {
    Ok(if ctx.memory_for(ctx.controller) <= 2 {
        Outcome::Sequence(vec![Op::SetMemory {
            player: ctx.controller,
            value: 3,
        }])
    } else {
        Outcome::Nothing
    })
}

fn app_fuse(ctx: &Ctx) -> RunResult {
    let hosts = ctx.all_digimons(Filter::your_digimon());
    let mut triples = Vec::new();
    for (index, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx
            .registry
            .get(c)
            .is_some_and(|d| d.is_digimon_card() && d.has_app_fusion())
        {
            for target in &hosts {
                for link_from in &hosts {
                    if ctx.app_fusion_payment_allows(AppFuseSource::Hand(index), target, link_from)
                    {
                        triples.push((index, c.clone(), target.clone(), link_from.clone()));
                    }
                }
            }
        }
    }
    if triples.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let candidates =
        triples
            .iter()
            .map(|(i, c, _, _)| (*i, c.clone()))
            .fold(Vec::new(), |mut v, item| {
                if !v.iter().any(|(i, _)| *i == item.0) {
                    v.push(item);
                }
                v
            });
    let cards = candidates.iter().map(|(_, c)| c.clone()).collect();
    let Some((index, _)) = ctx
        .pick_from_cards_prompt(cards, 0, 1, &EVOLVE)?
        .first()
        .and_then(|i| candidates.get(*i))
    else {
        return Ok(Outcome::Nothing);
    };
    let targets = triples
        .iter()
        .filter(|(i, _, _, _)| i == index)
        .map(|(_, _, t, _)| t.clone())
        .fold(Vec::new(), |mut v, t| {
            if !v.contains(&t) {
                v.push(t);
            }
            v
        });
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &FUSE_TARGET)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let links = triples
        .iter()
        .filter(|(i, _, t, _)| i == index && t == &target)
        .map(|(_, _, _, l)| l.clone())
        .fold(Vec::new(), |mut v, l| {
            if !v.contains(&l) {
                v.push(l);
            }
            v
        });
    let Some(link_from) = ctx
        .pick_from_iids_prompt(links, 1, 1, &FUSE_LINK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::AppFusionByEffect {
        player: ctx.controller,
        target,
        source: AppFuseSource::Hand(*index),
        link_from,
    }]))
}
fn trigger(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::Linked{members} if members.iter().any(|m|m.owner==ctx.controller))
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let hosts = ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .filter(|h| {
                top_card_def(ctx.game, ctx.registry, h).is_some_and(|d| query::APPMON.matches(&d))
            })
            .collect::<Vec<_>>();
        let target = if hosts.is_empty() {
            None
        } else {
            ctx.pick_from_iids_prompt(hosts, 1, 1, &HOST)?
                .first()
                .cloned()
        };
        let ops: Vec<_> = target
            .into_iter()
            .flat_map(|iid| {
                vec![
                    Op::GrantKeyword {
                        targets: vec![iid.clone()],
                        keyword: Kw::Vortex,
                        duration: Duration::ThisTurn,
                    },
                    Op::ModifyDp {
                        iid,
                        delta: 3000,
                        duration: Duration::ThisTurn,
                    },
                ]
            })
            .collect();
        if ops.is_empty() {
            return app_fuse(ctx);
        }
        Ok(Outcome::then_sequence(ops, |ctx, _| app_fuse(ctx)))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-241",
    name: "大空勇仁",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::APP_DRIVER, TypeTrait::APPMON],
    rule_traits: &["リヴァイアサン"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】若記憶體在2以下，增加至3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon get linked, by suspending this Tamer, 1 of your Digimon with the [Appmon] trait gains ＜Vortex＞ and +3000 DP for the turn. Then, 1 of your Digimon may app fuse into a Digimon card in the hand.",
                "【自分のターン】自分のデジモンがリンクしたとき、このテイマーをレストさせることで、ターン終了まで、特徴「アプモン」を持つ自分のデジモン1体は≪ヴォルテクス≫を得て、DP+3000。その後、自分のデジモン1体を手札のデジモンカードにアプ合体できる。",
                "【我方回合】我方數碼寶貝連線時，使此馴獸師休息，在回合結束前，我方1隻擁有「APP獸」特徵的數碼寶貝獲得《渦旋》、DP值+3000。之後，我方1隻數碼寶貝可以APP合體手牌中的數碼寶貝卡。",
                "【我方的回合】当我方的数码宝贝进行链接时，可将此驯兽师转换为休息状态，直到回合结束为止，我方1只拥有“应用兽”特征的数码宝贝获得《旋风》效果，且DP+3000。此后，可以将我方1只数码宝贝应用合体成手牌中的数码宝贝卡牌。\n",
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
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start(ctx),
            },
        ),
        Effect::staged(
            When::AnyLinked,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(trigger)),
                stages: &PAY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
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
        number: "T537-L-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn setup() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 10];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().expect("actual decision").kind;
            let choice = if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static HOST: CardDef = CardDef {
        number: "T537-L-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        traits: &[TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static LINK: CardDef = CardDef {
        number: "T537-L-LINK",
        name: "Link",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            name_exact: None,
            in_text: None,
            cost: 0,
        }),
        ..CardDef::EMPTY
    };
    static FUSION: CardDef = CardDef {
        number: "T537-L-FUSE",
        name: "Fusion",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        app_fusion: &[AppFusionReq {
            link_card: "Link",
            from_name: "Host",
            cost: 1,
        }],
        ..CardDef::EMPTY
    };
    #[test]
    fn fee_decline_skips_granted_bonus_and_then_app_fusion() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &HOST, &LINK, &FUSION]);
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![HOST.number.into()]),
            ];
            g.players[0].hand = vec![LINK.number.into(), FUSION.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Link {
                    player: 0,
                    source: LinkSource::Hand(0),
                    target: 2,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(e.committed().players[0].battle[0].suspended, accept);
            assert_eq!(
                e.committed().players[0].battle[1]
                    .stack_top()
                    .map(String::as_str),
                Some(if accept { FUSION.number } else { HOST.number })
            );
            assert_eq!(e.committed().memory, if accept { 8 } else { 9 });
            assert_eq!(has_keyword(e.committed(), &r, 2, Property::Vortex), accept);
            assert_eq!(
                effective_dp(e.committed(), &r, 2),
                if accept { 8000 } else { 3000 }
            );
        }
    }
    #[test]
    fn newly_opened_turn_sets_memory_minimum_and_rule_trait_is_live() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &LINK, &FUSION]);
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::Pass));
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().memory, 3);
        assert_eq!(CARD.rule_traits, &["リヴァイアサン"]);
    }

    #[test]
    fn start_of_own_turn_preserves_memory_at_least_three_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &LINK, &FUSION]);
        for player in [0, 1] {
            for memory in [3, 5] {
                let mut g = setup();
                g.turn = player;
                g.phase = Phase::Unsuspend;
                g.memory = if player == 0 { memory } else { -memory };
                g.players[player].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                let expected = g.memory;
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().memory, expected);
                assert_eq!(e.committed().phase, Phase::Draw);
                for seat in [0, 1] {
                    assert!(
                        !e.event_log()
                            .project(EventViewer::Seat(seat))
                            .iter()
                            .any(|event| matches!(event, ClientEvent::MemoryChanged { .. }))
                    );
                }
            }
        }
    }
    #[test]
    fn resting_tamer_cannot_pay_link_fee() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &LINK, &FUSION]);
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]).with_suspended(true),
            Instance::new(2, vec![HOST.number.into()]),
        ];
        g.players[0].hand = vec![LINK.number.into(), FUSION.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 2,
            }),
        );
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].battle[1]
                .stack_top()
                .map(String::as_str),
            Some(HOST.number)
        );
        assert_eq!(e.committed().memory, 9);
    }

    #[test]
    fn security_resolves_through_real_check_and_preserves_receipt() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &LINK, &FUSION]);
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        g.players[1].battle = vec![Instance::new(20, vec![FILL.number.into()])];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }

    static NONAPP_HOST: CardDef = CardDef {
        number: "T537-L-NONAPP",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    #[test]
    fn paid_link_without_appmon_bonus_target_still_allows_then_fusion() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &NONAPP_HOST, &LINK, &FUSION]);
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![NONAPP_HOST.number.into()]),
            ];
            g.players[0].hand = vec![LINK.number.into(), FUSION.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Link {
                    player: 0,
                    source: LinkSource::Hand(0),
                    target: 2,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(e.committed().players[0].battle[0].suspended, accept);
            assert_eq!(
                e.committed().players[0].battle[1]
                    .stack_top()
                    .map(String::as_str),
                Some(if accept {
                    FUSION.number
                } else {
                    NONAPP_HOST.number
                })
            );
            assert!(!has_keyword(e.committed(), &r, 2, Property::Vortex));
            assert_eq!(
                effective_dp(e.committed(), &r, 2),
                if accept { 5000 } else { 3000 }
            );
            assert_eq!(e.committed().memory, if accept { 8 } else { 9 });
        }
    }

    #[test]
    fn actual_opponent_play_hands_over_one_or_two_memory_then_only_this_tamer_sets_three() {
        let r = Registry::new(vec![&CARD, &FILL]);
        for seat in 0..2 {
            for present in [false, true] {
                for opponent_memory in [2, 1, 0] {
                    let mut g = setup();
                    g.turn = 1 - seat;
                    g.memory = if seat == 0 {
                        -opponent_memory
                    } else {
                        opponent_memory
                    };
                    g.manual_breeding_skip = true;
                    g.players[1 - seat].hand = vec![FILL.number.into()];
                    g.players[1 - seat].battle = vec![Instance::new(2, vec![CARD.number.into()])];
                    if present {
                        g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    }
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::PlayFromHand {
                            player: 1 - seat,
                            idx: 0,
                        }),
                    );
                    assert_eq!(step, StepResult::AwaitDecision);
                    let handed_over = if seat == 0 {
                        3 - opponent_memory
                    } else {
                        opponent_memory - 3
                    };
                    assert_eq!(e.committed().turn, seat);
                    assert_eq!(e.committed().phase, Phase::Unsuspend);
                    assert_eq!(e.committed().memory, handed_over);
                    assert_eq!(e.completed_steps().len(), 1);
                    let payment = &e.completed_steps()[0];
                    assert_eq!(
                        payment.action,
                        Some(Action::PlayFromHand {
                            player: 1 - seat,
                            idx: 0
                        })
                    );
                    assert_eq!(
                        payment
                            .events
                            .iter()
                            .filter_map(|event| match event {
                                ClientEvent::MemoryChanged { to } => Some(*to),
                                _ => None,
                            })
                            .collect::<Vec<_>>(),
                        vec![handed_over]
                    );
                    let changes = present && opponent_memory > 0;
                    let expected = if present {
                        if seat == 0 { 3 } else { -3 }
                    } else {
                        handed_over
                    };
                    assert_eq!(e.game().memory, expected);
                    assert_eq!(e.game().phase, Phase::Breeding);
                    finish(&mut e, &r, step, true);
                    assert_eq!(e.game().turn, seat);
                    assert_eq!(e.game().turn_count, 6);
                    assert_eq!(e.game().phase, Phase::Main);
                    assert_eq!(e.game().memory, expected);
                    assert_eq!(e.game().players[seat].deck.len(), 9);
                    assert_eq!(e.completed_steps().len(), 1);
                    let opening = &e.completed_steps()[0];
                    assert_eq!(opening.action, Some(Action::OpenTurn));
                    assert_eq!(opening.actor, seat);
                    let memory = opening
                        .events
                        .iter()
                        .filter_map(|event| match event {
                            ClientEvent::MemoryChanged { to } => Some(*to),
                            _ => None,
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(memory, if changes { vec![expected] } else { vec![] });
                    if changes {
                        let activated = opening.events.iter().position(|event| matches!(event,
                            ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(crate::EffectTiming::StartOfYourTurn), .. }
                            if *owner == seat && effect.card == CARD.number && effect.id == "main-1")).unwrap();
                        let moved = opening.events.iter().position(|event| matches!(event, ClientEvent::MemoryChanged { to } if *to == expected)).unwrap();
                        assert!(activated < moved);
                    }
                    assert!(!opening.events.iter().any(|event| matches!(event,
                        ClientEvent::EffectActivated { owner, effect_ref: Some(effect), .. }
                        if *owner == 1 - seat && effect.card == CARD.number && effect.id == "main-1")));
                }
            }
        }
    }
}
