//! EX4-037 BlackMegaGargomon（ブラックセントガルゴモン） — Green/Black Digimon, Lv.6, DP 13000, play cost 13, Mega, [Machine],
//! Vaccine.
//! Digivolve: Green/Black Lv.5: Cost 5 (§4-24 dual-colour = two single-colour OR lines).
//! Special Digivolution Condition: [Digivolve] 4 from Lv.5 w/[Rapidmon] in name or 2-color w/green.
//! Effect: [End of Your Turn][Once Per Turn] Until the end of your opponent's turn, 2 of your green
//!         and/or black Digimon gain ＜Blocker＞ and ＜Reboot＞.
//!         [All Turns][Once Per Turn] When another Digimon becomes suspended, you may unsuspend this
//!         Digimon.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3485 — the SDC needs a Lv.5 source for BOTH branches ("Lv.5 w/[Rapidmon]" and "2-color Lv.5
//!      w/green").
//!
//! References: Q1728, Q2226.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_037::GRANT_PICK;
use crate::decision::prompt::catalog::ex4_037::UNSUSPEND_GATE;

/// The controller's Digimon whose EFFECTIVE colours include green or black (incl. this one).
fn green_or_black_friendly(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            let cols = ctx.game.effective_colors(ctx.registry, iid);
            cols.contains(&Color::Green) || cols.contains(&Color::Black)
        })
        .collect()
}

fn end_of_your_turn_grant(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let cands = green_or_black_friendly(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let want = 2.min(cands.len()) as u8;
    let picks = ctx.pick_from_iids_prompt(cands, want, 2, &GRANT_PICK)?;
    if picks.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: picks.clone(),
            keyword: Kw::Blocker,
            duration: Duration::UntilNextTurn,
        },
        Op::GrantKeyword {
            targets: picks,
            keyword: Kw::Reboot,
            duration: Duration::UntilNextTurn,
        },
    ]))
}

