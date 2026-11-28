//! EX8-016 Dinomon（ダイナモン） — Digimon / Red·Green / Lv.6 / DP 13000 / play 13 / Mega / Vaccine /
//!   [Dinosaur]/[LIBERATOR].
//! Digivolve: Red/Green Lv.5: Cost 5 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[Tyrannomon] in name or w/[Dinosaur]
//!        trait: Cost 4 (TWO special lines, both cost 4: one name-CONTAINS, one trait — no colour).
//! [Effect]
//!   ＜Security A. +1＞ ＜Fortitude＞
//!   [On Play] [When Digivolving] You may suspend 1 Digimon. Then, delete 1 of your opponent's
//!     suspended Digimon with the lowest DP.
//!   [Opponent's Turn] While this Digimon is suspended, all of your opponent's Digimon can only attack
//!     suspended Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3877 — the "you may suspend 1 Digimon" may target EITHER player's Digimon (Q3876 mirror).
//!   Q3878/Q3879/Q3880 — the `[Opponent's Turn]` restriction only constrains the attack-target CHOICE
//!     at DECLARATION (only suspended Digimon may be chosen as the target); it can be dodged AFTER
//!     declaration by an attack-target-switch effect, and a Digimon that "isn't affected by effects"
//!     can still attack non-suspended Digimon.
//!
//! Q3878–Q3880: the declaration restriction overrides permissions, respects immunity,
//! and leaves post-declaration target switches legal.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_016::DELETE_LOWEST;
use crate::decision::prompt::catalog::ex8_016::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 Digimon (either side); then delete 1 of the
/// opponent's SUSPENDED Digimon with the lowest DP.
fn on_play_suspend_then_delete_lowest(ctx: &Ctx) -> RunResult {
    // Step 1: the optional "suspend 1 Digimon" — either side (Q3877).
    let cands = ctx.all_digimons(Filter::any_digimon());
    if !cands.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _applied| delete_lowest_suspended_opponent(ctx),
        ));
    }
    // Nothing was suspended: the "then" clause still reads the live suspended set.
    delete_lowest_suspended_opponent(ctx)
}

