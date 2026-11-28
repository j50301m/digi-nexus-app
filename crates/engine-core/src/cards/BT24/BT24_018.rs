//! BT24-018 Styracomon（スティラコモン） — Digimon / Red / Lv.7 / DP 14000 / play 14 / Mega / Data /
//!   [Dragonkin]/[LIBERATOR].
//! Digivolve: Red Lv.6: Cost 4.
//! [Special Digivolution Condition] [Digivolve] While you have [Owen Dreadnought], [Lamiamon]:
//!   Cost 6.
//! [Effect]
//!   ＜Progress＞ ＜Piercing＞ ＜Blocker＞ ＜Armor Purge＞
//!   [When Digivolving] You may trash any 1 of your opponent's security cards. Then, this
//!   Digimon may unsuspend.
//!   [All Turns] [Once Per Turn] When your opponent's security stack is removed from, you may
//!   delete 1 of their Digimon.
//!   [All Turns] [Once Per Turn] When any of your [Reptile] or [Dragonkin] trait Digimon would
//!   leave the battle area, by deleting 1 of your opponent's lowest DP Digimon, they don't leave.
//! [Inherited] (none)
//! [Security] (none)
//! Q5596: choose any security position; Q5599: failed deletion cost does not prevent leaving.
//! Q5597: Security effects precede removal triggers. Q5598: simultaneous-leave scope is shared.
//! Q5600: Armor Purge and the leave effect may both be used; battle leaves qualify.

use crate::card_query::catalog::bt24_018 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_018::DELETE_GATE;
use crate::decision::prompt::catalog::bt24_018::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_018::LEAVE_COST_PICK;
use crate::decision::prompt::catalog::bt24_018::LEAVE_GATE;
use crate::decision::prompt::catalog::bt24_018::TRASH_SEC_POS;
use crate::decision::prompt::catalog::bt24_018::UNSUSPEND_GATE;

/// "While you have [Owen Dreadnought]" — a battle-area card named exactly that (alias-aware).
fn has_owen_dreadnought(pctx: &PersistentCtx) -> bool {
    common::controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.matches_name(&query::PRINTED_1)
    })
}

/// `[When Digivolving]`: you may trash ANY 1 of the opponent's security cards (Q5596), then this
/// Digimon may unsuspend (an independent sequential optional).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    let sec_len = ctx.game.security_len(opp);
    if sec_len > 0 {
        let positions: Vec<PromptRef> = (1..=sec_len).map(PromptRef::position).collect();
        if let Some(choice) =
            ctx.pick_optional_mode_prompt(&positions.iter().collect::<Vec<_>>(), &TRASH_SEC_POS)?
        {
            ops.push(Op::TrashThisSecurityCardAt {
                player: opp,
                index: sec_len - choice - 1,
            });
        }
    }
    let next = move |ctx: &Ctx| -> RunResult {
        let mut ops = Vec::new();
        if let Some(me) = ctx.self_iid.clone()
            && ctx.pick_yesno_prompt(&UNSUSPEND_GATE)?
        {
            ops.push(Op::Unsuspend { iid: me });
        }
        Ok(Outcome::Sequence(ops))
    };
    if ops.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
    }
}

