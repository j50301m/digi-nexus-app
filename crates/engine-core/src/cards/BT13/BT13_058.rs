//! BT13-058 Leopardmon: Leopard Mode（ドゥフトモン：レオパルドモード） — Green Digimon / Lv.6 / DP 12000 / play 12 /
//!   digivolve Green Lv.5 cost 4.
//! Traits: Holy Warrior · Royal Knight · Form Mega · Attribute Data.
//! [Special Digivolution Condition] [Digivolve] 1 from [Leopardmon]
//! [Effect] [When Digivolving] Suspend 1 of your opponent's Digimon. Until the end of your opponent's
//!   turn, 1 of your opponent's Digimon doesn't unsuspend. [When Attacking] By suspending 1 of your
//!   other Digimon, unsuspend this Digimon. [End of Your Turn] Trash the top card of this Digimon and
//!   unsuspend all of your Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2303 — the [End of Your Turn] effect is MANDATORY ("Yes, you must activate it").
//!
//! - `[When Attacking]` (§15-7-2): by suspending 1 of your OTHER Digimon (cost), unsuspend this
//!   Digimon. Unpayable (no other Digimon) ⇒ no-op; §15-7-4 makes paying it the player's choice, so
//!   a labeled yes/no gate opens the run.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_058::COST_GATE;
use crate::decision::prompt::catalog::bt13_058::COST_SUSPEND_OTHER_PICK;
use crate::decision::prompt::catalog::bt13_058::LOCK_PICK;
use crate::decision::prompt::catalog::bt13_058::SUSPEND_PICK;

/// `[When Digivolving]`: suspend 1 opp Digimon, then 1 opp Digimon doesn't unsuspend next phase.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| lock_opponent(ctx),
        ));
    }
    lock_opponent(ctx)
}

fn lock_opponent(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: Duration::UntilEndOfOpponentsNextTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[When Attacking]` (§15-7-2): by suspending 1 of your OTHER Digimon, unsuspend this Digimon.
const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7-4: paying the cost is the player's choice, so the gate is the run's first question;
            // No other Digimon: the cost cannot be paid. Not asking then is a shortcut (§15-7-4 lets the
            // player declare it anyway, buying nothing), not a rule.
            let cost_cands = Filter::your_digimon().exclude(Some(me));
            if ctx.all_digimons(cost_cands.clone()).is_empty() {
                return Vec::new();
            }
            ctx.all_digimons(cost_cands)
        },
        prompt: &COST_SUSPEND_OTHER_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

/// `[End of Your Turn]` (Q2303 mandatory): trash the top card of this Digimon, unsuspend all yours.
fn end_of_turn(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopOfStack { iid: me }],
        |ctx, _| {
            let ops = Simultaneous::Unsuspend {
                targets: ctx.all_digimons(Filter::your_digimon()),
            }
            .into_ops();
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-058",
    name: "ドゥフトモン：レオパルドモード",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [Leopardmon]
        DigivolveReq {
            cost: 1,
            name_exact: Some("ドゥフトモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend 1 of your opponent's Digimon. Until the end of your opponent's turn, 1 of your opponent's Digimon doesn't unsuspend.",
                "【進化時】相手のデジモン1体をレストさせる。次の相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【進化時】使對方1隻數碼寶貝休息。在下一個對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【进化时】将对方的1只数码宝贝转换为休息状态。直到下个对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By suspending 1 of your other Digimon, unsuspend this Digimon.",
                "【アタック時】他の自分のデジモン1体をレストさせることで、このデジモンをアクティブにする。",
                "【攻擊時】使我方1隻其他的數碼寶貝休息，並將此數碼寶貝置為活動狀態。",
                "【攻击时】可将我方的另1只数码宝贝转换为休息状态，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] Trash the top card of this Digimon and unsuspend all of your Digimon.",
                "【自分のターン終了時】このデジモンに重ねられているカードを上から1枚破棄し、自分のデジモン全てをアクティブにする。",
                "【我方回合結束時】從上面廢除1張疊放在此數碼寶貝的卡片，我方數碼寶貝全體置為活動狀態。",
                "【我方的回合结束时】丢弃重叠在此数码宝贝最上方的1张卡牌，并将我方的所有数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LEOPARD: CardDef = CardDef {
        number: "T-LEO",
        name: "ドゥフトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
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
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: suspend opp Digimon 9, then lock opp Digimon 10 from unsuspending.
    #[test]
    fn when_digivolving_suspends_and_locks() {
        let reg = Registry::new(vec![&CARD, &LEOPARD, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LEO"], false)); // Leopardmon source
        g.players[0].hand = vec!["BT13-058".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"], false));
        g.players[1].battle.push(inst(10, &["T-OPPD"], false));
        let mut e = Engine::new(g, &reg);
        let mut first = true;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    if first {
                        first = false;
                        e.answer_choice(Answer::Iids(vec![9]))
                    } else {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 9)
                                .unwrap()
                                .suspended
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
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
            "opp 9 suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "opp 10 locked from unsuspending"
        );
    }

    // [When Attacking]: suspend an ally (cost), unsuspend this Leopardmon:LM.
    #[test]
    fn when_attacking_suspends_ally_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &LEOPARD, &ALLY, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // BT13-058 carrying the [When Attacking] reactor (an `ActiveAt::Top` box) must be the TOP of
        // its stack — Leopardmon sits beneath it as the digivolution source.
        let mut me = inst(1, &["T-LEO", "BT13-058"], true); // suspended attacker
        me.suspended = true;
        g.players[0].battle.push(me);
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // an ally to suspend as cost
        let mut opp = inst(9, &["T-OPPD"], true);
        opp.suspended = true; // a legal attack target
        g.players[1].battle.push(opp);
        // An unsuspended attacker is needed to declare — make iid 1 unsuspended for the attack,
        // the effect then unsuspends it again after suspending the ally. Re-set:
        g.players[0].battle[0].suspended = false;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "ally suspended as cost"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Leopardmon:LM unsuspended"
        );
    }

    // §15-7-4: declining the gate suspends no ally and leaves the attacker suspended.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LEOPARD, &ALLY, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-LEO", "BT13-058"], false));
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // a payable cost
        g.players[1].battle.push(inst(9, &["T-OPPD"], true)); // a legal (suspended) target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "no ally was suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the attacker stayed suspended (no unsuspend was bought)"
        );
    }

    // [End of Your Turn]: trash the top card of this Digimon and unsuspend all yours.
    #[test]
    fn end_of_turn_trashes_top_and_unsuspends_all() {
        let reg = Registry::new(vec![&CARD, &LEOPARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        // a Leopardmon:LM with [Leopardmon] beneath, suspended; an ally suspended too.
        g.players[0]
            .battle
            .push(inst(1, &["T-LEO", "BT13-058"], true));
        g.players[0].battle.push(inst(2, &["T-ALLY"], true));
        g.players[0].deck = vec!["T-ALLY".into(), "T-ALLY".into()];
        g.players[1].deck = vec!["T-ALLY".into(), "T-ALLY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // end p0's turn → [End of Your Turn] fires
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on board");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-LEO"),
            "top trashed → de-formed to Leopardmon"
        );
        assert!(!me.suspended, "self unsuspended");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "ally unsuspended"
        );
    }
}
