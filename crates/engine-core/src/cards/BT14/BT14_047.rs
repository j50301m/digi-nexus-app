//! BT14-047 Dokugumon（ドクグモン） — Digimon / Green / Lv.4 / DP 5000 / play 5 / digivolve Green 2 from Lv.3
//!   / Champion / Virus
//! Traits: Insectoid
//! [Effect]
//!   [On Play][When Digivolving] Suspend 1 of your opponent's Digimon. During your opponent's next
//!     unsuspend phase, all of your opponent's Digimon with 5000 DP or less don't unsuspend.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2416 — the SET targeted is "all of your opponent's Digimon", but the 5000-DP gate is
//!   RE-EVALUATED at the unsuspend phase: a Digimon at 6000+ on activation that is later reduced to
//!   ≤5000 does NOT unsuspend, and one at ≤5000 on activation that is later raised to 6000+ DOES
//!   unsuspend.
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_047::SUSPEND_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| mark_opponents(ctx),
        ));
    }
    mark_opponents(ctx)
}

fn mark_opponents(ctx: &Ctx) -> RunResult {
    // §15-11-2-2/3, Q2416: the whole-field condition is judged at the named phase.
    Ok(Outcome::Sequence(vec![Op::SetNextUnsuspendPhaseLock {
        player: 1 - ctx.controller,
        digimon_only: true,
        max_dp: Some(5000),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-047",
    name: "ドクグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Suspend 1 of your opponent's Digimon. During your opponent's next unsuspend phase, all of your opponent's Digimon with 5000 DP or less don't unsuspend.",
            "【登場時】【進化時】相手のデジモン1体をレストさせる。次の相手のアクティブフェイズではDP5000以下の相手のデジモン全てはアクティブにならない。",
            "【登場時】【進化時】使對方1隻數碼寶貝休息。在對方下一個活動階段，對方全體DP值5000以下的數碼寶貝無法為活動狀態。",
            "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。在下个对方的激活阶段中，对方所有DP不高于5000的数码宝贝无法转换为活跃状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn has_dp_marker(inst: &Instance) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::SkipUnsuspendIfDpAtMost(5000)))
    }

    // Q2416: the phase restriction re-evaluates each Digimon's current DP.
    #[test]
    fn on_play_suspends_one_and_marks_all_opponents() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT14-047".into()];
        g.players[1].battle.push(inst(10, &["T-SML"], false)); // 5000
        g.players[1].battle.push(inst(11, &["T-BIG"], false)); // 7000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])), // suspend the 7000
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "chosen target suspended"
        );
        let mut phase = c.clone();
        phase.turn = 1;
        phase.turn_count += 1;
        phase.phase = Phase::Unsuspend;
        assert!(crate::state::restriction_active(
            &phase,
            &reg,
            10,
            Restriction::Unsuspend
        ));
        assert!(!crate::state::restriction_active(
            &phase,
            &reg,
            11,
            Restriction::Unsuspend
        ));
        phase.players[1]
            .battle
            .iter_mut()
            .find(|i| i.iid == 11)
            .unwrap()
            .buffs_mut()
            .push(Buff::rule(
                BuffKind::Dp(-2000),
                crate::DurationData::Permanent,
            ));
        assert!(
            crate::state::restriction_active(&phase, &reg, 11, Restriction::Unsuspend),
            "a later DP decrease brings the other Digimon into scope"
        );
    }

    static SRC3G: CardDef = CardDef {
        number: "T-S3G",
        name: "Src3gmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effects[1] [When Digivolving]: digivolving into Dokugumon shares the same body.
    #[test]
    fn when_digivolving_suspends_and_marks_all_opponents() {
        let reg = Registry::new(vec![&CARD, &SRC3G, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3G"], false));
        g.players[0].hand = vec!["BT14-047".into()];
        g.players[0].deck = vec!["T-S3G".into()];
        g.players[1].battle.push(inst(10, &["T-SML"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(foe.suspended, "suspended via the [When Digivolving] box");
        let mut phase = c.clone();
        phase.turn = 1;
        phase.turn_count += 1;
        phase.phase = Phase::Unsuspend;
        assert!(
            crate::state::restriction_active(&phase, &reg, 10, Restriction::Unsuspend),
            "the evolution box establishes its phase restriction"
        );
    }

    // G6 unsuspend phase: a marked ≤5000 Digimon stays suspended (marker consumed); a marked >5000
    // one UNSUSPENDS (Q2416 DP gate re-evaluated at the phase). Both markers are consumed either way.
    #[test]
    fn unsuspend_phase_skips_only_low_dp() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn → p1's unsuspend phase runs
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.next_iid = 30;
        // Both suspended + carrying the DP-conditioned marker (max_dp 5000).
        let mut low = inst(10, &["T-SML"], true); // 5000 DP
        low.buffs_mut().push(Buff::rule(
            BuffKind::SkipUnsuspendIfDpAtMost(5000),
            crate::DurationData::Permanent,
        ));
        let mut high = inst(11, &["T-BIG"], true); // 7000 DP
        high.buffs_mut().push(Buff::rule(
            BuffKind::SkipUnsuspendIfDpAtMost(5000),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(low);
        g.players[1].battle.push(high);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let lo = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        let hi = c.players[1].battle.iter().find(|i| i.iid == 11).unwrap();
        assert!(lo.suspended, "5000 DP ≤ cap → stayed suspended (skipped)");
        assert!(
            !hi.suspended,
            "7000 DP > cap → unsuspended (Q2416 re-evaluated at the phase)"
        );
        assert!(
            !has_dp_marker(lo) && !has_dp_marker(hi),
            "both one-shot markers consumed this phase"
        );
    }

    // G6 re-evaluation edge: a 5000-base Digimon BUFFED above 5000 by the phase UNSUSPENDS (judged on
    // phase-time DP, not the activation-time ≤5000). Revert-relevant: an activation snapshot would skip it.
    #[test]
    fn unsuspend_phase_uses_phase_time_dp() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.next_iid = 30;
        let mut raised = inst(10, &["T-SML"], true); // base 5000…
        raised.buffs_mut().push(Buff::rule(
            BuffKind::SkipUnsuspendIfDpAtMost(5000),
            crate::DurationData::Permanent,
        ));
        raised.buffs_mut().push(Buff::rule(
            BuffKind::Dp(3000),
            crate::DurationData::Permanent,
        )); // …now 8000 at the phase
        g.players[1].battle.push(raised);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "phase-time DP 8000 > 5000 → unsuspends (Q2416: re-evaluated, not activation-snapshotted)"
        );
    }

    #[test]
    fn whole_phase_dp_condition_covers_later_board_arrivals() {
        let registry = crate::card_registry();
        for seat in [0, 1] {
            let mut game = crate::cards::common::choice_obligation_game(10, 100);
            for p in &mut game.players {
                p.deck = vec!["ST1-03".into(); 12];
            }
            game.players[0].hand.push("BT14-047".into());
            let mut engine = Engine::new(
                crate::cards::common::choice_obligation_seat(game, seat),
                &registry,
            );
            crate::cards::common::act_scripted(
                &mut engine,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
                &[],
            );
            // Explicit later-board fixture after the real effect resolved; not a claimed card-entry action.
            let mut later = engine.committed().clone();
            later.players[1 - seat].battle = vec![
                Instance::new(10, vec!["ST1-03".into()]).with_suspended(true),
                Instance::new(11, vec!["BT3-054".into()]).with_suspended(true),
                Instance::new(12, vec!["ST1-12".into()]).with_suspended(true),
            ];
            let mut engine = Engine::new(later, &registry);
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            let battle = &engine.game().players[1 - seat].battle;
            assert!(
                battle.iter().find(|i| i.iid == 10).unwrap().suspended,
                "later Digimon with <=5000 DP is restricted"
            );
            assert!(
                !battle.iter().find(|i| i.iid == 11).unwrap().suspended,
                "current DP above5000 is outside the restriction"
            );
            assert!(
                !battle.iter().find(|i| i.iid == 12).unwrap().suspended,
                "a Tamer is outside this Digimon restriction"
            );
        }
    }

    #[test]
    fn resting_selection_does_not_force_suspending_an_active_alternative() {
        use crate::card_deadline_test_support::{act, answer, mixed_suspension_game};
        let registry = crate::card_registry();
        for owner in 0..2 {
            let mut game = mixed_suspension_game(owner);
            game.players[1 - owner].battle[1] =
                crate::card_deadline_test_support::instance(11, &["ST1-03"]);
            game.players[owner].hand = vec![CARD.number.into()];

            let mut engine = Engine::new(game, &registry);
            let mut result = act(
                &mut engine,
                &registry,
                Action::PlayFromHand {
                    player: owner,
                    idx: 0,
                },
            );
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(&*SUSPEND_PICK)
            );
            result = answer(&mut engine, &registry, Answer::Iids(vec![10]));

            assert_eq!(
                result,
                StepResult::Idle,
                "unexpected remaining decision: {:?}",
                engine.decision()
            );
            let active = engine.committed().players[1 - owner]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap();
            assert!(
                !active.suspended,
                "a legal resting target must not force a different active target"
            );
            assert!(
                engine.events().iter().all(|event| !matches!(
                    event,
                    crate::ClientEvent::SuspendChanged {
                        suspended: true,
                        ..
                    }
                )),
                "choosing an already-resting target creates no new suspension"
            );
            assert_eq!(act(&mut engine, &registry, Action::Pass), StepResult::Idle);
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "the independent next-phase restriction survives a suspension no-op"
            );
        }
    }
}
