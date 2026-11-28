//! P-244 ユニークエンブレム：終焉の到達者 — option; black; play 3; Lv None; DP None.
//! Form: None; Attribute: None; Traits: リベレイター.
//! Digivolve: [].
//! effect: 【メイン】自分の手札/トラッシュから、「ベムモン」/「ゼニス」1枚をコストを支払わず登場できる。その後、このカードをバトルエリアに置く。【自分のターン】自分のデジモンの進化元に「ベムモン」が効果で置かれたとき、≪ディレイ≫。・「ベムモン」の記述がある自分のデジモン1体を手札/トラッシュの「ベムモン」の記述があるデジモンカードに支払うコスト-3で進化できる。
//! security_effect: 【セキュリティ】このカードの【メイン】効果を発揮する。
//! Q&A: Q6930, Q6931, Q6932.
use crate::card_query::catalog::p_244 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_244::*;

fn main(ctx: &Ctx) -> RunResult {
    let play = pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |d| {
        query::PLAY_0.matches(&d) || query::PLAY_1.matches(&d)
    })?;
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |_, _| {
            Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
        })),
        None => Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
    }
}
fn evolve(ctx: &Ctx) -> RunResult {
    let mode = crate::effect_evolution::catalog::p_244::RESPECT.mode();
    let payment = Payment::PrintedCost { discount: 3 };
    let mut pairs = Vec::new();
    for host in ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| {
            top_card_def(ctx.game, ctx.registry, h).is_some_and(|d| query::HOST_TEXT.matches(&d))
        })
    {
        for &zone in &[CardZone::Hand, CardZone::Trash] {
            for index in ctx.effect_digivolve_candidates(
                &host,
                zone,
                &mode,
                LineScope::PrintedRequirements,
                None,
                &|d| d.is_digimon_card() && query::EVOLUTION.matches(&d),
            ) {
                let allowed = match zone {
                    CardZone::Hand => {
                        ctx.printed_hand_digivolution_payment_allows(&host, index, &payment)
                    }
                    CardZone::Trash => {
                        ctx.trash_digivolution_payment_allows(&host, index, &payment)
                    }
                    _ => false,
                };
                if allowed {
                    pairs.push((host.clone(), zone, index));
                }
            }
        }
    }
    let hosts = pairs
        .iter()
        .map(|(h, _, _)| h.clone())
        .fold(Vec::new(), |mut v, h| {
            if !v.contains(&h) {
                v.push(h);
            }
            v
        });
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 0, 1, &HOST)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let pairs: Vec<_> = pairs.into_iter().filter(|(h, _, _)| h == &host).collect();
    let options = pairs
        .iter()
        .filter_map(|(_, zone, index)| match zone {
            CardZone::Hand => ctx.game.own_hand().get(*index).cloned(),
            CardZone::Trash => ctx.game.trash(ctx.controller).get(*index).cloned(),
            _ => None,
        })
        .collect();
    let Some((_, zone, index)) = ctx
        .pick_from_cards_zoned_prompt(
            options,
            pairs.iter().map(|(_, zone, _)| *zone).collect(),
            1,
            1,
            &EVOLVE,
        )?
        .first()
        .and_then(|i| pairs.get(*i))
    else {
        return Ok(Outcome::Nothing);
    };
    let op = match zone {
        CardZone::Hand => Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index: *index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
        _ => Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: host,
            trash_index: *index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        },
    };
    Ok(Outcome::Sequence(vec![op]))
}
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| evolve(ctx)),
});

fn trigger(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::UnderPlaced{host,placed,..} if ctx.game.battle(ctx.controller).any(|i|i.iid()==*host) && top_card_def(ctx.game,ctx.registry,host).is_some_and(|d|d.is_digimon()) && placed.iter().any(|c|ctx.registry.get(c).is_some_and(|d|query::TRIGGER.matches(&d))))
}