/// 2nd `[All Turns][OPT]` (`When::WhenSecurityRemoved`): the OPPONENT's security removed → you
/// may delete 1 of their Digimon.
fn on_opp_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    let targets = ctx.all_digimons(Filter::opponent_digimon());
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// 3rd `[All Turns][OPT]` (`When::WouldLeaveBoard`): when any of your [Reptile]/[Dragonkin]
/// Digimon (self included) would leave — ANY cause, battle included (Q5600) — by deleting 1 of
/// the opponent's lowest-DP Digimon, it doesn't leave.
fn prevented_targets(ctx: &Ctx) -> Vec<Iid> {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return vec![];
    };
    let targets: Vec<Iid> = members
        .iter()
        .filter(|m| {
            (true)
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && (d.is_digimon
                            && (d.matches_trait(&query::TRAIT_EXACT_REPTILE)
                                || d.matches_trait(&query::TRAIT_EXACT_2)))
                })
        })
        .map(|m| m.iid.clone())
        .collect();
    targets
}
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let targets = prevented_targets(ctx);
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            candidates: |ctx| {
                let opps = ctx.all_digimons(Filter::opponent_digimon());
                let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
                if !min_dp.exists() {
                    return vec![];
                }
                opps.into_iter()
                    .filter(|iid| ctx.dp(iid) == min_dp)
                    .collect()
            },
            may_decline: false,
            read: None,
            prompt: &LEAVE_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT24-018",
    name: "スティラコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(6),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("ラミアモン"),
        from_name_contains: None,
        from_pred: None,
        cost: 6,
        condition: has_owen_dreadnought,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::LIBERATOR],
    properties: &[
        Property::Progress,
        Property::Piercing,
        Property::Blocker,
        Property::ArmorPurge,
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
                "[When Digivolving] You may trash any 1 of your opponent's security cards. Then, this Digimon may unsuspend.",
                "【進化時】相手のセキュリティを選んで1枚破棄できる。その後、このデジモンをアクティブにできる。",
                "【進化時】可以選擇並廢除1張對方的安全區卡片。之後，此數碼寶貝可置為活動狀態。",
                "【进化时】可以选择并丢弃对方的1张安防卡牌。此后，可以将此数码宝贝转换为活跃状态。",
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
                "[All Turns] [Once Per Turn] When your opponent's security stack is removed from, you may delete 1 of their Digimon.",
                "【お互いのターン】[ターンに1回]相手のセキュリティが減ったとき、相手のデジモン1体を消滅できる。",
                "【雙方回合】［每回合1次］對方安全區卡片減少時，可以消滅對方1隻數碼寶貝。",
                "【双方的回合】[每回合1次]当对方的安防卡牌减少时，可以消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Reptile] or [Dragonkin] trait Digimon would leave the battle area, by deleting 1 of your opponent's lowest DP Digimon, they don't leave.",
                "【お互いのターン】[ターンに1回]特徴に「爬虫類型」/「竜人型」を持つ自分のデジモンがバトルエリアを離れるとき、最もDPの低い相手のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］我方擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝即將離開戰鬥區時，消滅對方1隻DP值最低的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“爬虫类型”/“龙人型”特征的数码宝贝将要离开战斗区时，可消灭对方1只DP最低的数码宝贝，并使其不会离开。",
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
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opp_security_removed(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LAMIA: CardDef = CardDef {
        number: "T-LAM",
        name: "ラミアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static OWEN: CardDef = CardDef {
        number: "T-OWEN",
        name: "オーウェン・ドレッドノート",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static A: CardDef = CardDef {
        number: "T-A",
        name: "Amon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static B: CardDef = CardDef {
        number: "T-B",
        name: "Bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static C: CardDef = CardDef {
        number: "T-C",
        name: "Cmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] driver BOUNCING the fixed iid 1 by effect — a non-deletion leave, so the
    // printed ＜Armor Purge＞ (a would-be-DELETED keyword) never raises a competing YesNo and the
    // only gate in the test is the 3rd box's leave prevent.
    static BOUNCER1: CardDef = CardDef {
        number: "T-BOUNCER1",
        name: "Bounce1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The [Owen Dreadnought]-gated [Lamiamon] cost-6 line: available WITH Owen on board.
    #[test]
    fn conditional_line_digivolves_from_lamiamon_with_owen() {
        let reg = Registry::new(vec![&CARD, &LAMIA, &OWEN, &A]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LAM"], false));
        g.players[0].battle.push(inst(2, &["T-OWEN"], false));
        g.players[0].hand = vec!["BT24-018".into()];
        g.players[0].deck = vec!["T-A".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT24-018"),
            "digivolved"
        );
        assert_eq!(c.memory, 2, "the conditional line cost 6 was paid");
    }

    // Without Owen the Lv.5 Lamiamon satisfies no line — the digivolve is rejected.
    #[test]
    fn conditional_line_unavailable_without_owen() {
        let reg = Registry::new(vec![&CARD, &LAMIA, &A]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LAM"], false));
        g.players[0].hand = vec!["BT24-018".into()];
        g.players[0].deck = vec!["T-A".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-LAM"),
            "no [Owen Dreadnought] → the conditional line is closed"
        );
        assert_eq!(c.memory, 8, "nothing paid");
    }

    // [When Digivolving]: trash the CHOSEN security position (2nd from top = "B"), unsuspend,
    // and the security removal chains the 2nd [All Turns] box (delete 1 opponent Digimon).
    #[test]
    fn wd_trashes_chosen_security_unsuspends_and_chains_delete() {
        for trash in [true, false] {
            let reg = Registry::new(vec![&CARD, &LAMIA, &OWEN, &LOW, &A, &B, &C]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 8;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-LAM"], true)); // suspended → the unsuspend matters
            g.players[0].battle.push(inst(2, &["T-OWEN"], false));
            g.players[0].hand = vec!["BT24-018".into()];
            g.players[0].deck = vec!["T-A".into(); 2];
            g.players[1].battle.push(inst(20, &["T-LOW"], false));
            g.players[1].security = vec![
                SecCard::down("T-A".into()), // index 0 = bottom
                SecCard::down("T-B".into()),
                SecCard::down("T-C".into()), // tail = top
            ];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                if e.decision().expect("d").prompt.label.as_ref() == Some(&UNSUSPEND_GATE) {
                    assert_eq!(e.game().players[1].trash.iter().any(|c| c == "T-B"), trash);
                    assert!(e.game().players[1].battle.iter().any(|i| i.iid == 20));
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseMode {
                        decline: Some(decline),
                        labels,
                        ..
                    } => {
                        assert_eq!(labels.len(), 4);
                        e.answer_choice(Answer::Number(if trash { 1 } else { decline as i32 }))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            if !trash {
                assert_eq!(c.players[1].security.len(), 3);
                assert!(c.players[1].battle.iter().any(|i| i.iid == 20));
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1 && !i.suspended)
                );
                continue;
            }

            assert_eq!(
                c.players[1]
                    .security
                    .iter()
                    .map(|s| s.card.as_str())
                    .collect::<Vec<_>>(),
                vec!["T-A", "T-C"],
                "the chosen (2nd-from-top) security card was trashed"
            );
            assert!(c.players[1].trash.iter().any(|x| x == "T-B"));
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .is_some_and(|i| !i.suspended),
                "this Digimon unsuspended"
            );
            assert!(
                !c.players[1].battle.iter().any(|i| i.iid == 20),
                "the security removal chained the 2nd [All Turns] box → opponent Digimon deleted"
            );
        }
    }

    // 3rd [All Turns][OPT]: an opponent effect would BOUNCE Styracomon (itself a [Dragonkin];
    // the window is cause-unqualified) → by deleting the opponent's lowest-DP Digimon, it
    // doesn't leave.
    #[test]
    fn would_leave_prevented_by_deleting_lowest() {
        let reg = Registry::new(vec![&CARD, &LOW, &BOUNCER1]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-018"], false));
        g.players[1].battle.push(inst(10, &["T-BOUNCER1"], false)); // 2000 DP
        g.players[1].battle.push(inst(11, &["T-LOW"], false)); // 1000 DP — the lowest
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![11], "only the tied-lowest is offered");
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Styracomon didn't leave (self is in scope — no 'other')"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "…and was not bounced to the hand"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the lowest-DP opponent Digimon paid the cost"
        );
    }

    // Declining the leave gate lets the bounce land (revert control).
    #[test]
    fn declined_leave_gate_lets_it_leave() {
        let reg = Registry::new(vec![&CARD, &LOW, &BOUNCER1]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-018"], false));
        g.players[1].battle.push(inst(10, &["T-BOUNCER1"], false));
        g.players[1].battle.push(inst(11, &["T-LOW"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT24-018"),
            "declined → Styracomon was bounced to the hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "no cost paid"
        );
    }

    // Q5599 verbatim: "I attempted to delete my opponent's Digimon using this card's 2nd
    // [All Turns] effect when this card would leave the battle area. If another effect prevents my
    // opponent's Digimon from being deleted at such times, does this card leave the battle area?
    // A: Yes, it leaves." The lowest-DP opponent Digimon is immune, so the cost goes unpaid.
    #[test]
    fn an_undeletable_lowest_dp_target_lets_styracomon_leave() {
        let reg = Registry::new(vec![&CARD, &LOW, &BOUNCER1]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-018"], false));
        g.players[1].battle.push(inst(10, &["T-BOUNCER1"], false));
        let mut lowest = inst(11, &["T-LOW"], false);
        lowest.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(lowest);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.first().copied().unwrap_or(0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the immune opponent Digimon survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Q5599: the cost could not be paid, so Styracomon leaves"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT24-018"),
            "…and the bounce landed — it is in the hand"
        );
    }
    #[test]
    fn self_gate_same_state_secondary_choice_preserves_frame_use() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st1_11::CARD.level, CardNumber::new(6));
        assert!(crate::cards::card_st1_11::CARD.colors.contains(&Color::Red));
        assert_eq!(CARD.level, CardNumber::new(7));
        for suspended in [false, true] {
            for (trash_security, accept_secondary) in
                [(true, true), (true, false), (false, true), (false, false)]
            {
                let mut game = Game::new();
                game.turn = 0;
                game.phase = Phase::Main;
                game.turn_count = 5;
                game.memory = 10;
                game.next_iid = 100;
                game.players[0]
                    .battle
                    .push(self_gate_instance(1, &["ST1-11"], suspended));
                game.players[0]
                    .battle
                    .push(self_gate_instance(2, &["ST1-03"], false));
                game.players[0].hand = vec!["BT24-018".into()];
                game.players[0].deck = vec!["ST1-03".into(); 2];
                game.players[1].security = vec![SecCard::down("ST1-03".into()); 2];
                let mut engine = Engine::new(game, &registry);
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                let mut gates = 0;
                let mut security_choices = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real digivolution pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(TRASH_SEC_POS.text()) {
                        security_choices += 1;
                        let DecisionKind::ChooseMode {
                            labels,
                            decline: Some(decline),
                            ..
                        } = decision.kind.selection_kind()
                        else {
                            panic!(
                                "expected real optional security positions: {:?}",
                                decision.kind
                            );
                        };
                        assert_eq!(
                            labels.len(),
                            3,
                            "two security positions and the separate decline mode"
                        );
                        assert_eq!(*decline, 2);
                        Answer::Number(if trash_security { 0 } else { *decline as i32 })
                    } else if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT24-018"));
                        assert_eq!(
                            engine.game().players[1].security.len(),
                            2 - usize::from(trash_security),
                            "Then reads the completed security processing"
                        );
                        let carrier = engine.game().players[0]
                            .battle
                            .iter()
                            .find(|instance| instance.iid == 1)
                            .expect("original continuation carrier");
                        assert_eq!(carrier.suspended, suspended);
                        assert_eq!(
                            carrier
                                .stack()
                                .iter()
                                .map(|card| card.as_str())
                                .collect::<Vec<_>>(),
                            vec!["ST1-11", "BT24-018"]
                        );
                        Answer::Bool(accept_secondary)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            other => panic!("unexpected formal digivolution choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(
                    result,
                    StepResult::Idle,
                    "real pending decision: {:?}",
                    engine.decision()
                );
                assert_eq!(
                    (security_choices, gates),
                    (1, 1),
                    "the independent self choice remains available when already active"
                );
                assert_eq!(
                    engine.game().memory,
                    6,
                    "the printed digivolution cost was paid"
                );
                assert_eq!(
                    engine.game().players[1].security.len(),
                    2 - usize::from(trash_security)
                );
                assert_eq!(
                    engine.game().players[1]
                        .trash
                        .iter()
                        .filter(|card| card.as_str() == "ST1-03")
                        .count(),
                    usize::from(trash_security)
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 1
                            && instance.suspended == (suspended && !accept_secondary))
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed digivolution before idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(suspended && accept_secondary));
                assert_eq!(
                    CARD.effects[0].uses_per_turn, 0,
                    "the When Digivolving frame has no OPT"
                );
            }
        }
    }
}
