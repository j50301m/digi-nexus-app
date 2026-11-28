//! BT9-012 Greymon (X Antibody)（グレイモンX抗体） — Red Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Dinosaur]/[X Antibody], Vaccine.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Greymon]
//! Inherited: [All Turns] When this Digimon has [Greymon] or [Omnimon] in its name and an effect
//!            would delete it or return it to your hand or deck, you may trash 2 cards of the same
//!            level in this Digimon's digivolution cards to prevent it from leaving play.
//! Security: (none)
//!
//! References: Q1803, Q1804, Q1805, §14, §17.

use crate::card_query::catalog::bt9_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_012::LEVEL_PICK;
use crate::decision::prompt::catalog::bt9_012::PAIR_PICK;
use crate::decision::prompt::catalog::bt9_012::PREVENT_GATE;

static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // Self-replacement only (the W6 sweep also dispatches WouldLeave to OTHER instances).
        if iid != host {
            return false;
        }
        // Q1805 cause gate: "an effect would delete it or return it" — only an EFFECT leave (battle /
        // §17 DP-zero rule deletion have `by_player == None`).
        if by_player.is_none() {
            return false;
        }
        // Name gate: the carrier's name must contain [Greymon] or [Omnimon].
        if !top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            d.matches_name(&query::NAME_CONTAINS_GREYMON)
                || d.matches_name(&query::NAME_CONTAINS_OMNIMON)
        }) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSameLevelPair {
            host: CostPlacementHost::This,
            level_prompt: &LEVEL_PICK,
            pair_prompt: &PAIR_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-012",
    name: "グレイモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When this Digimon has [Greymon] or [Omnimon] in its name and an effect would delete it or return it to your hand or deck, you may trash 2 cards of the same level in this Digimon’s digivolution cards to prevent it from leaving play.",
            "【お互いのターン】名称に「グレイモン」か「オメガモン」を含むこのデジモンが効果で消滅するときか、手札、デッキに戻るとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、消滅せず、手札、デッキに戻らない。",
            "【雙方回合】名稱包含「暴龍獸」或「奧米加獸」的此數碼寶貝因效果即將消滅時，或即將放回手牌、卡組時，從此數碼寶貝的進化元中，廢除2張相同Lv.的卡片，該數碼寶貝即不會消滅，不會放回手牌、卡組。",
            "【双方的回合】当名称中包含“暴龙兽”或“奥米加兽”的此数码宝贝因效果将要被消灭时，或将要放回到手牌、卡组时，可丢弃此数码宝贝进化源中2张Lv.相同的卡牌，并使此数码宝贝不会被消灭，不会放回到手牌、卡组。",
        ),
    }],
    effects: &[Effect::staged(
        When::WouldLeave,
        StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &WOULD_LEAVE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Greymon]-name Lv.6 top so the inherited box's name gate passes.
    static GREYMON_TOP: CardDef = CardDef {
        number: "T-GREY6",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Two Lv.5 cards (a same-level pair) + a Lv.4.
    static LV5_A: CardDef = CardDef {
        number: "T-L5A",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static LV5_B: CardDef = CardDef {
        number: "T-L5B",
        name: "スカルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes 1 of YOUR Digimon (an effect-driven leave).
    fn del(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An effect delete is prevented by trashing two same-level (Lv.5) digivolution cards.
    #[test]
    fn effect_delete_prevented_by_trashing_same_level_pair() {
        let reg = Registry::new(vec![&CARD, &GREYMON_TOP, &LV5_A, &LV5_B, &LV4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's delete is an opponent effect to p0
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // memory on p1's side (negative = p1) so p1 can use the Option
        g.next_iid = 30;
        // p0's stack: [Lv4, Lv5A, Lv5B, BT9-012, WarGreymon(top)]. BT9-012 is buried; the carrier's
        // name 「ウォーグレイモン」 contains 「グレイモン」; the Lv.5 pair (Lv5A/Lv5B) is trashable.
        let mut mon = stack_of(1, &["T-L4", "T-L5A", "T-L5B", "BT9-012", "T-GREY6"]);
        mon.suspended = false;
        g.players[0].battle.push(mon);
        g.players[1].battle.push(stack_of(20, &["T-L4"])); // §4-22 Red colour source so p1 can use the Red Option
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        for _ in 0..16 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { options, .. } => {
                    assert_eq!(options, ["T-L4", "T-L5A", "T-L5B", "BT9-012"]);
                    assert_eq!(
                        e.answer_choice(Answer::Indices(vec![0, 2])),
                        StepResult::AwaitDecision,
                        "a mixed-level pair must be rejected, never substituted"
                    );
                    e.answer_choice(Answer::Indices(vec![1, 2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let mon = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(mon.is_some(), "the Digimon did NOT leave (prevent paid)");
        // The two Lv.5 cards were trashed; the Lv.4 base + BT9-012 + top remain.
        let st = &mon.unwrap().stack();
        assert!(
            !st.contains(&"T-L5A".to_string()) && !st.contains(&"T-L5B".to_string()),
            "Lv.5 pair trashed"
        );
        assert!(st.contains(&"T-L4".to_string()) && st.contains(&"BT9-012".to_string()));
    }

    // Q1805: a DP-zero (rule) deletion does NOT trigger the prevent — no gate offered.
    #[test]
    fn dp_zero_deletion_does_not_prevent() {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // memory on p1's side (negative = p1) so p1 can use the Option
        g.next_iid = 30;
        // A Greymon X carrier with a same-level pair available, BUT we delete it via DP-zero (-12000).
        let mut mon = stack_of(1, &["T-L5A", "T-L5B", "BT9-012", "T-GREY6"]);
        mon.suspended = false;
        g.players[0].battle.push(mon);
        g.players[1].battle.push(stack_of(20, &["T-GREY6"])); // §4-22 Red colour source so p1 can use the Red Option
        // An opponent Option that reduces a Digimon's DP to 0 (a §17 rule deletion follows).
        fn zero(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::ModifyDp {
                    iid: ctx.game.test_reference(t),
                    delta: -12000,
                    duration: crate::DurationData::ThisTurn,
                },
            ]))
        }
        static ZEROER: CardDef = CardDef {
            number: "T-ZERO",
            name: "Zeroer",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| zero(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREYMON_TOP, &LV5_A, &LV5_B, &ZEROER]);
        g.players[1].hand = vec!["T-ZERO".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gates += 1;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            gates, 0,
            "Q1805: DP-zero rule deletion does not offer the prevent"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Digimon was deleted by DP-zero"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        let reg = Registry::new(vec![
            &CARD,
            &GREYMON_TOP,
            &LV5_A,
            &LV5_B,
            &LV4,
            &DELETER,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 30;
        let mut mon = stack_of(1, &["T-L4", "T-L5A", "T-L5B", "BT9-012", "T-GREY6"]);
        mon.suspended = false;
        g.players[0].battle.push(mon);
        g.players[0].battle.push(stack_of(2, &["BT10-084"])); // bare Tactimon
        g.players[1].battle.push(stack_of(20, &["T-L4"]));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { options, .. } => {
                    assert_eq!(options, ["T-L4", "T-L5A", "T-L5B", "BT9-012"]);
                    e.answer_choice(Answer::Indices(vec![1, 2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 30, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: the redirect trashed 0 of 2 ⇒ the cost is unmet ⇒ the Digimon was deleted"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "Tactimon had nothing to give"
        );
    }
    #[test]
    fn a_protected_x_antibody_alias_cannot_pay_a_same_level_pair() {
        let reg = Registry::new(vec![
            &CARD,
            &GREYMON_TOP,
            &LV4,
            &DELETER,
            &crate::cards::card_bt9_109::CARD,
            &crate::cards::card_bt20_083::CARD,
        ]);
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = -3;
        game.players[0].battle.push(stack_of(
            1,
            &["BT9-109", "BT20-083", "T-L4", "BT9-012", "T-GREY6"],
        ));
        game.players[1].battle.push(stack_of(20, &["T-L4"]));
        game.players[1].hand = vec!["T-DEL".into()];
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        for _ in 0..16 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            if matches!(
                decision.kind.selection_kind(),
                DecisionKind::ChooseGrouped { .. }
            ) {
                break;
            }
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            result = engine.answer_choice(answer);
        }
        let decision = engine.decision().unwrap();
        assert!(
            matches!(decision.kind.selection_kind(), DecisionKind::ChooseGrouped { options, .. }
            if options == &["BT20-083", "T-L4", "BT9-012"])
        );
        assert_eq!(decision.prompt.untrashable_options, vec![0]);
        engine = Engine::restore(engine.snapshot(), &reg);
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.untrashable_options,
            vec![0]
        );
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![1, 2])),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            ["BT9-109", "BT20-083", "T-GREY6"]
        );
        assert_eq!(engine.committed().players[0].trash.len(), 2);
    }

    #[test]
    fn protected_same_level_card_does_not_make_an_unpayable_pair_available() {
        let reg = Registry::new(vec![
            &CARD,
            &GREYMON_TOP,
            &LV4,
            &DELETER,
            &crate::cards::card_bt9_109::CARD,
            &crate::cards::card_ex11_053::CARD,
        ]);
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = -3;
        game.players[0]
            .battle
            .push(stack_of(1, &["BT9-109", "EX11-053", "BT9-012", "T-GREY6"]));
        game.players[1].battle.push(stack_of(20, &["T-L4"]));
        game.players[1].hand = vec!["T-DEL".into()];
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        for _ in 0..16 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            assert_ne!(
                decision
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(decision.prompt.label.as_ref())
                    .cloned()
                    .as_ref(),
                Some(PREVENT_GATE.text())
            );
            result = match decision.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => engine.answer_choice(Answer::Iids(vec![1])),
                _ => panic!("unexpected payment decision"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(engine.committed().players[0].battle.is_empty());
    }
}
