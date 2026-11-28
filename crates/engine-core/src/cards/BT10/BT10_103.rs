//! BT10-103 Gran del Sol（グラン・デル・ソル） — Green Option, play cost 8.
//! Effect: When you would use this card, if you have 2 or more suspended green Digimon in play, reduce
//!         the cost by 2.
//!         [Main] Suspend 1 of your opponent's Digimon. Then, return 1 of your opponent's suspended
//!         Digimon to the bottom of its owner's deck.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//! - `play_cost_mods`: −2 while the controller has 2+ SUSPENDED green field Digimon (a board read in
//!   the `PlayCostMod` closure).
//! - `[Main]` / `[Security]` share ONE run:
//!   1. suspend 1 opponent Digimon (`Op::Suspend`).
//!   2. "Then, return 1 of your opponent's SUSPENDED Digimon to the bottom of its owner's deck"
//!      (`Op::ReturnToDeckBottom`, `Filter::opponent_digimon().suspended(true)`). Q2037: the returned
//!      one need not be the one just suspended — but since the just-suspended one is now suspended,
//!      it IS a candidate too. The two targets are independent picks.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_103::RETURN_PICK;
use crate::decision::prompt::catalog::bt10_103::SUSPEND_PICK;

/// `play_cost_mods`: −2 while the controller has 2+ SUSPENDED green field Digimon.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let count = pctx
        .game
        .battle(pctx.controller)
        .filter(|inst| {
            inst.suspended()
                && top_card_def(pctx.game, pctx.registry, inst.iid())
                    .is_some_and(|d| d.is_digimon() && d.has_color(Color::Green))
        })
        .count();
    if count >= 2 { 2 } else { 0 }
}

fn main_gran(ctx: &Ctx) -> RunResult {
    // 1. suspend 1 opponent Digimon.
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return return_one_suspended(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid }],
        |ctx, _applied| return_one_suspended(ctx),
    ))
}

/// "Then, return 1 of your opponent's suspended Digimon to the bottom of its owner's deck." Read on
/// the post-suspend board (§15-1-2 written order, §15-8-3-7), so the Digimon just suspended is
/// offered and one whose suspend was blocked is not.
fn return_one_suspended(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-103",
    name: "グラン・デル・ソル",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(8),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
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
                "[Main] Suspend 1 of your opponent's Digimon. Then, return 1 of your opponent's suspended Digimon to the bottom of its owner's deck.",
                "【メイン】相手のデジモン1体をレストさせる。その後、レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【主要】使對方1隻數碼寶貝休息。之後，將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，将对方1只处于休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_gran(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_gran(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // play_cost_mods: −2 with 2 suspended green Digimon.
    #[test]
    fn cost_reduced_with_two_suspended_green() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T-GRN", true));
        g.players[0].battle.push(inst(2, "T-GRN", true));
        let reduction = |g: &Game, reg: &Registry| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g, &reg), 2);
        // Only 1 suspended → no reduction.
        if let Some(i) = g.players[0].battle.get_mut(1) {
            i.suspended = false;
        }
        assert_eq!(reduction(&g, &reg), 0);
    }

    // Regression: "2 or more suspended green Digimon" counts CURRENT colour — two
    // suspended printed-red Digimon an effect made green (§2-2 gained colour, Q1728) ARE green,
    // so the use cost drops by 2. Asserted on memory after a real `UseOption`. (The printed read
    // counted 0 and charged the full 8.)
    #[test]
    fn use_cost_reduced_by_suspended_digimon_that_are_green_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-103".into()];
        g.players[0].battle.push(inst(1, "T-GRN", false)); // §4-22 colour source (unsuspended)
        for iid in [2, 3] {
            let mut i = inst(iid, "T-FOE", true); // printed RED, suspended
            i.buffs_mut().push(Buff::rule(
                BuffKind::AddColor(Color::Green),
                crate::DurationData::Permanent,
            ));
            g.players[0].battle.push(i);
        }
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            10 - (8 - 2),
            "both suspended Digimon are green NOW ⇒ printed 8 − 2 paid"
        );
    }

    // The "Then" reads the post-suspend board: the opponent's ONLY Digimon starts unsuspended, and
    // this effect's own first half is what makes it a legal return target. Reverting the two-step
    // split leaves the return pick reading the pre-suspend board, so it offers nothing.
    #[test]
    fn the_return_sees_the_digimon_its_own_suspend_made_legal() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-103".into()];
        g.players[0].battle.push(inst(1, "T-GRN", false)); // §4-22 colour
        g.players[1].battle.push(inst(10, "T-FOE", false)); // the only opponent Digimon
        let deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut return_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let is_return = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == RETURN_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_return {
                        return_offered = true;
                        assert_eq!(
                            options,
                            vec![10],
                            "the just-suspended Digimon is the candidate"
                        );
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(return_offered, "the Then clause asked for a return target");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Digimon this effect suspended went to the deck bottom"
        );
        assert_eq!(c.players[1].deck.len(), deck_before + 1);
    }

    // [Main]: suspend 1 opponent, then return an already-suspended opponent Digimon to deck bottom.
    #[test]
    fn main_suspends_then_returns_suspended() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-103".into()];
        g.players[0].battle.push(inst(1, "T-GRN", false)); // §4-22 colour
        g.players[1].battle.push(inst(10, "T-FOE", false)); // the suspend target
        g.players[1].battle.push(inst(11, "T-FOE", true)); // already suspended → return target (Q2037)
        let deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            // Both windows offer opponent Digimon, so disambiguate by the per-card label.
            let is_return = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == RETURN_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if is_return => {
                    // The return window reads the post-suspend board, so iid 10 is in it too;
                    // name the one that was already suspended.
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10) && options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "10 suspended"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "11 returned"
        );
        assert_eq!(
            c.players[1].deck.len(),
            deck_before + 1,
            "returned to the deck bottom"
        );
    }

    // [Security]: runs the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-GRN", false));
        g.players[1].battle.push(inst(10, "T-FOE", true)); // already suspended
        g.players[0].security = vec!["BT10-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        // The [Security] suspended (then could return) the lone opponent Digimon.
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_none_or(|i| i.suspended),
            "[Security] suspended the opponent Digimon (or returned it)"
        );
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real use — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        static COST_CARRIER: CardDef = CardDef {
            number: "T-CCAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &COST_CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-103".into()];
        g.players[0].battle.push(inst(1, "T-CCAR", true));
        g.players[0].battle.push(inst(2, "T-CCAR", true));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (8 - 2), "printed 8 − 2 paid");
    }
}
