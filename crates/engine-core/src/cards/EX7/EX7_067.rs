//! EX7-067 Summon Frost（サモンフロスト） — Blue Option, play cost 5.
//! [Effect]
//!   [Main] Trash the top 2 digivolution cards of all of your opponent's Digimon. If this effect
//!     didn't trash, you may play 1 level 4 or lower Digimon card with the [Ice-Snow] trait from your
//!     hand without paying the cost. Then, until the end of your opponent's turn, none of their Digimon
//!     with no digivolution cards can attack.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effects.
//! Whole-side period restrictions re-read recipients (§15-11-2-2/3).

use crate::cards::prelude::*;

/// The play payoff: a level-≤4 Digimon with the [Ice-Snow] trait.
fn ice_snow_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(4)
        && crate::card_query::catalog::ex7_067::TRAIT_EXACT_1.matches(&d)
}

fn after_trash(ctx: &Ctx, didnt_trash: bool) -> RunResult {
    if didnt_trash
        && let Some(play) = pick_free_play_from_zones_step(ctx, &[Zone::Hand], ice_snow_le4)?
    {
        return Ok(Outcome::then_sequence(vec![play], |ctx, _| {
            lock_no_digivolution(ctx)
        }));
    }
    lock_no_digivolution(ctx)
}

// Q3870: the attack restriction applies even when the optional play is declined.
fn lock_no_digivolution(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Attack),
        max_digivolution_cards: Some(0),
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

fn main_body(ctx: &Ctx) -> RunResult {
    let trashes: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Top {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        count: 2,
    })
    .into_ops();
    if trashes.is_empty() {
        // No opponent Digimon: nothing to trash ⇒ "didn't trash".
        return after_trash(ctx, true);
    }
    Ok(Outcome::then_sequence(trashes, |ctx, applied| {
        after_trash(ctx, !applied.trashed_any_dv())
    }))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-067",
    name: "サモンフロスト",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash the top 2 digivolution cards of all of your opponent's Digimon. If this effect didn't trash, you may play 1 level 4 or lower Digimon card with the [Ice-Snow] trait from your hand without paying the cost. Then, until the end of your opponent's turn, none of their Digimon with no digivolution cards can attack.",
                "【メイン】相手のデジモン全ての進化元を上から2枚破棄する。この効果で破棄しなかったなら、自分の手札から、特徴に「氷雪型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。その後、相手のターン終了まで、進化元を持たない相手のデジモン全てはアタックできない。",
                "【主要】從最上面廢除對方全數數碼寶貝的進化元卡2張。若以此效果沒有廢除進化元卡，從我方手牌中，1張擁有「冰雪型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。之後，在對方回合結束前，對方未持有進化元的數碼寶貝全數無法攻擊。",
                "【主要】丢弃对方所有数码宝贝最上方的2张进化源。若通过此效果没有丢弃，则可以从我方的手牌中，不支付费用登场1张拥有“冰雪型”特征且等级不高于Lv.4的数码宝贝卡牌。此后，直到对方的回合结束为止，对方所有没有进化源的数码宝贝无法攻击。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ICE3: CardDef = CardDef {
        number: "T-ICE3",
        name: "Ice3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: trashes the top 2 dv cards of each opponent Digimon; a Digimon with dv cards is NOT
    // eligible for the "if didn't trash" play. A now-0-dv Digimon gets the attack lock.
    #[test]
    fn main_trashes_top2_dv_and_locks_no_dv_attackers() {
        let reg = Registry::new(vec![&CARD, &TOP, &UNDER, &ICE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX7-067".into(), "T-ICE3".into()];
        // A Blue breeding Digimon satisfies the § option-use colour requirement (breeding is
        // read too), without adding a T-ICE3 to the BATTLE area (the "no Ice-Snow played" assertion).
        g.players[0].breeding.push(inst(31, &["T-ICE3"]));
        // opp iid 20: 2 dv cards (both trashed → 0 after → locked). iid 21: 0 dv (already no dv → locked).
        g.players[1].battle.push(inst(20, &["T-U", "T-U", "T-TOP"]));
        g.players[1].battle.push(inst(21, &["T-TOP"]));
        let mut e = Engine::new(g, &reg);
        // Someone HAD dv cards → the "if didn't trash" play must NOT be offered.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("the opponent HAD dv cards → the play must not be offered")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp20 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("iid 20");
        assert_eq!(
            opp20.stack().len(),
            1,
            "the 2 dv cards were trashed (only the top remains)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the now-0-dv Digimon can't attack"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 21)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the already-0-dv Digimon can't attack"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ICE3")),
            "no Ice-Snow played"
        );
    }

    // Q3870: successful optional play does not skip the independent restriction.
    #[test]
    fn no_dv_offers_play_and_still_locks() {
        let reg = Registry::new(vec![&CARD, &TOP, &ICE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX7-067".into(), "T-ICE3".into()];
        // Blue breeding Digimon → § option-use colour requirement (kept off the battle area).
        g.players[0].breeding.push(inst(31, &["T-ICE3"]));
        g.players[1].battle.push(inst(20, &["T-TOP"])); // 0 dv cards → "didn't trash"
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the play
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    saw_gate = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the 'if didn't trash' play was offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ICE3")),
            "the ≤Lv.4 [Ice-Snow] was played for free"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "Q3870: the attack lock STILL applies even though the play branch ran"
        );
    }

    // Failed trash permits play; only Digimon with no digivolution cards are restricted.
    #[test]
    fn a_blocked_trash_offers_the_play_and_locks_only_true_no_dv() {
        static GUARDED: CardDef = CardDef {
            number: "T-GUARD",
            name: "Guardmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DigivolutionTrashByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &UNDER, &ICE3, &GUARDED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX7-067".into(), "T-ICE3".into()];
        g.players[0].breeding.push(inst(31, &["T-ICE3"]));
        g.players[1]
            .battle
            .push(inst(20, &["T-U", "T-U", "T-GUARD"])); // 2 dv, guarded
        g.players[1].battle.push(inst(21, &["T-TOP"])); // 0 dv
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    saw_gate = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the trash was blocked ⇒ 'if this effect didn't trash' play offered"
        );
        let c = e.committed();
        let opp20 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("iid 20");
        assert_eq!(
            opp20.stack().len(),
            3,
            "the guarded stack kept its dv cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ICE3")),
            "the ≤Lv.4 [Ice-Snow] was played for free"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "a Digimon that still has dv cards is not locked"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 21)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "Q3870: the 0-dv Digimon is locked regardless"
        );
    }

    #[test]
    fn declining_play_still_locks_the_opponent() {
        let reg = Registry::new(vec![&CARD, &TOP, &ICE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.players[0].hand = vec!["EX7-067".into(), "T-ICE3".into()];
        g.players[0].breeding.push(inst(31, &["T-ICE3"]));
        g.players[1].battle.push(inst(20, &["T-TOP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("play gate").prompt.label.as_ref(),
            Some(GATED_PLAY_PICK_PROMPT.text())
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, ["T-ICE3"]);
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Attack))
        );
    }

    // [Security]: activates the [Main] effects (the mass trash + lock).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &TOP, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-U", "T-U", "T-TOP"])); // attacker w/ 2 dv cards
        g.players[0].security = vec!["EX7-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // The attacker's 2 dv cards were trashed by the [Security] body.
        let atk = c.players[1].battle.iter().find(|i| i.iid == 1);
        assert!(
            atk.is_some_and(|i| i.stack().len() == 1),
            "[Security] trashed the attacker's dv cards"
        );
    }
}