fn on_another_suspended(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid != me && m.facts.is_digimon) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-037",
    name: "ブラックセントガルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Rapidmon] in name: Cost 4.
        DigivolveReq {
            level: Some(5),
            cost: 4,
            name: Some("ラピッドモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Digivolution Condition] Lv.5 2-color w/green: Cost 4 — the colour half asks the
    // source AS IT STANDS (printed ∪ AddColor), which a `DigivolveReq` cannot.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_pred: Some(|d| d.is_level(5) && source_is_two_colour_with_green(d)),
        cost: 4,
        ..ConditionalDigivolveFrom::CONDITION
    }],
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn][Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】［每回合1次］",
            )),
            text: PromptText::new(
                "[End of Your Turn][Once Per Turn] Until the end of your opponent's turn, 2 of your green and/or black Digimon gain ＜Blocker＞ and ＜Reboot＞.",
                "【自分のターン終了時】[ターンに1回]次の相手のターン終了まで、緑か黒の自分のデジモン2体は≪ブロッカー≫と≪再起動≫を得る。",
                "【我方回合結束時】［每回合1次］在下一個對方回合結束前，我方2隻綠色或黑色數碼寶貝獲得《格擋》和《再起動》。",
                "【我方的回合结束时】［每回合1次］直到下个对方的回合结束为止，我方的2只绿色或黑色数码宝贝获得《阻挡者》和《重启》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】［每回合1次］",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When another Digimon becomes suspended, you may unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]他のデジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］其他數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】［每回合1次］当其它的数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_your_turn_grant(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_another_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [End of Your Turn]: grant 2 green/black Digimon ＜Blocker＞+＜Reboot＞ until opponent's turn ends.
    #[test]
    fn end_of_turn_grants_blocker_reboot() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &RED4]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX4-037"], false)); // green/black (self)
        g.players[0].battle.push(inst(2, &["T-G4"], false)); // green
        g.players[0].battle.push(inst(3, &["T-R4"], false)); // red — NOT a candidate
        let mut e = Engine::new(g, &reg);
        // Pass to end the turn → the [End of Your Turn] fires; pick self + the green Digimon.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Both picked Digimon now have ＜Blocker＞ and ＜Reboot＞ (it's now the opponent's turn).
        assert!(crate::has_keyword(c, &reg, 1, Property::Blocker));
        assert!(crate::has_keyword(c, &reg, 1, Property::Reboot));
        assert!(crate::has_keyword(c, &reg, 2, Property::Blocker));
        assert!(crate::has_keyword(c, &reg, 2, Property::Reboot));
        assert!(
            !crate::has_keyword(c, &reg, 3, Property::Blocker),
            "the red Digimon was not a candidate"
        );
    }

    // [All Turns]: when another Digimon becomes suspended, may unsuspend this (suspended) Digimon.
    #[test]
    fn unsuspends_self_when_another_suspended() {
        // A p0 [Main] option that suspends p0's own iid 2 (a real suspend transition).
        fn suspend2(ctx: &Ctx) -> RunResult {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                iid: ctx.game.test_reference(2),
            }]))
        }
        static SUSP: CardDef = CardDef {
            number: "T-SUSP",
            name: "Suspender",
            card_type: CardType::Option,
            colors: &[Color::Green],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend2(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREEN4, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // BlackMegaGargomon is SUSPENDED; iid 2 is unsuspended (will be suspended by the option).
        g.players[0].battle.push(inst(1, &["EX4-037"], true));
        g.players[0].battle.push(inst(2, &["T-G4"], false));
        g.players[0].hand = vec!["T-SUSP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "BlackMegaGargomon unsuspended itself"
        );
    }

    // ── : "[Digivolve] 4 from Lv.5 … or 2-color w/green" ────────────────────────────────

    static MONO_GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MONO_BLACK5: CardDef = CardDef {
        number: "T-K5",
        name: "Blackfive",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RAPID5: CardDef = CardDef {
        number: "T-RAPID5",
        name: "ラピッドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_BLACK5: CardDef = CardDef {
        number: "T-GK5",
        name: "Greenblackfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED_BLUE5: CardDef = CardDef {
        number: "T-RB5",
        name: "Redbluefive",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_BLACK_RED5: CardDef = CardDef {
        number: "T-GKR5",
        name: "Threecolourfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_BLACK4: CardDef = CardDef {
        number: "T-GK4",
        name: "Greenblackfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_BLACK6: CardDef = CardDef {
        number: "T-GK6",
        name: "Greenblacksix",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // Q1728's shape: PRINTED mono-green, an effect treats it as black too.
    fn also_black(_pctx: &PersistentCtx) -> Vec<Modifier> {
        vec![Modifier::AddColor(Color::Black)]
    }
    static GREEN_ALSO_BLACK5: CardDef = CardDef {
        number: "T-G5K",
        name: "Greenalsoblackfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(also_black),
        }],
        ..CardDef::EMPTY
    };

    /// A real `Action::Digivolve` of EX4-037 from hand onto a field source whose top is `source`
    /// (battle area, or breeding when `in_breeding`). Returns the memory the engine charged — both
    /// special branches cost 4 and the printed lines cost 5, so the number says whether a special
    /// line was taken — or `None` when no line accepts the source (the action is not even legal).
    /// With two distinct costs offered the script takes the cheapest, as a player would.
    fn memory_paid_from(source: &'static CardDef, in_breeding: bool) -> Option<i32> {
        let reg = Registry::new(vec![&CARD, source]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        let src = inst(1, &[source.number], false);
        if in_breeding {
            g.players[0].breeding.push(src);
        } else {
            g.players[0].battle.push(src);
        }
        g.players[0].hand = vec!["EX4-037".into()];
        g.players[0].deck = vec![source.number.into()]; // the §8-1-3 draw
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        if !crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&action)
        {
            return None;
        }
        let preview = crate::action_costs(&g, &reg, std::slice::from_ref(&action))
            .expect("board query settles")
            .first()
            .copied()
            .flatten()
            .expect("a digivolve previews a cost");
        let script: Vec<Answer> = if preview.min < preview.max {
            vec![Answer::Number(0)] // the cheapest of the offered lines
        } else {
            Vec::new()
        };
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, action, &script);
        let c = e.committed();
        let field = if in_breeding {
            &c.players[0].breeding
        } else {
            &c.players[0].battle
        };
        assert!(
            field
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().is_some_and(|t| t == "EX4-037")),
            "the digivolve completed: EX4-037 is the source's new top"
        );
        Some(10 - c.memory)
    }

    // The bug this spec fixes: the 2-color branch used to be a plain "green Lv.5", so a MONO-green
    // source (not named Rapidmon) was sold the cost-4 SDC. Revert to that line and this reads Some(4).
    #[test]
    fn sdc_refuses_a_mono_green_source() {
        assert_eq!(
            memory_paid_from(&MONO_GREEN5, false),
            Some(5),
            "mono-green Lv.5: only the printed green line (5) — the 2-color SDC is not offered"
        );
    }

    #[test]
    fn sdc_accepts_a_two_colour_source_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_BLACK5, false),
            Some(4),
            "green+black Lv.5: the SDC (4) is offered beside the printed lines (5)"
        );
    }

    #[test]
    fn sdc_refuses_two_colours_without_green() {
        assert_eq!(
            memory_paid_from(&RED_BLUE5, false),
            None,
            "red+blue Lv.5: neither the SDC nor a printed line accepts it"
        );
    }

    // Q1728 (BT8-040): a colour an effect added makes the Digimon "treated as having two colors".
    #[test]
    fn sdc_counts_a_colour_an_effect_added() {
        assert_eq!(
            memory_paid_from(&GREEN_ALSO_BLACK5, false),
            Some(4),
            "printed mono-green + AddColor(Black) Lv.5 is a 2-color source with green"
        );
    }

    // "2-color" is exactly two: BT12-090 Q2226 refuses a 3-color Digimon that contains the pair
    // ("No, you can't"), so Q1729's three-colour state is refused here.
    #[test]
    fn sdc_refuses_three_colours_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_BLACK_RED5, false),
            Some(5),
            "green+black+red Lv.5: printed lines only (5), the SDC is not offered"
        );
    }

    // Q3485: a Lv.5 source is required for BOTH branches.
    #[test]
    fn sdc_refuses_the_wrong_level() {
        assert_eq!(memory_paid_from(&GREEN_BLACK4, false), None, "Lv.4");
        assert_eq!(memory_paid_from(&GREEN_BLACK6, false), None, "Lv.6");
    }

    // The printed lines and the [Rapidmon] branch are untouched by the move.
    #[test]
    fn printed_and_rapidmon_lines_unchanged() {
        assert_eq!(
            memory_paid_from(&RAPID5, false),
            Some(4),
            "Lv.5 w/[Rapidmon] in name: 4"
        );
        assert_eq!(
            memory_paid_from(&MONO_BLACK5, false),
            Some(5),
            "mono-black Lv.5: 5"
        );
    }

    // A `[Special Digivolution Condition]` is a condition, not an effect, so the breeding area
    // honours it (§3-4-7-3) — and a breeding source has its printed colours to be counted.
    #[test]
    fn sdc_is_honoured_for_a_breeding_area_source() {
        assert_eq!(
            memory_paid_from(&GREEN_BLACK5, true),
            Some(4),
            "green+black Lv.5 in the breeding area still takes the SDC (4)"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st1_11::CARD.dp, CardNumber::new(12000));
        assert_eq!(crate::cards::card_st1_03::CARD.dp, CardNumber::new(2000));
        // The real attacker suspends, then deletes its real opponent in battle; the source is a bystander.
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 3;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["EX4-037"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-11"], false));
            game.players[0]
                .battle
                .push(self_gate_instance(3, &["ST1-11"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], true));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], true));
            let mut engine = Engine::new(game, &registry);
            for (index, (attacker, target)) in [(2, 9), (3, 10)].into_iter().enumerate() {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker,
                        target: crate::AttackTargetData::Digimon(target),
                    }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real attack pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("EX4-037"));
                        assert!(decision.prompt.inherited_from.is_none());
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            other => panic!("unexpected formal attack choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().turn, 0, "both attacks are in the same turn");
                assert!(
                    !engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == target)
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == attacker && instance.suspended)
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("EX4-037"));
                if index == 0 {
                    assert!(
                        engine.game().players[0]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 3 && !instance.suspended)
                    );
                    assert!(
                        engine.game().players[1]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 10 && instance.suspended)
                    );
                }
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed attack before any idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
