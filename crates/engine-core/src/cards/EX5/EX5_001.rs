//! EX5-001 Sunmon（サンモン） — Digi-Egg / Red / Lv.2 / In-Training / [Lesser]/[Light Fang].
//! Digivolve: (none)
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When an effect places the top card of this Digimon in its
//!   digivolution cards, this Digimon may digivolve into a Digimon card in your hand with the
//!   digivolution cost reduced by 1.
//! [Security] (none)
//! Q&A: Q3526/Q5393 — the digivolution REQUIREMENTS are NOT ignored (only the cost is reduced), so
//!   the target must be a hand Digimon whose printed line actually accepts the carrier.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_001::DV_GATE;
use crate::decision::prompt::catalog::ex5_001::DV_TARGET_PICK;

fn on_self_cycle_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // ONLY the ＜CS-cycle＞ (this Digimon's own top → its own bottom digivolution card), not a
    // generic under-placement of an external card.
    if !matches!(
        ctx.event.clone(),
        Event::UnderPlaced {
            self_cycle: true,
            ..
        }
    ) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "digivolve into a Digimon card in your hand" whose printed line accepts THIS carrier (Q3526/
    // Q5393: reqs NOT ignored). Offer the "may" gate only when a legal target exists.
    let valid_targets: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 1 },
        |_| true,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if valid_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let opts: Vec<CardId> = valid_targets
            .iter()
            .filter_map(|&hi| ctx.game.own_hand().get(hi).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DV_TARGET_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = valid_targets.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::ex5_001::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-001",
    name: "サンモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIGHT_FANG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an effect places the top card of this Digimon in its digivolution cards, this Digimon may digivolve into a Digimon card in your hand with the digivolution cost reduced by 1.",
            "【自分のターン】［ターンに1回］このデジモンに重ねられているカードが効果でこのデジモンの進化元に置かれたとき、このデジモンを手札のデジモンカードに支払う進化コスト-1で進化できる。",
            "【我方回合】［每回合1次］疊放在此數碼寶貝的卡片因效果而被放置在此數碼寶貝的進化元時，此數碼寶貝可耗費進化消耗值-1進化成手牌中的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当重叠在此数码宝贝上的卡牌因效果被置于此数码宝贝进化源中时，可以将此数码宝贝以需支付的进化费用-1进化成手牌中的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_self_cycle_digivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Lv.3 that becomes the carrier's active top after the cycle (the digivolve SOURCE).
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The carrier's active top BEFORE the cycle — moved to the bottom by the ＜CS-cycle＞.
    static JUNK: CardDef = CardDef {
        number: "T-JNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A red Lv.4 hand target whose printed line accepts a red Lv.3 source.
    static TARGET4: CardDef = CardDef {
        number: "T-T4",
        name: "Target4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A placer whose [Main] cycles host iid 1's own top → its bottom digivolution card (self_cycle).
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceOwnTopStackAsBottomDigivolution {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A placer whose [Main] does a GENERIC under-placement (a trash card under host 1) — self_cycle
    // is false, so Sunmon must NOT fire.
    static GENERIC_PLACER: CardDef = CardDef {
        number: "T-GPL",
        name: "GenPlacermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: 0,
                            host: ctx.game.test_reference(1),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The ＜CS-cycle＞ (self_cycle) fires Sunmon → the carrier digivolves into a hand Digimon for
    // cost 3 − 1 = 2. Stack [Sunmon, SRC3, JUNK] cycles JUNK → bottom, so SRC3 becomes the top
    // (the digivolve source) and Sunmon stays a live under-card.
    #[test]
    fn self_cycle_offers_cost_reduced_digivolve() {
        let reg = Registry::new(vec![&CARD, &SRC3, &JUNK, &TARGET4, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX5-001", "T-S3", "T-JNK"])); // Sunmon buried, JUNK top
        g.players[0].battle.push(inst(2, &["T-PLC"])); // the cycler
        g.players[0].hand = vec!["T-T4".into()]; // the digivolve target
        g.players[0].deck = vec!["T-JNK".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier on field");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-T4"),
            "the carrier digivolved into the hand Digimon"
        );
        assert_eq!(c.memory, 3, "cost 3 reduced by 1 → paid 2 (5 → 3)");
    }

    // A GENERIC under-placement (self_cycle = false) must NOT offer the digivolve.
    #[test]
    fn generic_under_placement_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &SRC3, &JUNK, &TARGET4, &GENERIC_PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-001", "T-S3"])); // Sunmon buried under SRC3
        g.players[0].battle.push(inst(2, &["T-GPL"]));
        g.players[0].trash = vec!["T-JNK".into()]; // the card placed under (generic, not a cycle)
        g.players[0].hand = vec!["T-T4".into()];
        g.players[0].deck = vec!["T-JNK".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // No digivolve: TARGET4 stays in hand and the carrier's active top is unchanged.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-T4"),
            "no digivolve → target still in hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .last()
                .map(String::as_str),
            Some("T-S3"),
            "a generic under-placement did not trigger the digivolve"
        );
    }

    #[test]
    fn failed_cycle_digivolution_keeps_actual_would_return_without_discounting_next_attempt() {
        static LEAVING: CardDef = CardDef {
            number: "T-EX5-CYCLE-LEAVING",
            name: "Leaving source",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.self_iid.clone().unwrap(),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &JUNK, &TARGET4, &PLACER, &LEAVING]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &[CARD.number, LEAVING.number, JUNK.number]),
            inst(2, &[PLACER.number]),
        ];
        g.players[0].hand = vec![TARGET4.number.into()];
        g.players[0].deck = vec![JUNK.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.processing_label.as_ref(),
            Some(DV_GATE.text())
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let after = e.committed();
        assert!(!after.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            after.players[0]
                .hand
                .iter()
                .any(|card| card.number() == LEAVING.number)
        );
        assert!(
            after.players[0]
                .hand
                .iter()
                .any(|card| card.number() == TARGET4.number)
        );
        assert!(
            after.players[0]
                .trash
                .iter()
                .any(|card| card.number() == CARD.number)
        );
        assert!(
            after.players[0]
                .trash
                .iter()
                .any(|card| card.number() == JUNK.number)
        );
        assert_eq!(after.memory, 5);
        assert_eq!(after.next_digivolve_discount, 0);
        let mut next = after.clone();
        next.players[0].battle.push(inst(3, &[SRC3.number]));
        let hand_idx = next.players[0]
            .hand
            .iter()
            .position(|c| c == TARGET4.number)
            .unwrap();
        let mut e = Engine::new(next, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx,
                target: 3
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 2);
        assert_eq!(
            e.committed().players[0]
                .battle
                .last()
                .unwrap()
                .stack()
                .last()
                .map(String::as_str),
            Some(TARGET4.number)
        );
    }
}
