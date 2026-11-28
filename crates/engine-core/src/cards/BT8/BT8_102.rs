//! BT8-102 Samādhi Śānti（サマディ・シャンティ） — Green Option, play cost 1.
//! Effect: [Main] You may suspend 1 of your Digimon to suspend 1 of your opponent's Digimon or
//!         Tamers. Your opponent's cards suspended with this effect can't unsuspend until the end of
//!         their next turn.
//! Inherited: (none)
//! Security: [Security] Suspend 1 of your opponent's Digimon or Tamers.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q1782, §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_102::OPP_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt8_102::SEC_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt8_102::SELF_SUSPEND_GATE;
use crate::decision::prompt::catalog::bt8_102::SELF_SUSPEND_PICK;

/// The opponent's battle-area instances that are Digimon OR Tamers (the "Digimon or Tamers" pool).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    let mut pool = Vec::new();
    {
        for inst in ctx.game.battle(opp) {
            let ok = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer());
            if ok {
                pool.push(inst.iid());
            }
        }
    }
    pool
}

const MAIN_SAMADHI_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SELF_SUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            // "You may suspend 1 of your Digimon" — an optional cost. No unsuspended Digimon of yours → the
            // cost is unpayable, so the whole clause is skipped (no gate offered).
            let own = ctx.all_digimons(Filter::your_digimon().suspended(false));
            if own.is_empty() {
                return Vec::new();
            }
            own
        },
        prompt: &SELF_SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        // "suspend 1 of your opponent's Digimon or Tamers" + the no-unsuspend rider
        // (Q1782: it applies to the card THIS effect suspended).
        let pool = opponent_digimon_or_tamer(ctx);
        let Some(target) = ctx
            .pick_from_iids_prompt(pool, 1, 1, &OPP_SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::Suspend {
                iid: target.clone(),
            }],
            move |_ctx, applied| {
                if applied.took_effect(0) {
                    Ok(Outcome::Sequence(vec![Op::Restrict {
                        iid: target,
                        restriction: Restriction::Unsuspend,
                        duration: Duration::UntilEndOfOpponentsNextTurn,
                    }]))
                } else {
                    Ok(Outcome::Nothing)
                }
            },
        ))
    }),
});

fn security_suspend(ctx: &Ctx) -> RunResult {
    let pool = opponent_digimon_or_tamer(ctx);
    let Some(target) = ctx
        .pick_from_iids_prompt(pool, 1, 1, &SEC_SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-102",
    name: "サマディ・シャンティ",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 1 of your opponent's Digimon or Tamers.",
                "【セキュリティ】相手のデジモンかテイマー1体をレストさせる。",
                "【安全區】使對方1隻數碼寶貝或馴獸師休息。",
                "【安防】将对方的1只数码宝贝或驯兽师转换为休息状态。",
            ),
        },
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
                "[Main] You may suspend 1 of your Digimon to suspend 1 of your opponent's Digimon or Tamers. Your opponent's cards suspended with this effect can't unsuspend until the end of their next turn.",
                "【メイン】自分のデジモン1体をレストさせることで、相手のデジモンかテイマー1体をレストさせる。次の相手のターン終了時まで、この効果でレストした相手のカードはアクティブにならない。",
                "【主要】使我方1隻數碼寶貝休息，並使對方1隻數碼寶貝或馴獸師休息。在下一個對方回合結束前，對方因此效果而休息的卡片無法置為活動狀態。",
                "【主要】可将我方的1只数码宝贝转换为休息状态，并将对方的1只数码宝贝或驯兽师转换为休息状态。直到下个对方的回合结束时为止，对方因此效果而转换为休息状态的卡牌无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_SAMADHI_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GRN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Oppmaster",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: pay the self-suspend cost (yes), then suspend an opponent TAMER + skip its next
    // unsuspend (Q1782 — the rider lands on the card this effect suspended).
    #[test]
    fn main_suspends_self_then_opponent_tamer_with_no_unsuspend() {
        for already_suspended in [false, true] {
            let reg = Registry::new(vec![&CARD, &GRN, &TAMER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 5;
            g.players[0].battle.push(inst(1, "T-GRN")); // your Digimon (the cost)
            g.players[0].hand = vec!["BT8-102".into()];
            g.players[1]
                .battle
                .push(inst(10, "T-TAM").with_suspended(already_suspended)); // opponent Tamer (the target)
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            while r == StepResult::AwaitDecision {
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    } // pay the cost
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                        e.answer_choice(Answer::Iids(vec![1])) // suspend own Digimon
                    }
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                        e.answer_choice(Answer::Iids(vec![10])) // suspend opponent Tamer
                    }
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
                    .map(|i| i.suspended)
                    .unwrap_or(false),
                "own Digimon suspended (cost)"
            );
            let t = c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("the Tamer instance");
            assert!(t.suspended, "opponent Tamer suspended");
            // The no-unsuspend rider is an unsuspend restriction on that target until their next turn ends.
            assert_eq!(
                t.buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
                !already_suspended,
                "the suspended Tamer carries SkipUnsuspend (Q1782)"
            );
        }
    }

    // [Main]: declining the gate (or no payable cost) skips the whole clause — no opponent suspend.
    #[test]
    fn main_decline_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &GRN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-GRN"));
        g.players[0].hand = vec!["BT8-102".into()];
        g.players[1].battle.push(inst(10, "T-OPP"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                r = e.answer_choice(Answer::Optional(None));
                continue;
            }
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.suspended),
            "no own suspend"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.suspended),
            "no opponent suspend"
        );
    }

    // [Security]: suspend 1 opponent Digimon-or-Tamer (here a Digimon), with NO no-unsuspend rider.
    #[test]
    fn security_suspends_one_opponent_no_rider() {
        let reg = Registry::new(vec![&CARD, &GRN, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-GRN")); // p1 attacker
        g.players[0].security = vec!["BT8-102".into()];
        g.players[1].battle.push(inst(10, "T-OPP"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let t = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("suspended");
        assert!(t.suspended, "[Security] suspended the opponent Digimon");
        assert!(
            !t.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "the [Security] suspend carries NO no-unsuspend rider"
        );
    }
}
