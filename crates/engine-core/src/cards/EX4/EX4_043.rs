//! EX4-043 Garurumon（ガルルモン） — Black Digimon, Lv.4, DP 5000, play cost 5, Champion, [Beast], Virus.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [When Digivolving] 1 of your other Digimon may digivolve into a level 6 or lower Digimon
//!         card with [Greymon] in its name in your hand for the digivolution cost. When that Digimon
//!         would digivolve by this effect, reduce the digivolution cost by 2.
//! Inherited: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//! Security: (none)

use crate::card_query::catalog::ex4_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_043::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex4_043::SOURCE_PICK;
use crate::decision::prompt::catalog::ex4_043::TARGET_PICK;

fn greymon_le6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(6)
        && query::NAME_CONTAINS_GREYMON.matches(&d)
}

/// [When Digivolving] body: 1 of your OTHER Digimon may digivolve into a Lv≤6 hand card matching
/// `target_ok`, for the cost reduced by 2.
fn when_digivolving_other_into(
    ctx: &ActivationCtx,
    target_ok: fn(LiveCard<'_>) -> bool,
) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let sources = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
    let hand_cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, c)| {
            ctx.registry.get(c).is_some_and(target_ok)
                && sources.iter().any(|source| {
                    ctx.hand_digivolution_payment_allows(
                        source,
                        *index,
                        &Payment::PrintedCost { discount: 2 },
                    )
                })
        })
        .map(|(i, _)| i)
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = hand_cands
            .iter()
            .flat_map(|&hand_index| {
                sources
                    .iter()
                    .filter(move |&source| {
                        ctx.hand_digivolution_payment_allows(
                            source,
                            hand_index,
                            &Payment::PrintedCost { discount: 2 },
                        )
                    })
                    .cloned()
                    .map(move |source| (hand_index, source))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: source,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::ex4_043::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    when_digivolving_other_into(ctx, greymon_le6)
}

pub static CARD: CardDef = CardDef {
    number: "EX4-043",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] 1 of your other Digimon may digivolve into a level 6 or lower Digimon card with [Greymon] in its name in your hand for the digivolution cost. When that Digimon would digivolve by this effect, reduce the digivolution cost by 2.",
            "【進化時】他の自分のデジモン1体を手札の名称に「グレイモン」を含むLv.6以下のデジモンカードに進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。",
            "【進化時】我方1隻其他的數碼寶貝可以耗費進化消耗值進化成手牌中名稱包含「暴龍獸」Lv.6以下的數碼寶貝卡。以此效果進化時，耗費進化消耗值-2。",
            "【进化时】可以支付进化费用将我方另1只数码宝贝进化成手牌中的名称中包含“暴龙兽”且等级不高于Lv.6的数码宝贝卡牌。当通过此效果将要进化时，需支付的进化费用-2。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Greymon] hand target accepting a Lv.3 source for cost 3.
    static GREYMON4: CardDef = CardDef {
        number: "T-GREY4",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static SRC2: CardDef = CardDef {
        number: "T-SRC2",
        name: "Src2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: another Digimon (iid 2, from a Lv.3 source) digivolves into a Lv.4 Greymon
    // in hand for cost 3 − 2 = 1.
    #[test]
    fn other_digimon_digivolves_into_greymon_reduced() {
        let reg = Registry::new(vec![&CARD, &SRC3, &GREYMON4, &SRC2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        // Digivolve Garurumon from iid 1 (over a Lv.3 source).
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        // The OTHER Digimon that will digivolve into the hand Greymon.
        g.players[0].battle.push(inst(2, &["T-SRC3"]));
        g.players[0].hand = vec!["EX4-043".into(), "T-GREY4".into()];
        g.players[0].deck = vec!["T-SRC2".into(); 3]; // §8-1-3 draws
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.stack_top().map(String::as_str) == Some("T-GREY4")),
            "the OTHER Digimon digivolved into the hand Greymon"
        );
        // Garurumon digivolve cost 2 + Greymon line cost (3 − 2 = 1) = 3 memory spent.
        assert_eq!(crate::memory_from(c, 0), before - 3);
    }

    #[test]
    fn other_digivolution_filters_sources_by_actual_payment_and_restores_after_card_pick() {
        static COST_GATE: PromptRef = PromptRef::new(
            "Suspend the helper?",
            "補助をレストさせる？",
            "使輔助數碼寶貝休息？",
            "使辅助数码宝贝休息？",
        );
        static REDUCER: CardDef = CardDef {
            number: "T-EX4-OTHER-REDUCER",
            name: "Reducer source",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtActivation(|ctx| {
                        ctx.event.subject() == ctx.self_iid.clone()
                    })),
                    run: |ctx| {
                        Ok(if ctx.pick_yesno_prompt(&COST_GATE)? {
                            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(4),
                                }],
                                replace: crate::ReplaceData::ReduceDigivolveCost(2),
                            })
                        } else {
                            crate::OutcomeData::Nothing
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static EXPENSIVE: CardDef = CardDef {
            number: "T-EX4-OTHER-GREY14",
            name: "グレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(3),
                cost: 14,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &SRC2, &REDUCER, &EXPENSIVE]);
        for available in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 2;
            g.next_iid = 10;
            g.players[0].battle = vec![
                inst(1, &[SRC3.number]),
                inst(2, &[REDUCER.number]),
                inst(3, &[SRC3.number]),
                inst(4, &[SRC2.number]),
            ];
            g.players[0].battle[3].suspended = !available;
            g.players[0].hand = vec![CARD.number.into(), EXPENSIVE.number.into()];
            g.players[0].deck = vec![SRC2.number.into(); 2];
            let mut e = Engine::new(g, &reg);
            let step = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            if !available {
                assert_eq!(step, StepResult::Idle);
                assert_eq!(e.committed().memory, 0);
                assert_eq!(
                    e.committed().players[0].battle[1].stack(),
                    &[REDUCER.number]
                );
                assert!(
                    e.committed().players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == EXPENSIVE.number)
                );
                continue;
            }
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(
                e.decision().unwrap().prompt.processing_label.as_ref(),
                Some(DIGIVOLVE_GATE.text())
            );
            assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
            let mut declined = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                declined.answer_choice(Answer::Bool(false)),
                StepResult::Idle
            );
            assert!(!declined.committed().players[0].battle[3].suspended);
            assert_eq!(declined.committed().memory, 0);
            let DecisionKind::ChooseGrouped {
                options, locations, ..
            } = e.decision().unwrap().kind.selection_kind()
            else {
                panic!("expected compatible hand card and payable source together");
            };
            assert_eq!(options[0], EXPENSIVE.number);
            assert_eq!(
                locations
                    .iter()
                    .flatten()
                    .map(|location| location.iid)
                    .collect::<Vec<_>>(),
                [2]
            );
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision,
                "a hand card alone does not accept the optional evolution"
            );
            let mut restored = Engine::restore(e.snapshot(), &reg);
            for engine in [&mut e, &mut restored] {
                assert_eq!(
                    engine.answer_choice(Answer::Indices(vec![0, 1])),
                    StepResult::Idle
                );
                assert_eq!(engine.committed().memory, -10);
                assert!(engine.committed().players[0].battle[3].suspended);
                assert_eq!(
                    engine.committed().players[0].battle[1]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some(EXPENSIVE.number)
                );
                assert_eq!(
                    engine.committed().players[0].battle[2].stack(),
                    &[SRC3.number]
                );
                assert_eq!(engine.committed().next_digivolve_discount, 0);
            }
            assert_eq!(
                serde_json::to_value(e.committed()).unwrap(),
                serde_json::to_value(restored.committed()).unwrap()
            );
        }
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
