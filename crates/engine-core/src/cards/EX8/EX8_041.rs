//! EX8-041 DarkTyrannomon（ダークティラノモン） — Digimon / Green·Purple / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Dinosaur].
//! Digivolve: Green/Purple Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[Reptile] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Tamers. Then, 1 of their Tamers can't
//!     unsuspend until the end of their turn.
//! [Inherited]
//!   ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! [Security] (none)
//! Q&A:
//!   Q3926 — the Tamer suspended by step (1) and the Tamer given "can't unsuspend" by step (2) may be
//!           DIFFERENT cards (two independent picks over the opponent's Tamers).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_041::LOCK_PICK;
use crate::decision::prompt::catalog::ex8_041::SUSPEND_PICK;

/// The opponent's Tamer instances (battle-area tops whose def is a Tamer). `Filter` is Digimon-only,
/// so Tamers are scanned directly (the BT5-058 idiom).
fn opponent_tamer_iids(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|inst| {
                top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
            })
            .map(|inst| inst.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Tamer, then lock 1 opponent Tamer's unsuspend
/// until the end of their turn (Q3926: the two picks may pick different Tamers).
fn on_play_suspend_then_lock(ctx: &Ctx) -> RunResult {
    // (1) mandatory "suspend 1 of your opponent's Tamers" (if able).
    let cands = opponent_tamer_iids(ctx);
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return lock_opponent_tamer(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid }],
        |ctx, _applied| lock_opponent_tamer(ctx),
    ))
}

/// The independent "Then" lock is chosen from the post-suspend board (Q3926).
fn lock_opponent_tamer(ctx: &Ctx) -> RunResult {
    // (2) mandatory "1 of their Tamers can't unsuspend until the end of their turn" (if able).
    let cands = opponent_tamer_iids(ctx);
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &LOCK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Unsuspend,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-041",
    name: "ダークティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Green/Purple Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Reptile] trait: Cost 2 (trait-scoped, no colour).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["爬虫類型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Suspend 1 of your opponent's Tamers. Then, 1 of their Tamers can't unsuspend until the end of their turn.",
            "【登場時】【進化時】相手のテイマー1体をレストさせる。その後、相手のターン終了まで、相手のテイマー1体はアクティブにならない。",
            "【登場時】【進化時】使對方1隻馴獸師休息。之後，在對方回合結束前，對方1隻馴獸師無法為活動狀態。",
            "【登场时】【进化时】将对方的1张驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1张驯兽师无法转换为活跃状态。",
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
                run: |ctx| on_play_suspend_then_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend_then_lock(ctx),
            },
        ),
    ],
    // [Inherited] ＜Retaliation＞ — role-scoped keyword grant (live only while buried under a host).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static REPTILE3: CardDef = CardDef {
        number: "T-REP3",
        name: "Reptile3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour Lv.3 → only the [Reptile] special line can match
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    #[test]
    fn special_reptile_line_no_colour_gate() {
        let line = &CARD.digivolve[2];
        assert!(
            crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&REPTILE3)),
            "an off-colour Lv.3 [Reptile]"
        );
        assert!(
            !crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&BASE3)),
            "a Lv.3 non-[Reptile] source"
        );
    }

    // [On Play]: suspend an opponent Tamer, then lock 1 opponent Tamer's unsuspend. Two Tamers so the
    // two picks can target different cards (Q3926): suspend Tamer 10, lock Tamer 11.
    #[test]
    fn suspends_one_tamer_then_locks_another() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-041".into()];
        g.players[1].battle.push(inst(10, &["T-TAM"]));
        g.players[1].battle.push(inst(11, &["T-TAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        // First ChooseDigimon = suspend pick (choose 10); second = lock pick (choose 11).
        let mut picked_suspend = false;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    if !picked_suspend {
                        picked_suspend = true;
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert_eq!(d.prompt.label.as_ref(), Some(LOCK_PICK.text()));
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .is_some_and(|i| i.suspended),
                            "the first suspend committed before the independent lock pick"
                        );
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "Tamer 10 was suspended"
        );
        assert!(
            c.players[1].battle[1]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "Tamer 11 got the can't-unsuspend lock"
        );
    }

    // The lock is independent of whether the first mandatory suspend succeeds.
    #[test]
    fn failed_suspend_still_locks_a_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-041".into()];
        let mut locked = inst(10, &["T-TAM"]);
        locked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(locked);
        g.players[1].battle.push(inst(11, &["T-TAM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10]), Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "the suspend restriction kept Tamer 10 active"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend)))),
            "the independent lock still applied"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same suspend-then-lock body on
    // the other trigger (the off-colour [Reptile] Lv.3 base matches only the trait line, so no
    // line choice is raised).
    #[test]
    fn when_digivolving_suspends_one_tamer_then_locks_another() {
        let reg = Registry::new(vec![&CARD, &TAMER, &REPTILE3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-REP3"]));
        g.players[0].hand = vec!["EX8-041".into()];
        g.players[0].deck = vec!["T-REP3".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-TAM"]));
        g.players[1].battle.push(inst(11, &["T-TAM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]), // suspend this Tamer
                Answer::Iids(vec![11]), // lock a DIFFERENT Tamer (Q3926)
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "Tamer 10 was suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend)))),
            "Tamer 11 got the can't-unsuspend lock"
        );
    }

    // REVERT-PROOF: with NO opponent Tamers on the board, the whole effect is a no-op (nothing to
    // suspend, nothing to lock). Guards the candidate-empty short-circuit.
    #[test]
    fn no_opponent_tamers_is_noop() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-041".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no decision when there are no opponent Tamers"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 60),
            "DarkTyrannomon in play"
        );
    }

    #[test]
    fn inherited_retaliation() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-041", "T-TOP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "inherited ＜Retaliation＞ live while buried under a host"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
