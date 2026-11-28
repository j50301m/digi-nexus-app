//! BT17-008 Guilmon（ギルモン） — Red Digimon / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Reptile].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [Your Turn] [Once Per Turn] When one of your [Calumon] or Tamers with [Takato Matsuki] in
//!         their name is played, delete 1 of your opponent's Digimon with 3000 DP or less. If this
//!         effect didn't delete, gain 1 memory.
//! Inherited: [All Turns] While you have 0 or less memory, add 2000 to this Digimon's DP-based
//!            deletion effects' maximums.
//! Q&A:
//!   Q2710: with a valid ≤3000 target you MUST choose it (you can't decline to gain the memory).
//!   Q2711: you MAY target an opponent Digimon that can't be deleted (e.g. delete-immune) — the
//!          delete then fails, and "if this effect didn't delete" gains 1 memory.
//!   Q2712: "while you have 0 or less memory" = your memory at 0..=10 on the opponent's side, read
//!          when a DP-based deletion effect activates.

use crate::card_query::catalog::bt17_008 as query;

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_008::DELETE_PICK;

/// "1 of your opponent's Digimon with 3000 DP or less" — the cap is 3000 + the controller's live
/// DP-deletion-cap bonus (Q2712 / BT9 M1). A valid ≤cap target → MANDATORY pick (Q2710); "if this
/// effect didn't delete" is read from the applied report (Q2711) → +1 memory.
fn delete_or_gain(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus());
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?;
    delete_or_else(ctx, target, move |ctx| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    })
}

/// `[Your Turn]` Digimon-play box: a [Calumon] Digimon was played by you.
fn on_calumon_digimon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        let named = common::top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1));
        if !named {
            return false;
        }
        true
    })
}

/// `[Your Turn]` Tamer-play box: a [Calumon] OR [Takato Matsuki]-named Tamer was played by you.
fn on_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        let named = common::top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
            d.matches_name(&query::NAME_EXACT_1) || d.matches_name(&query::NAME_CONTAINS_2)
        });
        if !named {
            return false;
        }
        true
    })
}

fn inherited_cap_bonus_condition(pctx: &PersistentCtx) -> bool {
    // "While you have 0 or less memory" (Q2712: the controller's memory ≤ 0 on their side). Read
    // recursion-safely off the game memory normalised to the controller's perspective.
    crate::memory_from(pctx.game, pctx.controller) <= 0
}

