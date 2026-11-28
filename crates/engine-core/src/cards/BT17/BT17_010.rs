//! BT17-010 Growlmon（グラウモン） — Red Digimon / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Dark Dragon].
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: [When Digivolving] Delete 1 of your opponent's Digimon with 4000 DP or less. If this
//!         effect didn't delete, this Digimon gets +3000 DP for the turn.
//! Inherited: [All Turns] While you have 0 or less memory, add 2000 to this Digimon's DP-based
//!            deletion effects' maximums.
//! Q&A:
//!   Q2718: with a valid ≤4000 target you MUST choose it (you can't decline to get +3000).
//!   Q2719: you MAY target a can't-be-deleted opponent — the delete then fails and "if this effect
//!          didn't delete" grants +3000 DP.
//!   Q2720/Q2721/Q2722 = the BT17-008 inherited cap mechanics (≤0 memory = your side 0..=10, numeric
//!          DP-based deletion only).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_010::DELETE_PICK;

fn when_digivolving_delete_or_buff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cap = CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus());
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?;
    // "If this effect didn't delete, this Digimon gets +3000 DP for the turn." — read from the
    // applied report (Q2719).
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 3000,
            duration: Duration::ThisTurn,
        }]))
    })
}

fn inherited_cap_bonus_condition(pctx: &PersistentCtx) -> bool {
    crate::memory_from(pctx.game, pctx.controller) <= 0
}

pub static CARD: CardDef = CardDef {
    number: "BT17-010",
    name: "グラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Delete 1 of your opponent's Digimon with 4000 DP or less. If this effect didn't delete, this Digimon gets +3000 DP for the turn.",
            "【進化時】DP4000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、ターン終了まで、このデジモンをDP+3000。",
            "【進化時】消滅對方1隻DP值4000以下的數碼寶貝。若以此效果沒有消滅數碼寶貝，在回合結束前，此數碼寶貝的DP值+3000。",
            "【进化时】消灭对方1只DP不高于4000的数码宝贝。若通过此效果没有消灭，则直到回合结束为止，此数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_delete_or_buff(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_cap_bonus_condition,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 2000,
                scope: DpDeletionCapScope::ThisDigimon,
            }],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "Growmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE4K: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000), // ≤4000 (deletable)
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE6K: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000), // >4000 (not deletable)
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn digivolve_game(opp: &[&str]) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &SOURCE, &FOE4K, &FOE6K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // >0 → no cap bonus
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT17-010".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        for (i, c) in opp.iter().enumerate() {
            g.players[1]
                .battle
                .push(on_field(10 + i as crate::Iid, &[c]));
        }
        (g, reg)
    }

    // [When Digivolving]: delete the ≤4000 opponent; the 6000 is not a candidate.
    #[test]
    fn digivolving_deletes_le_4000() {
        let (g, reg) = digivolve_game(&["T-F4", "T-F6"]);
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤4000 foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤4000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 6000 foe survives"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000,
            "deleted → no +3000 buff (printed DP only)"
        );
    }

    // [When Digivolving]: no ≤4000 target → "didn't delete" → this Digimon gets +3000 DP this turn.
    #[test]
    fn no_target_buffs_self_3000() {
        let (g, reg) = digivolve_game(&["T-F6"]); // only a 6000 foe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut picks = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseDigimon { .. }
            ) {
                picks += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(picks, 0, "no ≤4000 target → no delete pick");
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000,
            "5000 + 3000 (didn't delete)"
        );
    }

    // (Q2719): the only ≤4000 target can't be deleted by effects — the pick is still
    // mandatory (Q2718), the deletion is prevented, and "this effect didn't delete" is read from
    // the applied report ⇒ +3000 DP.
    #[test]
    fn fallback_buffs_self_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT17-010".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(on_field(10, &["T-IMM"])); // 4000 ⇒ eligible, but immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune ≤4000 foe is still offered");
                    saw_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_pick,
            "the delete pick is mandatory even though the target is immune"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000,
            "Q2719: the target was chosen but not deleted ⇒ 5000 + 3000"
        );
    }

    // Inherited cap bonus widens the reach: at ≤0 memory with a buried Growlmon provider, the cap is
    // 4000 + 2000 = 6000, so a 6000-DP opponent becomes deletable.
    #[test]
    fn cap_bonus_at_zero_memory_reaches_6000() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &FOE6K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -1; // ≤0 → +2000 cap
        g.next_iid = 30;
        // A Growlmon BURIED under the source = a live [All Turns] provider on p0's board.
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-010", "T-SRC"]));
        g.players[0].hand = vec!["BT17-010".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(on_field(10, &["T-F6"])); // 6000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_6000 = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&10) {
                        saw_6000 = true;
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_6000, "≤0 memory cap bonus made the 6000 foe deletable");
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the 6000 foe deleted"
        );
    }
}
