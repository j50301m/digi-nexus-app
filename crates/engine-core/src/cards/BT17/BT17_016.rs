//! BT17-016 Gallantmon（デュークモン） — digimon / red / Lv.6 / DP 11000 / play 11 / Mega / Virus / [Holy Warrior]·[Royal Knight].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: 【進化時】【アタック時】DP8000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のターン終了まで、このデジモンをDP+3000し、≪ブロッカー≫を得る。【自分のターン】メモリーが0以下の間、このデジモンは相手の効果を受けない。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_016::DELETE_PICK;

fn delete_or_buff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?;
    // "If this effect didn't delete, this Digimon gets +3000 DP and gains ＜Blocker＞ until the
    // end of your opponent's turn." — read from the applied report (Q2745).
    delete_or_else(ctx, target, move |ctx| {
        Ok(Outcome::Sequence(vec![
            Op::ModifyDp {
                iid: me.clone(),
                delta: 3000,
                duration: until_their_turn_end(ctx),
            },
            Op::GrantKeyword {
                targets: vec![me],
                keyword: Kw::Blocker,
                duration: until_their_turn_end(ctx),
            },
        ]))
    })
}

/// `[Your Turn]` while you have 0 or less memory → not affected by your opponent's effects. Reads
/// only the static memory counter, so it can't recurse → `DpAndKeyword` (BT15-047 idiom).
fn while_low_memory_immune_condition(pctx: &PersistentCtx) -> bool {
    crate::memory_from(pctx.game, pctx.controller) <= 0
}

pub static CARD: CardDef = CardDef {
    number: "BT17-016",
    name: "デュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving] [When Attacking]",
            "【進化時】【アタック時】",
            "【進化時】【攻擊時】",
            "【进化时】【攻击时】",
        )),
        text: PromptText::new(
            "[When Digivolving] [When Attacking] Delete 1 of your opponent's Digimon with 8000 DP or less. If this effect didn't delete, this Digimon gets +3000 DP and gains ＜Blocker＞ until the end of your opponent's turn.",
            "【進化時】【アタック時】DP8000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のターン終了まで、このデジモンをDP+3000し、≪ブロッカー≫を得る。",
            "【進化時】【攻擊時】消滅對方1隻DP值8000以下的數碼寶貝。若以此效果沒有消滅數碼寶貝，在對方回合結束前，此數碼寶貝的DP值+3000、並獲得《格擋》。",
            "【进化时】【攻击时】消灭对方1只DP不高于8000的数码宝贝。若通过此效果没有消灭，则直到对方的回合结束为止，此数码宝贝的DP+3000，并获得《阻挡者》效果。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_or_buff(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_or_buff(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: while_low_memory_immune_condition,
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE8K: CardDef = CardDef {
        number: "T-F8",
        name: "Foe8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // ≤8000 (deletable)
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE9K: CardDef = CardDef {
        number: "T-F9",
        name: "Foe9mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000), // >8000 (not deletable)
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with a ≤8000 target → delete it (Q2744: mandatory, no +3000/Blocker).
    #[test]
    fn digivolving_deletes_le_8000() {
        let reg = Registry::new(vec![&CARD, &SOURCE5, &FOE8K, &FOE9K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT17-016".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-F8"])); // ≤8000
        g.players[1].battle.push(inst(11, &["T-F9"])); // >8000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤8000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            ">8000 survives"
        );
        // No self-buff when a delete happened.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "no +3000 (the delete fired)"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Blocker),
            "no ＜Blocker＞ (the delete fired)"
        );
    }

    // [When Digivolving] with NO ≤8000 target → +3000 DP and ＜Blocker＞.
    #[test]
    fn digivolving_no_target_buffs_self() {
        let reg = Registry::new(vec![&CARD, &SOURCE5, &FOE9K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT17-016".into()];
        g.players[0].deck = vec!["T-S5".into()];
        g.players[1].battle.push(inst(11, &["T-F9"])); // only a >8000 foe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000 + 3000,
            "+3000 DP (no delete)"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "gained ＜Blocker＞ (no delete)"
        );
    }

    // (Q2745): the only ≤8000 target can't be deleted by effects — the pick is still
    // mandatory (Q2744), the deletion is prevented, and "this effect didn't delete" is read from
    // the applied report ⇒ +3000 DP and ＜Blocker＞.
    #[test]
    fn fallback_buffs_self_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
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
        let reg = Registry::new(vec![&CARD, &SOURCE5, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT17-016".into()];
        g.players[0].deck = vec!["T-S5".into()];
        g.players[1].battle.push(inst(10, &["T-IMM"])); // 8000 ⇒ eligible, but immune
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
                    assert_eq!(options, vec![10], "the immune ≤8000 foe is still offered");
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
            11000 + 3000,
            "Q2745: the target was chosen but not deleted ⇒ +3000 DP"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "Q2745: the target was chosen but not deleted ⇒ ＜Blocker＞"
        );
    }

    // [Your Turn] persistent: at ≤0 memory the Digimon is immune to opponent's effects; >0 it is not.
    #[test]
    fn immune_only_at_zero_or_less_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-016"]));
        g.memory = 3; // >0 → not immune
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, false);
        let high = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !high.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            ">0 memory → not immune"
        );
        g.memory = 0; // 0 → immune
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, true);
        let zero = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            zero.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "0 or less memory → immune to opponent's effects"
        );
    }

    // box1 [When Attacking] (same delete-or-buff body as box0): a ≤8000 target exists → delete it.
    #[test]
    fn when_attacking_deletes_le_8000() {
        let reg = Registry::new(vec![&CARD, &FOE8K, &FOE9K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-016"]));
        g.players[1].battle.push(inst(10, &["T-F8"])); // ≤8000
        g.players[1].battle.push(inst(11, &["T-F9"])); // >8000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤8000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            ">8000 survives"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "no +3000 (the delete fired)"
        );
    }
}