pub static CARD: CardDef = CardDef {
    number: "P-244",
    name: "ユニークエンブレム：終焉の到達者",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 [Vemmon] or [Zenith] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「ベムモン」/「ゼニス」1枚をコストを支払わず登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「異眼獸」/「澤尼斯」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“贝姆兽”/“泽尼斯”。此后，将此卡牌置于战斗区。\n",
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
                "[Your Turn] When effects place [Vemmon] as any of your Digimon's digivolution cards, ＜Delay＞.・1 of your Digimon with [Vemmon] in its text may digivolve into a Digimon card with [Vemmon] in its text in the hand or trash with the cost reduced by 3.",
                "【自分のターン】自分のデジモンの進化元に「ベムモン」が効果で置かれたとき、≪ディレイ≫。・「ベムモン」の記述がある自分のデジモン1体を手札/トラッシュの「ベムモン」の記述があるデジモンカードに支払うコスト-3で進化できる。",
                "【我方回合】「異眼獸」因效果放置在我方數碼寶貝的進化元時，《延遲》。・我方1隻有記載「異眼獸」的數碼寶貝可以耗費消耗值-3進化成手牌/廢卡區中有記載「異眼獸」的數碼寶貝卡。",
                "【我方的回合】当“贝姆兽”因效果被置于我方数码宝贝的进化源中时，《延迟》。\n·可以将我方1只记述有“贝姆兽”的数码宝贝以需支付的费用-3进化成手牌/废弃区中记述有“贝姆兽”的数码宝贝卡牌。",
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
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::staged(
            When::AnyUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(trigger)),
                stages: &DELAY_STAGE,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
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

    static VEMMON: CardDef = CardDef {
        number: "T537-L-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EVO: CardDef = CardDef {
        number: "T537-L-EVO",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-L-DRIVER",
        name: "Driver",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(host) = ctx.all_digimons(Filter::your_digimon()).first().cloned()
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player: ctx.controller,
                        host,
                        indices: vec![0],
                        below_top: false,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn effect_placed_vemmon_triggers_delay_and_discounted_trash_evolution() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &VEMMON, &EVO, &DRIVER]);
            let mut g = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![VEMMON.number.into()]),
                Instance::new(2, vec![CARD.number.into()]).with_effect_placement(),
                Instance::new(3, vec![DRIVER.number.into()]),
            ];
            g.players[0].trash = vec![VEMMON.number.into(), EVO.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 3 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(if accept { EVO.number } else { VEMMON.number })
            );
            assert_eq!(e.committed().memory, if accept { 8 } else { 9 });
        }
    }
    #[test]
    fn delay_labels_same_card_in_hand_and_trash_and_consumes_the_selected_copy() {
        let r = Registry::new(vec![&CARD, &FILL, &VEMMON, &EVO, &DRIVER]);
        for player in [0, 1] {
            for from_hand in [false, true] {
                let mut g = setup();
                g.turn = player;
                g.memory = if player == 0 { 9 } else { -9 };
                g.players[player].battle = vec![
                    Instance::new(1, vec![VEMMON.number.into()]),
                    Instance::new(2, vec![CARD.number.into()]).with_effect_placement(),
                    Instance::new(3, vec![DRIVER.number.into()]),
                ];
                g.players[player].hand = vec![EVO.number.into()];
                g.players[player].trash = vec![VEMMON.number.into(), EVO.number.into()];
                let action = Action::ActivateMain { iid: 3 };
                let mut e = Engine::new(g, &r);
                let mut step = input(&mut e, &r, Ok(action.clone()));
                let mut source_choices = 0;
                for _ in 0..48 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = e.decision().expect("actual decision");
                    let choice = match decision.kind.selection_kind() {
                        DecisionKind::ChooseCards { options, zones, .. }
                            if options.len() == 2
                                && options.iter().all(|card| card == EVO.number) =>
                        {
                            assert_eq!(decision.chooser, player);
                            assert_eq!(zones, &vec![CardZone::Hand, CardZone::Trash]);
                            assert_eq!(
                                e.game().players[player]
                                    .trash
                                    .iter()
                                    .filter(|card| *card == CARD.number)
                                    .count(),
                                1,
                            );
                            assert_eq!(e.game().memory, if player == 0 { 9 } else { -9 });
                            assert_eq!(
                                e.events().iter().filter(|event| matches!(
                                    event,
                                    crate::ClientEvent::EffectActivated { source, owner, effect_ref, .. }
                                        if source.card.as_deref() == Some(CARD.number)
                                            && *owner == player
                                            && effect_ref.as_ref().is_some_and(|r| r.id == "main-2")
                                )).count(),
                                1,
                            );
                            source_choices += 1;
                            Answer::Indices(vec![usize::from(!from_hand)])
                        }
                        _ => crate::card_test_choices::first_complete_selection(&decision.kind),
                    };
                    step = answer(&mut e, &r, choice);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(source_choices, 1);
                assert!(e.refusals().is_empty());
                let own = &e.committed().players[player];
                assert_eq!(
                    own.hand.iter().filter(|c| *c == EVO.number).count(),
                    usize::from(!from_hand),
                );
                assert_eq!(
                    own.trash.iter().filter(|c| *c == EVO.number).count(),
                    usize::from(from_hand),
                );
                assert_eq!(own.trash.iter().filter(|c| *c == CARD.number).count(), 1);
                assert!(!own.battle.iter().any(|i| i.iid == 2));
                assert_eq!(
                    own.battle[0].stack_top().map(String::as_str),
                    Some(EVO.number)
                );
                assert_eq!(e.committed().memory, if player == 0 { 8 } else { -8 });
                let receipt = e
                    .completed_steps()
                    .iter()
                    .find(|s| s.action.as_ref() == Some(&action))
                    .expect("completed public action");
                assert_eq!(receipt.actor, player);
                assert_eq!(receipt.turn_count, 5);
                assert!(receipt.refusals.is_empty());
                for viewer in [0, 1] {
                    let events = receipt.events.project(crate::EventViewer::Seat(viewer));
                    assert_eq!(events.iter().filter(|event| matches!(
                        event,
                        crate::ClientEvent::EffectActivated { source, owner, effect_ref, .. }
                            if source.card.as_deref() == Some(CARD.number)
                                && *owner == player
                                && effect_ref.as_ref().is_some_and(|r| r.id == "main-2")
                    )).count(), 1);
                    assert!(events.iter().any(|event| matches!(
                        event,
                        crate::ClientEvent::Digivolved { card, .. }
                            if card.card.as_deref() == Some(EVO.number) && card.iid == Some(1)
                    )));
                }
            }
        }
    }
    #[test]
    fn main_named_play_and_empty_optional_play_both_place_option() {
        for eligible in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &VEMMON, &EVO, &DRIVER]);
            let mut g = setup();
            g.players[0].battle = vec![Instance::new(1, vec![VEMMON.number.into()])];
            g.players[0].hand = vec![CARD.number.into()];
            if eligible {
                g.players[0].trash = vec![VEMMON.number.into()];
            }
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(
                e.committed().players[0].battle.len(),
                if eligible { 3 } else { 2 }
            );
        }
    }
    #[test]
    fn a_play_with_no_under_placement_never_triggers_delay() {
        let r = Registry::new(vec![&CARD, &FILL, &VEMMON, &EVO, &DRIVER]);
        let mut g = setup();
        g.players[0].battle =
            vec![Instance::new(1, vec![CARD.number.into()]).with_effect_placement()];
        g.players[0].hand = vec![VEMMON.number.into(), EVO.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
    }

    #[test]
    fn security_resolves_through_real_check_and_preserves_receipt() {
        let r = Registry::new(vec![&CARD, &FILL, &VEMMON, &EVO, &DRIVER]);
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

    #[test]
    fn security_free_plays_vemmon_from_hand_or_trash_and_places_option_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &VEMMON, &EVO, &DRIVER]);
        for player in [0, 1] {
            for from_hand in [false, true] {
                let mut g = setup();
                g.turn = 1 - player;
                g.memory = if player == 0 { -9 } else { 9 };
                g.players[player].security = vec![SecCard::down(CARD.number.into())];
                if from_hand {
                    g.players[player].hand = vec![VEMMON.number.into()];
                } else {
                    g.players[player].trash = vec![VEMMON.number.into()];
                }
                g.players[1 - player].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let memory = g.memory;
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
                assert_eq!(e.committed().memory, memory);
                assert!(e.committed().players[player].hand.is_empty());
                assert!(e.committed().players[player].trash.is_empty());
                assert!(e.committed().players[player].security.is_empty());
                assert_eq!(e.committed().players[player].battle.len(), 2);
                for number in [VEMMON.number, CARD.number] {
                    assert!(
                        e.committed().players[player]
                            .battle
                            .iter()
                            .any(|i| { i.stack_top().is_some_and(|card| card == number) })
                    );
                }
            }
        }
    }
}
