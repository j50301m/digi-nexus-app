//! BT22-049 Vegiemon（ベジーモン） — Digimon / Green / Lv.4 / DP 3000 / play 3 / Champion / Virus /
//!   [Carnivorous Plant][DM][Ver.2].
//! Digivolve: Green Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! [Effect]
//!   [End of Your Turn] [Once Per Turn] By placing 3 Digimon cards with the [Ver.2] trait from your
//!     trash face down as this Digimon's bottom digivolution cards, it may digivolve into a Digimon
//!     card with the [Ver.2] trait in the hand or trash.
//! [Inherited] ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle,
//!   it checks security before the attack ends.)
//! [Security] (none)
//! Q&A: Q4902 — the "by" cost requires placing exactly 3 [Ver.2] cards face down; you can NOT meet it
//!   by placing only 2 (a "by" condition is all-or-nothing).
//!
//! Q&A references: Q3663.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_049::FACEDOWN_PICK;
use crate::decision::prompt::catalog::bt22_049::PLACE_GATE;
use crate::decision::prompt::catalog::bt22_049::TARGET_PICK;

fn is_ver2_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt22_049::TRAIT_EXACT_1.matches(&d)
}
/// `[End of Your Turn][OPT]`: place 3 [Ver.2] trash cards face down, then digivolve into a [Ver.2]
/// in hand or trash.
static END_OF_TURN_PLACE_AND_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashFacedownUnderSelf {
        accept: is_ver2_digimon,
        count: 3,
        prompt: &FACEDOWN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let p = ctx.controller;

        // §15-7-2 / §15-8-3-7 (Q3663): the digivolve target is read, and chosen, on the board the
        // placement left — the placed cards are out of the trash, so no index adjustment.
        let mut targets: Vec<(bool, usize)> = Vec::new();
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(is_ver2_digimon)
                && ctx.hand_digivolution_payment_allows(
                    &me,
                    i,
                    &Payment::PrintedCost { discount: 0 },
                )
            {
                targets.push((false, i));
            }
        }
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if ctx.registry.get(c).is_some_and(is_ver2_digimon)
                && ctx.trash_digivolution_payment_allows(
                    &me,
                    i,
                    &Payment::PrintedCost { discount: 0 },
                )
            {
                targets.push((true, i));
            }
        }
        if targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        // One pass builds card + zone tag together, so the two lists can never diverge.
        let (target_cards, target_zones): (Vec<CardId>, Vec<CardZone>) = targets
            .iter()
            .filter_map(|&(from_trash, i)| {
                let (zone, tag) = if from_trash {
                    (ctx.game.trash(p), CardZone::Trash)
                } else {
                    (ctx.game.own_hand(), CardZone::Hand)
                };
                zone.get(i).cloned().map(|c| (c, tag))
            })
            .unzip();
        // The independent may evolution can be declined without undoing placement.
        let Some(&(from_trash, target_index)) = ctx
            .pick_from_cards_zoned_prompt(target_cards, target_zones, 0, 1, &TARGET_PICK)?
            .first()
            .and_then(|&pos| targets.get(pos))
        else {
            return Ok(Outcome::Nothing);
        };
        let payment = Payment::PrintedCost { discount: 0 };
        let op = if from_trash {
            Op::EffectDigivolveFromTrash {
                controller: p,
                target: me,
                trash_index: target_index,
                payment,
                requirements: crate::effect_evolution::catalog::bt22_049::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }
        } else {
            Op::EffectDigivolveFromHand {
                controller: p,
                target: me,
                hand_index: target_index,
                payment,
                requirements: crate::effect_evolution::catalog::bt22_049::RESPECT.mode(),
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            }
        };
        Ok(Outcome::Sequence(vec![op]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT22-049",
    name: "ベジーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Lv.3 w/[DM] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CARNIVOROUS_PLANT,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_2,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[End of Your Turn] [Once Per Turn]",
            "【自分のターン終了時】[ターンに1回]",
            "【我方回合結束時】［每回合1次］",
            "【我方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Your Turn] [Once Per Turn] By placing 3 Digimon cards with the [Ver.2] trait from your trash face down as this Digimon's bottom digivolution cards, it may digivolve into a Digimon card with the [Ver.2] trait in the hand or trash.",
            "【自分のターン終了時】[ターンに1回]自分のトラッシュから、特徴に「Ver.2」を持つデジモンカード3枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンを手札/トラッシュの特徴に「Ver.2」を持つデジモンカードに進化できる。",
            "【我方回合結束時】［每回合1次］從我方廢卡區中，將3張擁有「Ver.2」特徵的數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝可以進化成手牌/廢卡區中擁有「Ver.2」特徵的數碼寶貝卡。",
            "【我方的回合结束时】[每回合1次]可从我方的废弃区中，将3张拥有“Ver.2”特征的数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并可以将此数码宝贝进化成手牌/废弃区中拥有“Ver.2”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::EndOfTurn,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &END_OF_TURN_PLACE_AND_DIGIVOLVE_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static V2A: CardDef = CardDef {
        number: "T-V2A",
        name: "V2amon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::DM, crate::TypeTrait::VER_2],
        ..CardDef::EMPTY
    };
    // A [Ver.2] Ultimate the Vegiemon digivolves INTO (accepts a Lv.4 [DM] source).
    static V2TARGET: CardDef = CardDef {
        number: "T-V2T",
        name: "V2target",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DM, crate::TypeTrait::VER_2],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn structure_end_of_turn_effect_and_piercing() {
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::EndOfTurn && (e.uses_per_turn == 1))
        );
        assert_eq!(CARD.persistent.len(), 1, "inherited ＜Piercing＞");
    }

    // [End of Your Turn]: place 3 [Ver.2] from trash face down, then digivolve into the hand [Ver.2].
    #[test]
    fn places_three_facedown_and_digivolves_into_hand_ver2() {
        let reg = Registry::new(vec![&CARD, &V2A, &V2TARGET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0; // passing with 0 memory ends the turn → [End of Your Turn] fires
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-049"], false));
        g.players[0].hand = vec!["T-V2T".into()];
        g.players[0].trash = vec!["T-V2A".into(), "T-V2A".into(), "T-V2A".into()];
        g.players[0].deck = vec!["T-V2A".into()]; // §8-1-3 draw on the digivolve
        let mut e = Engine::new(g, &reg);
        // The [End of Your Turn] trigger fires when the turn ends; `Action::Pass` ends the turn.
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { min, .. } => {
                    let count = if min == 0 { 1 } else { min };
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..count as usize).collect()),
                    )
                }
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(options.into_iter().take(1).collect()),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let veg = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Vegiemon instance");
        assert_eq!(
            veg.stack_top().map(String::as_str),
            Some("T-V2T"),
            "Vegiemon digivolved into the [Ver.2] target"
        );
        // 3 face-down dvc placed under it (below the just-added top).
        assert_eq!(
            common::facedown_digivolution_count(c, 1),
            3,
            "3 face-down dvc"
        );
    }

    // §15-7-5: with exactly 3 [Ver.2] in the trash and none in hand, the placement leaves nothing to
    // digivolve into — but burying 3 cards face down is worth doing on its own, so the offer stands.
    #[test]
    fn the_place_gate_is_offered_with_nothing_to_digivolve_into() {
        let reg = Registry::new(vec![&CARD, &V2A, &V2TARGET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-049"], false));
        g.players[0].trash = vec!["T-V2A".into(), "T-V2A".into(), "T-V2A".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            saw_gate |= d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(PLACE_GATE.text())
                && d.prompt.intent == PickIntent::MayActivate;
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLACE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { min, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..min as usize).collect()),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert!(
            saw_gate,
            "the gate was offered with nothing to digivolve into"
        );
        let c = e.committed();
        assert_eq!(
            common::facedown_digivolution_count(c, 1),
            3,
            "the cost was really paid — 3 cards were buried face down"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT22-049"),
            "and nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }
    #[test]
    fn paid_mixed_sources_require_actual_reduction_and_preserve_no_benefit_on_restore() {
        static REDUCE_GATE: PromptRef = PromptRef::new(
            "Suspend the helper?",
            "補助をレストさせる？",
            "使輔助休息？",
            "使辅助休息？",
        );
        static HELPER: CardDef = CardDef {
            number: "T-BT22-MIXED-HELPER",
            name: "Mixed payment helper",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtActivation(|ctx| {
                        ctx.event.subject() == Some(ctx.game.test_reference(1))
                    })),
                    run: |ctx| {
                        Ok(if ctx.pick_yesno_prompt(&REDUCE_GATE)? {
                            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![crate::OpData::Suspend {
                                    iid: ctx.game.test_reference(2),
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
        static INTO: CardDef = CardDef {
            number: "T-BT22-MIXED-INTO9",
            name: "Mixed result",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            traits: &[crate::TypeTrait::VER_2],
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(4),
                cost: 9,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static WRONG: CardDef = CardDef {
            number: "T-BT22-MIXED-WRONG",
            name: "Wrong source result",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            traits: &[crate::TypeTrait::VER_2],
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(5),
                cost: 0,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &V2A, &HELPER, &INTO, &WRONG]);
        for available in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 5;
            g.next_iid = 10;
            g.players[0].battle = vec![
                inst(1, &[CARD.number], false),
                inst(2, &[HELPER.number], !available),
            ];
            g.players[0].hand = vec![WRONG.number.into(), INTO.number.into()];
            g.players[0].trash = vec![
                V2A.number.into(),
                V2A.number.into(),
                V2A.number.into(),
                INTO.number.into(),
                WRONG.number.into(),
            ];
            g.players[0].deck = vec![V2A.number.into(); 5];
            g.players[1].deck = vec![V2A.number.into(); 5];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                crate::cards::common::act_with_placement_order(&mut e, Action::Pass),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.processing_label.as_ref().or(e
                    .decision()
                    .unwrap()
                    .prompt
                    .label
                    .as_ref()),
                Some(PLACE_GATE.text())
            );
            assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
            let mut no_cost = Engine::restore(e.snapshot(), &reg);
            assert_eq!(no_cost.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(
                common::facedown_digivolution_count(no_cost.committed(), 1),
                0
            );
            assert_eq!(no_cost.committed().players[0].trash.len(), 5);
            assert_eq!(
                no_cost.committed().players[0].hand,
                [WRONG.number, INTO.number]
            );
            assert_eq!(no_cost.committed().memory, -3);
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(FACEDOWN_PICK.text())
            );
            let step = crate::cards::common::resume_with_placement_order(
                &mut e,
                Answer::Indices(vec![0, 1, 2]),
            );
            if !available {
                assert_eq!(step, StepResult::Idle);
                assert_eq!(common::facedown_digivolution_count(e.committed(), 1), 3);
                assert_eq!(
                    e.committed().players[0].battle[0]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some(CARD.number)
                );
                assert_eq!(e.committed().players[0].trash, [INTO.number, WRONG.number]);
                assert_eq!(e.committed().players[0].hand, [WRONG.number, INTO.number]);
                assert_eq!(e.committed().memory, -3);
                continue;
            }
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(TARGET_PICK.text())
            );
            let DecisionKind::ChooseCards {
                options,
                zones,
                min,
                max,
                ..
            } = e.decision().unwrap().kind.selection_kind()
            else {
                panic!("expected fresh mixed-source pick");
            };
            assert_eq!(
                options,
                &vec![INTO.number.to_string(), INTO.number.to_string()]
            );
            assert_eq!(zones, &vec![CardZone::Hand, CardZone::Trash]);
            assert_eq!((*min, *max), (0, 1));
            let mut declined = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                declined.answer_choice(Answer::Indices(vec![])),
                StepResult::Idle
            );
            assert_eq!(
                common::facedown_digivolution_count(declined.committed(), 1),
                3
            );
            assert!(!declined.committed().players[0].battle[1].suspended);
            assert_eq!(
                declined.committed().players[0].battle[0]
                    .stack()
                    .last()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(
                declined.committed().players[0].trash,
                [INTO.number, WRONG.number]
            );
            assert_eq!(
                declined.committed().players[0].hand,
                [WRONG.number, INTO.number]
            );
            assert_eq!(declined.committed().memory, -3);
            for origin in [0, 1] {
                let mut selected = Engine::restore(e.snapshot(), &reg);
                assert_eq!(
                    selected.answer_choice(Answer::Indices(vec![origin])),
                    StepResult::Idle
                );
                assert_eq!(
                    common::facedown_digivolution_count(selected.committed(), 1),
                    3
                );
                assert!(selected.committed().players[0].battle[1].suspended);
                assert_eq!(
                    selected.committed().players[0].battle[0]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some(INTO.number)
                );
                assert_eq!(selected.committed().memory, -10);
                assert_eq!(selected.committed().next_digivolve_discount, 0);
                if origin == 0 {
                    assert_eq!(
                        selected.committed().players[0].trash,
                        [INTO.number, WRONG.number]
                    );
                    assert_eq!(
                        selected.committed().players[0]
                            .hand
                            .first()
                            .map(|card| card.as_str()),
                        Some(WRONG.number)
                    );
                } else {
                    assert_eq!(selected.committed().players[0].trash, [WRONG.number]);
                    assert_eq!(
                        &selected.committed().players[0].hand[..2],
                        &[WRONG.number, INTO.number]
                    );
                }
                let mut same = Engine::restore(e.snapshot(), &reg);
                assert_eq!(
                    same.answer_choice(Answer::Indices(vec![origin])),
                    StepResult::Idle
                );
                assert_eq!(
                    serde_json::to_value(selected.committed()).unwrap(),
                    serde_json::to_value(same.committed()).unwrap()
                );
            }
        }
    }
}