static REACTION: EffectBox = EffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: Some(EffectCondition::AtTrigger(|ctx| {
        on_calumon_digimon_played_trigger(ctx) || on_tamer_played_trigger(ctx)
    })),
    run: |ctx| delete_or_gain(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-008",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When one of your [Calumon] or Tamers with [Takato Matsuki] in their name is played, delete 1 of your opponent's Digimon with 3000 DP or less. If this effect didn't delete, gain 1 memory.",
            "【自分のターン】[ターンに1回]自分の「クルモン」か名称に「松田啓人」を含む自分のテイマーが登場したとき、DP3000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、メモリー+1。",
            "【我方回合】［每回合1次］我方的「古樂獸」或我方名稱包含「松田啟人」的馴獸師登場時，消滅對方1隻DP值3000以下的數碼寶貝。若以此效果沒有消滅數碼寶貝，記憶體+1。",
            "【我方的回合】[每回合1次]当我方的“古乐兽”或我方名称中包含“松田启人”的驯兽师登场时，消灭对方1只DP不高于3000的数码宝贝。若通过此效果没有消灭，则内存值+1。",
        ),
    }],
    effects: &[
        REACTION.at(When::WhenPlayed),
        REACTION.at(When::WhenTamerPlayed),
    ],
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

    static CALUMON_T: CardDef = CardDef {
        number: "T-CALU",
        name: "クルモン",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OTH",
        name: "李健良",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE3K: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // ≤3000 (deletable)
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE5K: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // >3000 (not deletable)
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: playing a [Calumon] Tamer deletes the ≤3000 opponent (the 5000 is not offered).
    #[test]
    fn calumon_tamer_play_deletes_le_3000() {
        let reg = Registry::new(vec![&CARD, &CALUMON_T, &FOE3K, &FOE5K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // >0 → no cap bonus
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT17-008"]));
        g.players[0].hand = vec!["T-CALU".into()];
        g.players[1].battle.push(on_field(10, &["T-F3"]));
        g.players[1].battle.push(on_field(11, &["T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤3000 foe"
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
            "the ≤3000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 5000 foe survives"
        );
    }

    // [Your Turn]: no ≤3000 opponent at all → "this effect didn't delete" → gain 1 memory.
    #[test]
    fn no_target_gains_memory() {
        let reg = Registry::new(vec![&CARD, &CALUMON_T, &FOE5K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT17-008"]));
        g.players[0].hand = vec!["T-CALU".into()];
        g.players[1].battle.push(on_field(11, &["T-F5"])); // only a 5000 foe (no ≤3000 target)
        let mut e = Engine::new(g, &reg);
        // Control: the SAME Calumon-Tamer play with NO Guilmon on board (isolates the +1).
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 3;
        g2.memory = 5;
        g2.next_iid = 30;
        g2.players[0].hand = vec!["T-CALU".into()];
        g2.players[1].battle.push(on_field(11, &["T-F5"]));
        let reg2 = Registry::new(vec![&CARD, &CALUMON_T, &FOE5K]);
        let mut picks = 0;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseDigimon { .. }
            ) {
                picks += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            picks, 0,
            "no ≤3000 target → no delete pick (the fallback gains memory)"
        );
        let with_guilmon = crate::memory_from(e.committed(), 0);
        let mut e2 = Engine::new(g2, &reg2);
        let mut r2 = e2.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r2 == StepResult::AwaitDecision {
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        let without_guilmon = crate::memory_from(e2.committed(), 0);
        assert_eq!(
            with_guilmon,
            without_guilmon + 1,
            "the didn't-delete fallback gained exactly +1 memory"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the 5000 foe survives"
        );
    }

    // (Q2711): the only ≤3000 target can't be deleted by effects — the pick is still
    // mandatory (Q2710), the deletion is prevented, and "this effect didn't delete" is read from
    // the applied report ⇒ +1 memory.
    #[test]
    fn fallback_gains_memory_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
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
        let reg = Registry::new(vec![&CARD, &CALUMON_T, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT17-008"]));
        g.players[0].hand = vec!["T-CALU".into()];
        g.players[1].battle.push(on_field(10, &["T-IMM"])); // 3000 ⇒ eligible, but immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune ≤3000 foe is still offered");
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
        // 5 − 2 (the [Calumon] Tamer's play cost) + 1 (the didn't-delete fallback) = 4.
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "Q2711: the target was chosen but not deleted ⇒ +1 memory"
        );
    }

    // A non-qualifying Tamer ([Henry Wong]) does NOT trigger.
    #[test]
    fn non_qualifying_tamer_no_trigger() {
        let reg = Registry::new(vec![&CARD, &OTHER_TAMER, &FOE3K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT17-008"]));
        g.players[0].hand = vec!["T-OTH".into()];
        g.players[1].battle.push(on_field(10, &["T-F3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut picks = 0;
        while r == StepResult::AwaitDecision {
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseDigimon { .. }
            ) {
                picks += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(picks, 0, "a [Henry Wong] Tamer does not trigger");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "foe untouched"
        );
    }

    // Inherited PROVIDER (BT9 M1): buried as a digivolution card while the controller has ≤0 memory,
    // it contributes +2000 to the DP-deletion cap; at >0 memory it contributes nothing.
    #[test]
    fn inherited_cap_bonus_gated_on_memory() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.memory = -1; // ≤0 on the controller's side
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-008", "T-TOP"])); // Guilmon buried
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.iter().any(|m| matches!(
                m,
                Modifier::DpDeletionCapBonus {
                    amount: 2000,
                    scope: DpDeletionCapScope::ThisDigimon
                }
            )),
            "≤0 memory → +2000 cap bonus"
        );
        g.memory = 3; // >0
        let mods2 = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods2
                .iter()
                .any(|m| matches!(m, Modifier::DpDeletionCapBonus { .. })),
            ">0 memory → no cap bonus"
        );
    }

    // box0 [Your Turn] `When::WhenPlayed`: playing a [Calumon] DIGIMON (not the Tamer, which drives
    // box1 instead) deletes the ≤3000 opponent.
    #[test]
    fn calumon_digimon_play_deletes_le_3000() {
        static CALUMON_D: CardDef = CardDef {
            number: "T-CALUD",
            name: "クルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(2),
            dp: CardNumber::new(500),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CALUMON_D, &FOE3K, &FOE5K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // >0 → no cap bonus
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT17-008"]));
        g.players[0].hand = vec!["T-CALUD".into()];
        g.players[1].battle.push(on_field(10, &["T-F3"]));
        g.players[1].battle.push(on_field(11, &["T-F5"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤3000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 5000 foe survives"
        );
    }
    #[test]
    fn inherited_bonus_changes_which_digimon_is_deleted() {
        crate::persistent_test_support::assert_deletion_cap(&CARD, 2000);
    }
}
