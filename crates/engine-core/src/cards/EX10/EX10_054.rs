//! EX10-054 VenomMyotismon（ヴェノムヴァンデモン） — Digimon / Purple·Green / Lv.6 / DP 12000 / play cost 12 / Mega /
//!   Virus / [Dark Animal].
//! Digivolve: Purple/Green Lv.5: Cost 4 (§4-24 colour OR → two single-colour lines).
//! [Effect]
//!   {Trash} [Main] By deleting 1 of your level 5 Digimon with [Myotismon] in its text, play this
//!     card with the play cost reduced by 7.
//!   [On Play] [When Digivolving] You may suspend 2 of your opponent's Digimon or Tamers. Then, 2 of
//!     their Digimon or Tamers can't unsuspend until their turn ends.
//!   [On Deletion] Delete 1 of your opponent's suspended Digimon.
//! [Inherited] (none)   [Security] (none)
//! Q&A:
//!   Q5137 — "[X] in its text" = a card mentioning [X] in its name / traits / effects / inherited /
//!     (Rule) / digivolution reqs / DNA / DigiXros / burst / App Fusion / Link / Assembly —
//!     answered by `card_text::has_myotismon_in_text`.
//!   Q5138 — the 2 Digimon/Tamers given "can't unsuspend" MAY be DIFFERENT from the 2 suspended → two
//!     independent picks.
//!
//! Boxes (whole-card ownership):
//! - effect[0] `{Trash}[Main]` (M13 `Action::ActivateTrashMain`, `ActiveAt::Trash` +
//!   `When::Main`, BT24-076 idiom): condition-gated on "a Lv.5 [Myotismon]-text Digimon you control
//!   exists" (the §15-7 delete-cost is payable). The body deletes the chosen own Lv.5 [Myotismon]-text
//!   Digimon (cost), then plays THIS trash copy with the play cost reduced by 7
//!   (`Op::PlayCardFromZone { Zone::Trash, self_idx, discount: 7, trigger_on_play }`, §7-1-3 floored).
//! - effect[1]/[2] `[On Play]`/`[When Digivolving]` (shared): (a) MAY suspend 2 opponent
//!   Digimon/Tamers — one optional selection (§15-9-2-2), with a count fixed at as many
//!   as possible (§15-10-2-1; Q2111: with 2+ candidates, 2 or none, never 1 — with a single
//!   candidate, that 1); (b) THEN 2 of their Digimon/Tamers can't unsuspend until their turn ends
//!   (`Op::SkipNextUnsuspend`, a SEPARATE pick — Q5138, and with no "may" of its own). Both picks
//!   over the opponent's own Digimon/Tamer pool.
//! - effect[3] `[On Deletion]`: delete 1 opponent SUSPENDED Digimon (`Filter::suspended(true)`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_054::DELETE_SUSPENDED_PICK;
use crate::decision::prompt::catalog::ex10_054::SKIP_PICK;
use crate::decision::prompt::catalog::ex10_054::SUSPEND_PICK;

/// "level 5 Digimon with [Myotismon] in its text" (Q5137) — the delete-cost target.
fn is_lv5_myotismon_text(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && d.is_level(5)
        && crate::card_query::catalog::ex10_054::TEXT_MYOTISMON.matches(d)
}

/// The controller's own Lv.5 [Myotismon]-text battle Digimon (the delete-cost pool).
fn own_lv5_myotismon(ctx: &Ctx) -> Vec<Iid> {
    let p = ctx.controller;
    {
        ctx.game
            .battle(p)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| is_lv5_myotismon_text(&d))
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// The opponent's own battle-area Digimon/Tamer iids (suspend / unsuspend-lock pool).
fn opp_own_targets(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `{Trash}[Main]` legality gate (Q5653 + payable cost): a Lv.5 [Myotismon]-text Digimon to delete.
fn can_trash_main(ctx: &Ctx) -> bool {
    !own_lv5_myotismon(ctx).is_empty()
}

/// `{Trash}[Main]`: delete 1 own Lv.5 [Myotismon]-text Digimon (cost), then play THIS trash copy at
/// cost -7.
const TRASH_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_MAIN_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let cost_pool = own_lv5_myotismon(ctx);
            if cost_pool.is_empty() {
                return Vec::new();
            }
            // Locate this trash copy (Q5653 — a {Trash} effect acts from the trash; identical copies fungible).
            let Some(_trash_idx) = ctx.source_trash_index() else {
                return Vec::new();
            };
            // §15-7-4: "by deleting …" is an optional cost — the gate is the run's first question.
            cost_pool
        },
        prompt: &DELETE_COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        let Some(trash_idx) = ctx.source_trash_index() else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Trash,
            index: trash_idx,
            payment: Payment::PrintedCost { discount: 7 },
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});