/// "Then, delete 1 of your opponent's suspended Digimon with the lowest DP" — the suspended set
/// and the effective DPs are read on the board as it stands when this step resolves (§15-8-3-7).
/// Mandatory: a single lowest is auto-taken; only a DP tie is a real choice.
fn delete_lowest_suspended_opponent(ctx: &Ctx) -> RunResult {
    let suspended_opp = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    let min_dp = CardNumber::lowest(suspended_opp.iter().map(|i| ctx.dp(i)));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing);
    }
    let ties: Vec<Iid> = suspended_opp
        .into_iter()
        .filter(|i| ctx.dp(i) == min_dp)
        .collect();
    let target = if ties.len() == 1 {
        ties.first().cloned()
    } else {
        ctx.pick_from_iids_prompt(ties, 1, 1, &DELETE_LOWEST)?
            .first()
            .cloned()
    };
    Ok(match target {
        Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX8-016",
    name: "ダイナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // §4-24: the printed Red/Green Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Tyrannomon] in name: Cost 4 (name-CONTAINS, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            name: Some("ティラノモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Dinosaur] trait: Cost 4 (trait, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["恐竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::LIBERATOR],
    properties: &[Property::SecurityAttack(1), Property::Fortitude],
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
            "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, delete 1 of your opponent's suspended Digimon with the lowest DP.",
            "【登場時】【進化時】デジモン1体をレストできる。その後、最もDPの低いレスト状態の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】1隻數碼寶貝可以休息。之後，消滅對方1隻DP值最低休息狀態的數碼寶貝。",
            "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，消灭对方1只DP最低且处于休息状态的数码宝贝。",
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
                run: |ctx| on_play_suspend_then_delete_lowest(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend_then_delete_lowest(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|d, _| d.is_digimon()),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_instance()
                    .is_some_and(|instance| instance.suspended())
            },
            grants: &[Modifier::Restrict(Restriction::OnlyAttackSuspended)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TYRANNO5: CardDef = CardDef {
        number: "T-TY5",
        name: "メタルティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour Lv.5 → name-CONTAINS special line still matches
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static DINO5: CardDef = CardDef {
        number: "T-DN5",
        name: "Somedino",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour Lv.5 → [Dinosaur] trait special line matches
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    static PLAIN5: CardDef = CardDef {
        number: "T-P5",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_LOW: CardDef = CardDef {
        number: "T-FL",
        name: "FoeLow",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_HIGH: CardDef = CardDef {
        number: "T-FH",
        name: "FoeHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 13;
        g.next_iid = 80;
        g
    }

    #[test]
    fn special_lines_no_colour_gate() {
        assert!(
            crate::sim::digivolve_line_ok(&CARD.digivolve[2], &crate::LiveCard::loose(&TYRANNO5)),
            "[Tyrannomon]-in-name Lv.5 source satisfies the name special line"
        );
        assert!(
            crate::sim::digivolve_line_ok(&CARD.digivolve[3], &crate::LiveCard::loose(&DINO5)),
            "[Dinosaur]-trait Lv.5 source satisfies the trait special line"
        );
        assert!(
            !crate::sim::digivolve_line_ok(&CARD.digivolve[2], &crate::LiveCard::loose(&PLAIN5))
                && !crate::sim::digivolve_line_ok(
                    &CARD.digivolve[3],
                    &crate::LiveCard::loose(&PLAIN5)
                ),
            "a plain Lv.5 satisfies neither special line"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same body on the other trigger.
    #[test]
    fn when_digivolving_deletes_lowest_dp_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &FOE_LOW, &FOE_HIGH]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-P5"], false)); // Red Lv.5 → only the printed Red line
        g.players[0].hand = vec!["EX8-016".into()];
        g.players[0].deck = vec!["T-P5".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FL"], true)); // suspended 3000 (lowest)
        g.players[1].battle.push(inst(11, &["T-FH"], true)); // suspended 9000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![])], // decline the optional suspend
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP suspended foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-DP suspended foe survived"
        );
        assert_eq!(c.memory, 13 - 5, "the Red Lv.5 line cost 5 was paid");
    }

    // [On Play]: with two ALREADY-suspended opponent Digimon (3000 + 9000), decline the optional
    // suspend, then delete the LOWEST-DP suspended one (3000) automatically-ish (a single lowest).
    #[test]
    fn deletes_lowest_dp_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE_LOW, &FOE_HIGH]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-016".into()];
        g.players[1].battle.push(inst(10, &["T-FL"], true)); // suspended 3000 (lowest)
        g.players[1].battle.push(inst(11, &["T-FH"], true)); // suspended 9000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional suspend
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // (only if a tie)
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP suspended foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-DP suspended foe survived"
        );
    }

    // The optional suspend can suspend an UNSUSPENDED opponent Digimon, which then becomes the (only)
    // suspended candidate and is deleted.
    #[test]
    fn suspend_opponent_then_delete_it() {
        let reg = Registry::new(vec![&CARD, &FOE_LOW]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-016".into()];
        g.players[1].battle.push(inst(10, &["T-FL"], false)); // UNSUSPENDED 3000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // yes, suspend
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // suspend the foe
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the just-suspended opponent Digimon was then deleted as the lowest-DP suspended target"
        );
    }

    // Step 1 chooses to suspend the opponent's UNSUSPENDED 3000 — but that Digimon "can't
    // suspend" (§15-1-3 `Restrict(Suspend)`), so the `Op::Suspend` no-ops. The continuation reads the
    // real suspended set: the shielded 3000 is NOT in it, so the lowest-DP suspended target is the
    // already-suspended 9000 — which is deleted — and the shielded 3000 survives.
    #[test]
    fn blocked_suspend_leaves_the_target_out_of_the_delete_pool() {
        let reg = Registry::new(vec![&CARD, &FOE_LOW, &FOE_HIGH]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-016".into()];
        let mut shielded = inst(10, &["T-FL"], false); // UNSUSPENDED 3000, can't suspend
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(11, &["T-FH"], true)); // already-suspended 9000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true), // yes, suspend 1 Digimon
                Answer::Iids(vec![10]), // …the shielded 3000 (the suspend is blocked)
                                    // the lowest suspended (11) is the sole candidate → auto-taken
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "the suspend was blocked — the 3000 is still unsuspended AND still on the field"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the genuinely suspended 9000 was the lowest-DP suspended target"
        );
    }

    // REVERT-PROOF: with only UNSUSPENDED opponent Digimon and declining the suspend, nothing is
    // deleted (the delete targets SUSPENDED opponents only).
    #[test]
    fn no_delete_when_no_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE_LOW]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-016".into()];
        g.players[1].battle.push(inst(10, &["T-FL"], false)); // UNSUSPENDED
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            guard += 1;
            assert!(guard < 40, "resume loop did not converge");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])), // decline the suspend
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no deletion when there are no suspended opponent Digimon"
        );
    }

    // effect[2] [Opponent's Turn]: while Dinomon is suspended, opponent Digimon get Restrict(
    // AttackPlayers) ("can only attack suspended Digimon"). REVERT-PROOF for the self-suspended gate:
    // unsuspending Dinomon removes the grant.
    #[test]
    fn opponent_cant_attack_players_while_dinomon_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE_LOW]);
        let mut g = base_game();
        g.turn = 1; // the opponent's (player 1's) turn
        g.players[0].battle.push(inst(1, &["EX8-016"], true)); // Dinomon SUSPENDED
        g.players[1].battle.push(inst(10, &["T-FL"], false)); // an opponent Digimon
        assert!(
            crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::OnlyAttackSuspended)),
            "opponent Digimon can't attack players while Dinomon is suspended"
        );
        // Unsuspend Dinomon → the grant is gone (gate reads the source's suspended state).
        if let Some(d) = g.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            d.suspended = false;
        }
        assert!(
            !crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::OnlyAttackSuspended)),
            "no grant once Dinomon is no longer suspended"
        );
        // And on the CONTROLLER's own turn the [Opponent's Turn] grant is off even when suspended.
        if let Some(d) = g.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            d.suspended = true;
        }
        g.turn = 0;
        assert!(
            !crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::OnlyAttackSuspended)),
            "the [Opponent's Turn] grant is inactive on the controller's own turn"
        );
    }
}
