//! BT13-057 Rosemon（ロゼモン） — Green Digimon / Lv.6 / DP 11000 / play 11 / digivolve Green Lv.5 cost 3.
//! Traits: Fairy · Form Mega · Attribute Data.
//! [Effect] [When Digivolving] By suspending 1 of your opponent's Digimon or Tamers, unsuspend this
//!   Digimon. [All Turns][Once Per Turn] When an opponent's Digimon or Tamer becomes suspended,
//!   suspend 1 of your opponent's Digimon or Tamers.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2302 — the [When Digivolving] suspend cost can be paid even when this Digimon was already
//!   unsuspended (the "unsuspend this Digimon" benefit is then a no-op but the suspend still happens).
//!
//! - `[When Digivolving]` (§15-7-2 cost-then-benefit): cost = suspend 1 opponent Digimon OR Tamer;
//!   benefit = unsuspend this Digimon. §15-7-4 makes paying that cost the player's choice, so a
//!   labeled yes/no gate opens the run. The cost suspend op runs first, then the unsuspend-self.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_057::COST_GATE;
use crate::decision::prompt::catalog::bt13_057::COST_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt13_057::REACT_SUSPEND_PICK;

/// Opponent Digimon OR Tamer field instances (a `card_type: None` opponent filter — §N4 includes
/// Tamers).
fn opp_digimon_or_tamer() -> Filter {
    Filter::opponent_digimon().digimon_or_tamer()
}

/// `[When Digivolving]`: by suspending 1 opp Digimon/Tamer, unsuspend this Digimon (Q2302).
const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            let Some(_me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7-4: paying is the player's choice, so the gate is the run's first question. With
            // nothing to suspend the cost cannot be paid; not asking then is a shortcut (declaring would
            // buy nothing), not a rule.
            if ctx.all_digimons(opp_digimon_or_tamer()).is_empty() {
                return Vec::new();
            }
            ctx.all_digimons(opp_digimon_or_tamer())
        },
        prompt: &COST_SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

/// `[All Turns][Once Per Turn]`: when an OPPONENT's Digimon/Tamer becomes suspended, suspend 1
/// opponent Digimon/Tamer.
fn on_opponent_suspended(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && (m.facts.is_digimon || m.facts.is_tamer))
    {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(opp_digimon_or_tamer(), false, &REACT_SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-057",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] By suspending 1 of your opponent's Digimon or Tamers, unsuspend this Digimon.",
                "【進化時】相手のデジモンかテイマー1体をレストさせることで、このデジモンをアクティブにする。",
                "【進化時】使對方1隻數碼寶貝或馴獸師休息，並將此數碼寶貝置為活動狀態。",
                "【进化时】可将对方的1只数码宝贝或1张驯兽师转换为休息状态，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent’s Digimon or Tamer becomes suspended, suspend 1 of your opponent’s Digimon or Tamers.",
                "【お互いのターン】[ターンに1回]相手のデジモンかテイマーがレストしたとき、相手のデジモンかテイマー1体をレストさせる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝或馴獸師休息時，使對方1隻數碼寶貝或馴獸師休息。",
                "【双方的回合】[每回合1次]当对方的数码宝贝或驯兽师转换为休息状态时，将对方的1只数码宝贝或1张驯兽师转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "ライラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_T: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Main] that suspends an OPPONENT Digimon (drives the broadcast from p1's side via p0).
    static OPP_SUSPENDER: CardDef = CardDef {
        number: "T-OSUS",
        name: "OppSusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // suspend an opponent (p1) Digimon to fire the WhenSuspended broadcast.
                    let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: suspend an opponent Tamer (cost), unsuspend this Rosemon.
    #[test]
    fn when_digivolving_suspends_opp_tamer_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP_T]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // a suspended Rosemon source (iid 1) to digivolve onto.
        g.players[0].battle.push(inst(1, &["T-L5"], true));
        g.players[0].hand = vec!["BT13-057".into()];
        g.players[1].battle.push(inst(9, &["T-OPPT"], false)); // opponent Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "opp Tamer suspended"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Rosemon unsuspended"
        );
    }

    // §15-7-4: declining the gate suspends nothing and leaves this Rosemon suspended.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP_T]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"], true)); // suspended source
        g.players[0].hand = vec!["BT13-057".into()];
        g.players[1].battle.push(inst(9, &["T-OPPT"], false)); // a payable cost
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| !i.suspended),
            "the opponent Tamer was not suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Rosemon stayed suspended (no unsuspend was bought)"
        );
    }

    // [All Turns][OPT]: when an opponent Digimon becomes suspended, suspend 1 opponent Digimon.
    #[test]
    fn reacts_to_opponent_suspend_by_suspending_opponent() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP_D, &OPP_SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Rosemon carrying the reactor must be the TOP of its stack (its [All Turns] reactor is an
        // `ActiveAt::Top` printed box) — its under-card sits beneath it.
        g.players[0]
            .battle
            .push(inst(1, &["T-L5", "BT13-057"], false));
        g.players[0].battle.push(inst(2, &["T-OSUS"], false)); // p0's suspender (suspends an opp Digimon)
        g.players[1].battle.push(inst(9, &["T-OPPD"], false)); // opp Digimon (the one suspended)
        g.players[1].battle.push(inst(10, &["T-OPPD"], false)); // another opp Digimon (reactor target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        // The suspender pick (opp Digimon, options [9, 10]) comes first → pick 9; the reactor pick
        // (same options — suspending an already-suspended target is a legal no-op) comes second →
        // pick the SECOND opponent (10). A simple "first ChooseDigimon = 9, then 10" sequencer (the
        // option sets alone can't tell the two picks apart).
        let mut suspended_first = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let opts: Vec<crate::Iid> = e
                .decision()
                .and_then(|d| match d.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } => Some(options.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            // first the suspender picks iid 9; then the reactor picks an opp Digimon (10).
            r = if !suspended_first && opts.contains(&9) {
                suspended_first = true;
                e.answer_choice(Answer::Iids(vec![9]))
            } else if opts.contains(&10) {
                e.answer_choice(Answer::Iids(vec![10]))
            } else if !opts.is_empty() {
                e.answer_choice(Answer::Iids(opts.into_iter().take(1).collect()))
            } else {
                e.answer_choice(Answer::Bool(true))
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "the initially suspended one"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "reactor suspended a 2nd opp Digimon"
        );
    }
}