use crate::decision::prompt::catalog::ex10_054::DELETE_COST_PICK;
use crate::decision::prompt::catalog::ex10_054::TRASH_MAIN_GATE;

/// `[On Play]`/`[When Digivolving]` shared body.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // Q2111: decline the optional processing, or choose its full available count.
    let suspend_targets =
        ctx.pick_from_iids_or_none_prompt(opp_own_targets(ctx), 2, &SUSPEND_PICK)?;
    if !suspend_targets.is_empty() {
        ops.extend(
            Simultaneous::Suspend {
                targets: suspend_targets,
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        lock_opponents(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock_opponents(ctx)))
    }
}

fn lock_opponents(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (b) "Then, 2 of their Digimon or Tamers can't unsuspend until their turn ends" — a SEPARATE
    // pick (Q5138: may differ from the suspended set). The "Then" clause carries no "may" —
    // §15-1-5 mandatory, §1-3-2 as many as possible.
    let pool2 = opp_own_targets(ctx);
    if !pool2.is_empty() {
        let n2 = pool2.len().min(2) as u8;
        let skip_targets = ctx.pick_from_iids_prompt(pool2, n2, n2, &SKIP_PICK)?;
        // 「相手のターン終了まで…アクティブにならない」 is a timed prohibition (§15-1-3), not a
        // single skipped unsuspend phase.
        {
            let batch_targets = skip_targets.clone();
            ops.extend(
                Simultaneous::Restrict {
                    targets: batch_targets.clone(),
                    restriction: Restriction::Unsuspend,
                    duration: until_their_turn_end(ctx),
                }
                .into_ops(),
            );
        }
    }
    Ok(ops_or_nothing(ops))
}

