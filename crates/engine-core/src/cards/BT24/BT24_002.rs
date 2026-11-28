//! BT24-002 Bukamon（プカモン） — Digi-Egg / Blue / Lv.2 / In-Training / [Lesser]/[Iliad]/[TS].
//! Effect: (none)
//! Inherited: [End of Your Turn] [Once Per Turn] By paying 1 cost, this blue Digimon with the
//!            [TS] trait unsuspends.
//! Security: (none)
//! Q5575 concerns end-of-turn ordering; benefit eligibility is checked after payment (§15-7-5).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_002::PAY_GATE;

/// Inherited `[End of Your Turn][OPT]`: by paying 1 cost, the blue [TS] host unsuspends.
const INHERITED_END_OF_TURN_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PAY_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 1 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(host) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            if !ctx
                .game
                .effective_colors(ctx.registry, &host)
                .contains(&Color::Blue)
            {
                return Ok(Outcome::Nothing);
            }
            let Some(top) = top_card_def(ctx.game, ctx.registry, &host) else {
                return Ok(Outcome::Nothing);
            };
            if !crate::card_query::catalog::bt24_002::TRAIT_EXACT_1.matches(&top) {
                return Ok(Outcome::Nothing);
            }

            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: host }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-002",
    name: "プカモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Your Turn] [Once Per Turn]",
            "【自分のターン終了時】[ターンに1回]",
            "【我方回合結束時】［每回合1次］",
            "【我方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Your Turn] [Once Per Turn] By paying 1 cost, this blue Digimon with the [TS] trait unsuspends.",
            "【自分のターン終了時】[ターンに1回]1コスト支払うことで、特徴に「TS」を持つ青のこのデジモンをアクティブにする。",
            "【我方回合結束時】［每回合1次］耗費消耗值1，將擁有「TS」特徵藍色的此數碼寶貝置為活動狀態。",
            "【我方的回合结束时】[每回合1次]可支付1费用，并将拥有“TS”特征且颜色为蓝色的此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::EndOfTurn,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &INHERITED_END_OF_TURN_UNSUSPEND_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_TS: CardDef = CardDef {
        number: "T-BTS",
        name: "Bluetsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A blue host without the benefit trait.
    static BLUE_PLAIN: CardDef = CardDef {
        number: "T-BPL",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        g
    }

    // End of your turn: pay 1 cost → the suspended blue [TS] host unsuspends.
    #[test]
    fn pays_one_and_unsuspends_at_end_of_turn() {
        let reg = Registry::new(vec![&CARD, &BLUE_TS, &FILLER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT24-002", "T-BTS"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the blue [TS] host unsuspended"
        );
        // Pass set memory to 3 on the opponent's side (p0-signed −3); paying 1 pushed it to −4.
        assert_eq!(c.memory, -4, "1 cost was paid on top of the Pass");
    }

    // Declining the pay gate leaves the host suspended and the memory untouched.
    #[test]
    fn declined_gate_stays_suspended() {
        let reg = Registry::new(vec![&CARD, &BLUE_TS, &FILLER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT24-002", "T-BTS"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "declined → stays suspended"
        );
        assert_eq!(c.memory, -3, "no cost paid (only the Pass move)");
    }

    // §15-7-4/-5: an ALREADY-unsuspended host has nothing to gain, yet the gate is still offered;
    // answering yes really pays the 1 cost and the unsuspend is a no-op.
    #[test]
    fn the_pay_gate_is_offered_with_an_unsuspended_host() {
        let reg = Registry::new(vec![&CARD, &BLUE_TS, &FILLER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT24-002", "T-BTS"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with an unsuspended host");
        let c = e.committed();
        assert_eq!(c.memory, -4, "the cost was really paid on top of the Pass");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the host is (still) unsuspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    #[test]
    fn non_ts_host_can_pay_without_unsuspending() {
        for pay in [false, true] {
            let reg = Registry::new(vec![&CARD, &BLUE_PLAIN, &FILLER]);
            let mut g = base();
            g.players[0]
                .battle
                .push(inst(1, &["BT24-002", "T-BPL"], true));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Pass);
            let mut saw_gate = false;
            for _ in 0..20 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("decision").clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        assert_eq!(d.prompt.label.as_ref(), Some(PAY_GATE.text()));
                        saw_gate = true;
                        e.answer_choice(Answer::Bool(pay))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => panic!("unexpected decision: {d:?}"),
                };
            }
            assert!(saw_gate);
            assert_ne!(r, StepResult::AwaitDecision);
            assert_eq!(e.committed().memory, if pay { -4 } else { -3 });
            assert!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("host")
                    .suspended
            );
        }
    }
}
