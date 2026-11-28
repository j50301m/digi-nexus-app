//! EX8-014 MasterTyrannomon（マスターティラノモン） — digimon / red·green / Lv.5 / DP 8000 / play 8 / Ultimate / Vaccine / [Dinosaur]·[LIBERATOR].
//! Digivolve: colors red·green; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕特徴に「恐竜型」を持つLv.4:コスト3
//! ≪不屈≫【登場時】【進化時】デジモン1体をレストできる。その後、このデジモンがレスト状態なら、DP8000以下の相手のデジモン1体を消滅させる。
//! Inherited: ≪Sアタック+1≫（このデジモンがチェックする枚数+1）
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_014::DELETE_PICK;
use crate::decision::prompt::catalog::ex8_014::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 Digimon (either side); then, if THIS Digimon
/// is suspended, delete 1 opponent Digimon with 8000 DP or less.
fn on_play_suspend_then_delete(ctx: &Ctx) -> RunResult {
    // Step 1: the optional "suspend 1 Digimon" — either side (Q3876).
    let cands = ctx.all_digimons(Filter::any_digimon());
    if !cands.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _applied| delete_if_self_suspended(ctx),
        ));
    }
    // Nothing was suspended: the "then" clause still reads this Digimon's live state.
    delete_if_self_suspended(ctx)
}

/// "Then, if this Digimon is suspended, delete 1 of your opponent's Digimon with 8000 DP or less"
/// — this Digimon's suspended state is read on the board as it stands when this step resolves
/// (§15-8-3-7), never inferred from what step 1 chose.
fn delete_if_self_suspended(ctx: &Ctx) -> RunResult {
    let self_suspended = ctx
        .self_iid
        .clone()
        .and_then(|me| ctx.game.instance(&me))
        .is_some_and(|i| i.suspended());
    if !self_suspended {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(target) => Outcome::Sequence(vec![Op::Delete { iid: target }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-014",
    name: "マスターティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24: the printed Red/Green Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Dinosaur] trait: Cost 3 (trait-scoped, no colour).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["恐竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Fortitude],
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
            "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, if this Digimon is suspended, delete 1 of your opponent's Digimon with 8000 DP or less.",
            "【登場時】【進化時】デジモン1体をレストできる。その後、このデジモンがレスト状態なら、DP8000以下の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】1隻數碼寶貝可以休息。之後，若此數碼寶貝為休息狀態，消滅對方1隻DP值8000以下的數碼寶貝。",
            "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，若此数码宝贝处于休息状态，则消灭对方1只DP不高于8000的数码宝贝。",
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
                run: |ctx| on_play_suspend_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_suspend_then_delete(ctx),
            },
        ),
    ],
    // [Inherited] ＜Security A. +1＞ — role-scoped keyword grant (live only while buried under a host).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DINO4: CardDef = CardDef {
        number: "T-DINO4",
        name: "ダイナモン4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour Lv.4 → only the [Dinosaur] special line can match
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE8000: CardDef = CardDef {
        number: "T-F8",
        name: "Foe8000",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE9000: CardDef = CardDef {
        number: "T-F9",
        name: "Foe9000",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(10),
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
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    #[test]
    fn special_dinosaur_line_no_colour_gate() {
        let line = &CARD.digivolve[2];
        assert!(
            crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&DINO4)),
            "an off-colour Lv.4 [Dinosaur] source"
        );
        assert!(
            !crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&BASE4)),
            "a Lv.4 non-[Dinosaur] source"
        );
    }

    // [On Play]: suspend SELF (MasterTyrannomon) → then delete an ≤8000 opponent Digimon.
    #[test]
    fn suspend_self_then_delete_le_8000() {
        let reg = Registry::new(vec![&CARD, &FOE8000, &FOE9000]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-014".into()];
        g.players[1].battle.push(inst(10, &["T-F8"])); // 8000 (≤8000, deletable)
        g.players[1].battle.push(inst(11, &["T-F9"])); // 9000 (NOT deletable)
        let mut e = Engine::new(g, &reg);
        // MasterTyrannomon plays as a fresh Lv.5 (its iid = next_iid = 60).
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    // suspend pick → choose SELF (60); delete pick → choose the ≤8000 foe (10).
                    if options.contains(&60) {
                        e.answer_choice(Answer::Iids(vec![60]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![10]))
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 60)
                .is_some_and(|i| i.suspended),
            "MasterTyrannomon suspended itself"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤8000 foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 9000 foe survived (>8000)"
        );
    }

    // REVERT-PROOF: if THIS Digimon is NOT suspended (we suspend the OPPONENT instead), the deletion
    // gate is false → no deletion.
    #[test]
    fn no_delete_when_self_not_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE8000]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX8-014".into()];
        g.players[1].battle.push(inst(10, &["T-F8"])); // 8000, we'll suspend THIS (not self)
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // suspend the FOE
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no deletion when MasterTyrannomon itself isn't suspended"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same body on the other trigger.
    #[test]
    fn when_digivolving_suspend_self_then_delete_le_8000() {
        let reg = Registry::new(vec![&CARD, &BASE4, &FOE8000, &FOE9000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B4"])); // Red Lv.4 → only the printed Red line matches
        g.players[0].hand = vec!["EX8-014".into()];
        g.players[0].deck = vec!["T-B4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-F8"])); // 8000 (≤8000, deletable)
        g.players[1].battle.push(inst(11, &["T-F9"])); // 9000 (NOT deletable)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),     // yes, suspend 1 Digimon
                Answer::Iids(vec![1]),  // suspend SELF, so the "if suspended" gate opens
                Answer::Iids(vec![10]), // delete the ≤8000 foe
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "MasterTyrannomon suspended itself"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤8000 foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 9000 foe survived (>8000)"
        );
    }

    // Step 1 chooses to suspend SELF, but this Digimon "can't suspend" (§15-1-3 — a
    // `Restrict(Suspend)` carried by the digivolving instance), so the `Op::Suspend` no-ops. The
    // continuation reads the real board — MasterTyrannomon is NOT suspended — so the "if this
    // Digimon is suspended" gate stays shut and no delete pick is raised (the script has no
    // answer for one; a phantom pick would fail it as an unscripted pause).
    #[test]
    fn blocked_self_suspend_keeps_the_delete_gate_shut() {
        let reg = Registry::new(vec![&CARD, &BASE4, &FOE8000]);
        let mut g = base_game();
        let mut base = inst(1, &["T-B4"]);
        base.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(base);
        g.players[0].hand = vec!["EX8-014".into()];
        g.players[0].deck = vec!["T-B4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-F8"])); // 8000 — deletable IF the gate opened
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),    // yes, suspend 1 Digimon
                Answer::Iids(vec![1]), // …SELF — but it can't suspend
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the suspend was blocked — MasterTyrannomon is still unsuspended"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤8000 foe survived: the gate read the real (unsuspended) state"
        );
    }

    #[test]
    fn inherited_security_attack_plus_1() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = base_game();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX8-014", "T-TOP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "inherited ＜Security A. +1＞ live while buried under a host"
        );
    }
}