/// `[On Deletion]`: delete 1 opponent suspended Digimon.
fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(true),
            false,
            &DELETE_SUSPENDED_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX10-054",
    name: "ヴェノムヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's suspended Digimon.",
                "【消滅時】レスト状態の相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻休息狀態的數碼寶貝。",
                "【消灭时】消灭对方1只休息状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [Main]",
                "{トラッシュ}【メイン】",
                "｛廢卡區｝【主要】",
                "{废弃区}【主要】",
            )),
            text: PromptText::new(
                "{Trash} [Main] By deleting 1 of your level 5 Digimon with [Myotismon] in its text, play this card with the play cost reduced by 7.",
                "{トラッシュ}【メイン】「ヴァンデモン」の記述があるLv.5の自分のデジモン1体を消滅させることで、このカードを支払う登場コスト-7で登場させる。",
                "｛廢卡區｝【主要】消滅我方1隻有記載「吸血魔獸」Lv.5的數碼寶貝，這張卡片可以耗費登場消耗值-7登場。",
                "{废弃区}【主要】可消灭我方1只记述有“吸血魔兽”的Lv.5数码宝贝，并以需支付的登场费用-7登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend 2 of your opponent's Digimon or Tamers. Then, 2 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン/テイマー2体をレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー2体はアクティブにならない。",
                "【登場時】【進化時】可使對方2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方2隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】可以将对方的2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(can_trash_main)),
                stages: &TRASH_MAIN_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MYOTIS5: CardDef = CardDef {
        number: "T-MYO5",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static NOT_MYOTIS5: CardDef = CardDef {
        number: "T-NM5",
        name: "デビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_A: CardDef = CardDef {
        number: "T-OA",
        name: "Oppamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspended_inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        let mut i = inst(iid, cards);
        i.suspended = true;
        i
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 60;
        g
    }

    // {Trash}[Main]: with a Lv.5 [Myotismon]-text Digimon on field, the trash copy plays at cost -7
    // by deleting it. REVERT-PROOF: without a Lv.5 Myotismon the [Main] is not legal.
    // §15-7-2: the cost Digimon can't be deleted by effects ⇒ the "by deleting" cost was
    // not executed ⇒ this card is NOT played from the trash.
    #[test]
    fn an_undeletable_cost_withholds_the_discounted_play() {
        let reg = Registry::new(vec![&CARD, &MYOTIS5, &NOT_MYOTIS5]);
        let mut g = base_game();
        g.players[0].trash = vec!["EX10-054".into()];
        let mut shielded = inst(2, &["T-MYO5"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(shielded);
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateTrashMain {
            player: 0,
            trash_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost was blocked — the Lv.5 [Myotismon] is still there"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-054")),
            "§15-7-2: the cost was not executed ⇒ nothing was played from the trash"
        );
        assert_eq!(c.memory, mem_before, "no play ⇒ no cost paid");
    }

    #[test]
    fn trash_main_plays_self_by_deleting_lv5_myotismon() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &MYOTIS5, &NOT_MYOTIS5]);
        let mut g = base_game();
        g.players[0].trash = vec!["EX10-054".into()];
        // Without a Lv.5 Myotismon, the trash-Main is not offered.
        g.players[0].battle.push(inst(1, &["T-NM5"])); // Lv.5 but NOT Myotismon-named
        let trash_idx = 0;
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateTrashMain {
                    player: 0,
                    trash_idx,
                }),
            "no Lv.5 [Myotismon]-text Digimon → the {{Trash}}[Main] is not legal"
        );
        // Add a Lv.5 Myotismon → now legal.
        g.players[0].battle.push(inst(2, &["T-MYO5"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateTrashMain {
                    player: 0,
                    trash_idx,
                }),
            "with a Lv.5 [Myotismon]-text Digimon the {{Trash}}[Main] is legal"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateTrashMain {
            player: 0,
            trash_idx,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // delete the Myotismon
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the §15-7-4 gate
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Lv.5 Myotismon was deleted (cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-054")),
            "VenomMyotismon played from the trash"
        );
        assert_eq!(
            c.memory,
            12 - 5,
            "play cost 12 - 7 = 5 paid (12 → 7 memory)"
        );
    }

    // A p0 Digimon whose [Main] deletes iid 1 — the deletion source for box #3.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // box #1 [On Play] (real drive): playing VenomMyotismon suspends both opponent permanents and
    // locks one of them from unsuspending until their turn ends (Q5138 — the two sets may differ).
    #[test]
    fn on_play_real_suspends_and_skips_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP_A, &OPP_TAMER]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX10-054".into()];
        g.players[1].battle.push(inst(10, &["T-OA"]));
        g.players[1].battle.push(inst(11, &["T-OT"])); // a Tamer (valid target)
        g.players[1].battle.push(inst(12, &["T-OA"])); // a 3rd target, so the two sets can differ
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![10, 11]), // suspend these two
                Answer::Iids(vec![10, 12]), // a DIFFERENT pair can't unsuspend (Q5138)
            ],
        );
        let c = e.committed();
        let suspended = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .is_some_and(|i| i.suspended)
        };
        assert!(suspended(10) && suspended(11), "the chosen pair suspended");
        assert!(!suspended(12), "the third was not in the suspend set");
        let skipped = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .is_some_and(|i| {
                    i.buffs()
                        .iter()
                        .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend)))
                })
        };
        assert!(
            skipped(10) && skipped(12),
            "#10/#12 cannot unsuspend until their turn ends"
        );
        assert!(!skipped(11), "#11 does not (the two sets differ)");
    }

    // The `[On Play]` is a MANDATORY trigger whose first question is the "you may suspend"
    // yes/no. Answering it no skips the suspend alone — the "Then" clause is mandatory and still
    // runs (§15-1-6 / §15-4-1-1) — so the window must not be titled "activate this effect?".
    // Only `Ctx::activation_gate` earns `MayActivate`; where the cursor sits does not.
    #[test]
    fn the_leading_yesno_of_a_mandatory_trigger_is_not_an_activation() {
        let reg = Registry::new(vec![&CARD, &OPP_A, &OPP_TAMER]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX10-054".into()];
        g.players[1].battle.push(inst(10, &["T-OA"]));
        g.players[1].battle.push(inst(11, &["T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut yesno_intents: Vec<PickIntent> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![]),       // decline the suspend clause
                Answer::Iids(vec![10, 11]), // the mandatory "can't unsuspend" pick still happens
            ],
            |d| {
                if d.kind == DecisionKind::YesNo {
                    yesno_intents.push(d.prompt.intent);
                }
            },
        );
        assert_eq!(
            yesno_intents,
            Vec::<PickIntent>::new(),
            "the optional selection has no preceding yes/no"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| !i.suspended),
            "declining skipped the suspend"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend)))),
            "the mandatory Then clause ran anyway — declining was not a switch on the effect"
        );
    }

    // box #2 [When Digivolving] (real drive): the same body off a Purple Lv.5 source (cost 4).
    #[test]
    fn when_digivolving_real_suspends_and_skips_unsuspend() {
        let reg = Registry::new(vec![&CARD, &MYOTIS5, &OPP_A]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-MYO5"])); // Purple Lv.5 digivolve source
        g.players[0].hand = vec!["EX10-054".into()];
        g.players[0].deck = vec!["T-MYO5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OA"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // Only one legal target, so both picks are locked to it (§15-10-2-1 "as many as
            // possible" = 1) — still shown and confirmed.
            &[Answer::Iids(vec![10]), Answer::Iids(vec![10])],
        );
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent Digimon");
        assert!(foe.suspended, "[When Digivolving] suspended it");
        assert!(
            foe.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "and locked it from unsuspending until their turn ends"
        );
    }

    // box #3 [On Deletion] (real drive): VenomMyotismon is deleted → delete 1 opponent SUSPENDED
    // Digimon (the unsuspended one is not a candidate).
    #[test]
    fn on_deletion_real_deletes_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_A, &KILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX10-054"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[1].battle.push(suspended_inst(10, &["T-OA"])); // suspended → the only candidate
        g.players[1].battle.push(inst(11, &["T-OA"])); // unsuspended — not a target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended foe was deleted by [On Deletion]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the unsuspended foe survives"
        );
    }

    // [On Play]: suspend 2 opp, then 2 (possibly different) can't unsuspend. Drive the pure body.
    #[test]
    fn on_play_suspends_and_skips_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP_A, &OPP_TAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX10-054"]));
        g.players[1].battle.push(inst(10, &["T-OA"]));
        g.players[1].battle.push(inst(11, &["T-OT"])); // a Tamer (valid target)
        g.players[1].battle.push(inst(12, &["T-OA"])); // a 3rd target, so the two sets can differ
        let answers = [
            Answer::Iids(vec![10, 11]), // suspend these two
            Answer::Iids(vec![10, 12]), // a DIFFERENT pair can't unsuspend (Q5138)
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-054".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_play_when_dig(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert!(ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Suspend { targets }) if targets.contains(&ctx.game.test_reference(10)))));
                assert!(ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Suspend { targets }) if targets.contains(&ctx.game.test_reference(11)))));
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [On Deletion]: delete 1 opponent SUSPENDED Digimon (an unsuspended one is not offered).
    #[test]
    fn on_deletion_deletes_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_A]);
        let mut g = base_game();
        g.players[1].battle.push(suspended_inst(10, &["T-OA"])); // suspended
        g.players[1].battle.push(inst(11, &["T-OA"])); // unsuspended — not a target
        let answers = [Answer::Iids(vec![10])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-054".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    owner: 0,
                    top: "EX10-054".into(),
                    cause: Cause::Battle,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_deletion(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    matches!(&(ops.as_slice()), [crate::OpData::Delete {
                            iid: expected_instance_0
                        }] if expected_instance_0.eq(&ctx.game.test_reference(10))),
                    "only the suspended foe"
                )
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // §15-7-4: declining the gate deletes nothing and plays nothing from the trash.
    #[test]
    fn declining_the_trash_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &MYOTIS5, &NOT_MYOTIS5]);
        let mut g = base_game();
        g.players[0].trash = vec!["EX10-054".into()];
        g.players[0].battle.push(inst(2, &["T-MYO5"]));
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateTrashMain {
                player: 0,
                trash_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Lv.5 [Myotismon] cost was not paid"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["EX10-054".to_string()],
            "this card stayed in the trash"
        );
        assert_eq!(c.memory, mem_before, "no cost was paid");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateTrashMain {
                    player: 0,
                    trash_idx: 0
                }),
            "the {{Trash}}[Main] is still offered"
        );
    }
}
