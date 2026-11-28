//! BT23-058 Craniamon（クレニアムモン） — Digimon / Black / Lv.6 / DP 11000 / play 11 / Mega / Vaccine /
//!   [Holy Warrior]/[Royal Knight]/[CS].
//! Digivolve: Black Lv.5: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait:
//!   Cost 3.
//! [Effect]
//!   ＜Reboot＞ ＜Blocker＞
//!   [All Turns] When any of your Digimon or Tamers would leave the battle area by your opponent's
//!     effects, by suspending this Digimon, 1 of those Digimon or Tamers doesn't leave.
//!   [All Turns] [Once Per Turn] When this Digimon suspends, delete all of your opponent's Digimon
//!     with the lowest play cost.
//! [Security] (none)
//! (no official Q&A)
//!
//! References: §15-7-2, §15-8-5-4, §4-13.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_058::SUSPEND_GATE;

/// Box 1 `[All Turns]`: when one of YOUR Digimon/Tamers would leave by the OPPONENT's effect, by
/// suspending this Digimon, that one doesn't leave.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (m.by_player == Some(1 - ctx.controller))
                    && m.facts
                        .as_ref()
                        .is_some_and(|d| d.owner == ctx.controller && (d.is_digimon || d.is_tamer))
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, input| {
            common::prevent_one_leave(ctx, input.captured())
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

/// Box 2 `[All Turns][OPT]`: when THIS Digimon suspends, delete ALL opponent Digimon with the
/// lowest (effective) play cost — every tied minimum, no choice.
fn on_self_suspend_delete_lowest(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me) {
        return Ok(Outcome::Nothing); // "this Digimon" — a broadcast scoped to self
    }
    let opp = 1 - ctx.controller;
    let costs: Vec<(Iid, CardNumber<i32>)> = ctx
        .game
        .battle(opp)
        .filter_map(|i| {
            let def = top_card_def(ctx.game, ctx.registry, i.iid())?;
            // Ruling 56: only a Digimon that HAS a play cost enters the comparison — a
            // cost-less one is outside the play-cost order (Q843), so it can neither be
            // the extreme nor drag it (Q6025 / Q5796).
            let cost = ctx.game.effective_play_cost(ctx.registry, &i.iid());
            def.is_digimon().then_some((i.iid(), cost))
        })
        .collect();
    let min = CardNumber::lowest(costs.iter().map(|(_, c)| *c));
    if !min.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    };
    Ok(Outcome::Sequence(
        Simultaneous::Delete {
            targets: costs
                .into_iter()
                .filter(|(_, c)| *c == min)
                .map(|(iid, _)| iid)
                .collect(),
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-058",
    name: "クレニアムモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Reboot, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon or Tamers would leave the battle area by your opponent's effects, by suspending this Digimon, 1 of those Digimon or Tamers doesn't leave.",
                "【お互いのターン】自分のデジモン/テイマーが相手の効果でバトルエリアを離れるとき、このデジモンをレストさせることで、そのデジモン/テイマー1体は離れない。",
                "【雙方回合】我方數碼寶貝/馴獸師因對方的效果即將離開戰鬥區時，使此數碼寶貝休息，其中1隻數碼寶貝/馴獸師即不會離開。",
                "【双方的回合】当我方数码宝贝/驯兽师因对方的效果将要离开战斗区时，可将此数码宝贝转换为休息状态，并使其中的1只数码宝贝/驯兽师不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, delete all of your opponent's Digimon with the lowest play cost.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、最も登場コストの低い相手のデジモン全てを消滅させる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，消滅對方全數登場消耗值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，消灭对方所有登场费用最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_self_suspend_delete_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_C3A: CardDef = CardDef {
        number: "T-F3A",
        name: "Foethreea",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_C3B: CardDef = CardDef {
        number: "T-F3B",
        name: "Foethreeb",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_C5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Main driver that bounces the fixed iid 2 (an opponent-effect leave of a Tamer).
    static RET2: CardDef = CardDef {
        number: "T-RET2",
        name: "Ret2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        // cost 9 so the DRIVER is never the tied-lowest that box 2 sweeps
        play_cost: CardNumber::new(9),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(2),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A weak friendly Digimon (the in-battle deletion victim — NOT rescuable).
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn opp_turn_game() -> Game {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p0-view axis: p1 acts
        g.next_iid = 50;
        g
    }

    // Box 1 + box 2 chained: the opponent's effect would bounce your Tamer → suspend Craniamon to
    // keep it; the suspend then fires box 2, deleting ALL tied-lowest-cost opponent Digimon.
    #[test]
    fn rescues_tamer_then_deletes_all_lowest_cost() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FOE_C3A, &FOE_C3B, &FOE_C5, &RET2]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-058"], false));
        g.players[0].battle.push(inst(2, &["T-TAM"], false)); // the bounced Tamer
        g.players[1].battle.push(inst(9, &["T-RET2"], false));
        g.players[1].battle.push(inst(10, &["T-F3A"], false)); // cost 3 (tied minimum)
        g.players[1].battle.push(inst(11, &["T-F3B"], false)); // cost 3 (tied minimum)
        g.players[1].battle.push(inst(12, &["T-F5"], false)); // cost 5 — survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Tamer didn't leave"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Craniamon suspended as the cost"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "ALL tied lowest-cost (3) opponent Digimon were deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the cost-5 Digimon survives"
        );
    }

    // "by your opponent's effects" is strict: an in-BATTLE deletion (`by_player == None`) opens no
    // rescue window at all.
    #[test]
    fn battle_deletion_is_not_rescuable() {
        let reg = Registry::new(vec![&CARD, &WEAK, &FOE_C5]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-058"], false));
        g.players[0].battle.push(inst(2, &["T-WEAK"], true)); // attackable (suspended)
        g.players[1].battle.push(inst(10, &["T-F5"], false)); // DP 7000 beats 1000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&SUSPEND_GATE) {
                saw_gate = true;
            }
            // Decline everything (a block offer for the ＜Blocker＞ Craniamon, etc.).
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !saw_gate,
            "a battle deletion is not 'by your opponent's effects'"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the weak Digimon died in battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Craniamon never paid the cost"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no box-2 deletion fired"
        );
    }

    // §15-7-2 payability: an already-suspended Craniamon can't offer the rescue.
    #[test]
    fn suspended_craniamon_cannot_pay() {
        let reg = Registry::new(vec![&CARD, &TAMER, &RET2]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-058"], true)); // already suspended
        g.players[0].battle.push(inst(2, &["T-TAM"], false));
        g.players[1].battle.push(inst(9, &["T-RET2"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 9 });
        assert_eq!(r, StepResult::Idle, "unpayable cost → no gate");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Tamer was bounced"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TAM"),
            "into its owner's hand"
        );
    }
}
