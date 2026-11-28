//! ST17-12 Giant Missile（ジャイアントミサイル） — Green Option, play cost 8.
//! Effect: [Main] Suspend 1 of your opponent's Digimon. Then, return 1 of their suspended Digimon to
//!         the bottom of the deck. 1 of their Digimon can't unsuspend until the end of their turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - effect[1] `[Security]`: reuses the `[Main]` run (the controller is the defender; "your
//!   opponent" resolves to the attacker), then the Option is trashed normally (§13-1-8-4).
//!
//! References: §15-1-2, §15-15-5-3, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st17_12::RESTRICT_PROMPT;
use crate::decision::prompt::catalog::st17_12::RETURN_PROMPT;
use crate::decision::prompt::catalog::st17_12::SUSPEND_PROMPT;

fn main_effect(ctx: &Ctx) -> RunResult {
    // 1) "Suspend 1 of your opponent's Digimon."
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)?
    else {
        return return_one_suspended(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: t }],
        |ctx, _applied| return_one_suspended(ctx),
    ))
}

/// "Then, return 1 of their suspended Digimon to the bottom of the deck." Read on the post-suspend
/// board: §15-15-5-3 lets a Digimon be CHOSEN by the suspend without actually becoming suspended,
/// so the candidate set is asked of the board rather than predicted from the pick.
fn return_one_suspended(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    let Some(ret) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &RETURN_PROMPT)?
        .first()
        .cloned()
    else {
        return restrict_unsuspend(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ReturnToDeckBottom {
            iid: ret,
            top: false,
        }],
        |ctx, _applied| restrict_unsuspend(ctx),
    ))
}

/// "1 of their Digimon can't unsuspend until the end of their turn." — the last sentence, so it
/// chooses among the Digimon the return actually left on the field.
fn restrict_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(restrict_t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PROMPT)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: restrict_t,
        restriction: Restriction::Unsuspend,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-12",
    name: "ジャイアントミサイル",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(8),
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
                "[Security] Activate this card's [Main] effect.",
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
                "[Main] Suspend 1 of your opponent's Digimon. Then, return 1 of their suspended Digimon to the bottom of the deck. 1 of their Digimon can't unsuspend until the end of their turn.",
                "【メイン】相手のデジモン1体をレストさせる。その後、レスト状態の相手のデジモン1体をデッキの下に戻す。相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【主要】使對方1隻數碼寶貝休息。之後，將對方1隻休息狀態的數碼寶貝放回卡組下面。在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，将对方1只休息状态的数码宝贝放回到其卡组最下方。直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-G",
        name: "Greenfield",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // §15-15-5-3: a Digimon may be CHOSEN by the suspend and still not become suspended. The "Then"
    // reads the resolved board, so it offers nothing and the Digimon stays. Reverting the two-step
    // split unions the chosen target back in and it is deck-bottomed anyway.
    #[test]
    fn a_chosen_target_that_never_suspended_is_not_returned() {
        let reg = Registry::new(vec![&CARD, &OPP, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(4, &["T-G"]));
        g.players[0].hand = vec!["ST17-12".into()];
        let mut foe = stack_of(2, &["T-OPP"]); // the only opponent Digimon; it cannot be suspended
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut return_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == RETURN_PROMPT.en)
            {
                return_offered = true;
            }
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        assert!(
            !return_offered,
            "nothing became suspended, so the Then has no candidate"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the Digimon that never suspended stays on the field"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the last sentence still runs"
        );
    }

    #[test]
    fn main_suspends_returns_and_restricts() {
        let reg = Registry::new(vec![&CARD, &OPP, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(4, &["T-G"])); // §4-22: a green field card for the colour req
        g.players[0].hand = vec!["ST17-12".into()];
        // Two opponent Digimon: iid 2 (to suspend+return) and iid 3 (to restrict).
        g.players[1].battle.push(stack_of(2, &["T-OPP"]));
        g.players[1].battle.push(stack_of(3, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // Decisions in order: suspend pick (iid 2), return pick (iid 2 = the just-suspended),
        // restrict pick (iid 3). Each prompt carries its own card-authored [`PromptText`] so the UI
        // says exactly which of the three picks this is (— per-card prompts).
        let prompts = [&SUSPEND_PROMPT, &RETURN_PROMPT, &RESTRICT_PROMPT];
        let mut step = 0;
        while r == StepResult::AwaitDecision {
            assert_eq!(
                e.decision().and_then(|d| d.prompt.label.clone()),
                Some(prompts[step].text().clone()),
                "decision step {step} should carry its prompt"
            );
            r = match step {
                0 => e.answer_choice(Answer::Iids(vec![2])),
                1 => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Iids(vec![3])),
            };
            step += 1;
        }
        assert_eq!(step, 3, "all three noted picks ran");
        let c = e.committed();
        // iid 2 returned to the bottom of the opponent's deck (off the field).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "suspended Digimon returned to deck"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPP")
        );
        // iid 3 carries the can't-unsuspend restriction.
        assert!(
            crate::collect_modifiers(c, &reg, 3)
                .contains(&Modifier::Restrict(Restriction::Unsuspend))
        );
    }

    // box #1 [Security]: checked on the opponent's attack, the same three-step body runs against the
    // ATTACKING player's board (the security owner is the controller).
    #[test]
    fn security_suspends_returns_and_restricts_the_attacker_side() {
        let reg = Registry::new(vec![&CARD, &OPP, &GREEN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.players[1].battle.push(stack_of(2, &["T-OPP"])); // the attacker (suspend + return target)
        g.players[1].battle.push(stack_of(3, &["T-OPP"])); // the restrict target
        g.players[0].security = vec!["ST17-12".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut step = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    step += 1;
                    // steps 1 and 2 act on the attacker, step 3 restricts the other Digimon.
                    e.answer_choice(Answer::Iids(vec![if step >= 3 { 3 } else { 2 }]))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the attacker was suspended and returned to the deck bottom"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPP")
        );
        assert!(
            crate::collect_modifiers(c, &reg, 3)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the other opponent Digimon can't unsuspend"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the security card checked"
        );
    }
}
