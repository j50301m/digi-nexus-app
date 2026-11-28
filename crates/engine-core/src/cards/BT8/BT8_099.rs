//! BT8-099 Giga Death（ギガデス） — Blue/Green Option, play cost 9.
//! Effect: [Main] Suspend 1 of your opponent's Digimon. Then, place up to 10 of your opponent's
//!         suspended Digimon at the bottom of their owners' decks in any order.
//! Inherited: (none)
//! Security: [Security] Suspend 1 of your opponent's Digimon. Then, return 1 of your opponent's
//!           suspended Digimon to the bottom of its owner's deck.
//!
//! Whole-card ownership. Boxes:
//! - effect[0] `[Main]` (`ActiveAt::Hand`):
//!   1. "Suspend 1 of your opponent's Digimon" — a single labeled pick → `Op::Suspend`.
//!   2. "place up to 10 of your opponent's suspended Digimon at the bottom of their owners' decks" —
//!      a label-only mass pick (`min=0, max=10`) over the opponent's SUSPENDED Digimon (re-read AFTER
//!      step 1, so the just-suspended one is eligible), each → `Op::ReturnToDeckBottom`. "up to 10" /
//!      "any number" ⇒ NOT gated; the empty set is legal.
//! - effect[1] `[Security]`: same suspend, then "return 1 … suspended Digimon to the bottom of its
//!   owner's deck" — a single labeled pick (not a mass) → `Op::ReturnToDeckBottom`.
//!
//! The Suspend is applied before reading the actual suspended pool. Main's optional 0..10 and
//! Security's mandatory 1..1 selections keep their separate prompts and bounds.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_099::RETURN_MASS_PICK;
use crate::decision::prompt::catalog::bt8_099::RETURN_ONE_PICK;
use crate::decision::prompt::catalog::bt8_099::SUSPEND_PICK;

fn main_giga_death(ctx: &Ctx) -> RunResult {
    suspend_then_return(ctx, 0, 10, &RETURN_MASS_PICK)
}

fn security_giga_death(ctx: &Ctx) -> RunResult {
    suspend_then_return(ctx, 1, 1, &RETURN_ONE_PICK)
}

fn suspend_then_return(ctx: &Ctx, min: u8, max: u8, prompt: &'static PromptRef) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SUSPEND_PICK,
    )? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            move |ctx, _| return_suspended(ctx, min, max, prompt),
        )),
        None => return_suspended(ctx, min, max, prompt),
    }
}

fn return_suspended(ctx: &Ctx, min: u8, max: u8, prompt: &PromptRef) -> RunResult {
    let suspended = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    let chosen = ctx.pick_from_iids_prompt(suspended, min, max, prompt)?;
    Ok(Outcome::Sequence(
        Simultaneous::ReturnToDeck {
            targets: chosen,
            top: false,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-099",
    name: "ギガデス",
    card_type: CardType::Option,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(9),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 1 of your opponent's Digimon. Then, return 1 of your opponent's suspended Digimon to the bottom of its owner's deck.",
                "【セキュリティ】相手のデジモン1体をレストさせる。その後、レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【安全區】使對方1隻數碼寶貝休息。之後，將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【安防】将对方的1只数码宝贝转换为休息状态。此后，将对方1只处于休息状态的数码宝贝放回到其卡组最下方。",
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
                "[Main] Suspend 1 of your opponent's Digimon. Then, place up to 10 of your opponent's suspended Digimon at the bottom of their owners' decks in any order.",
                "【メイン】相手のデジモン1体をレストさせる。その後、レスト状態の相手のデジモン10体までを好きな順番でデッキの下に戻す。",
                "【主要】使對方1隻數碼寶貝休息。之後，將對方至多10隻休息狀態的數碼寶貝依任意順序放回卡組下面。",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，将对方最多10只处于休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_giga_death(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_giga_death(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Its colours are BT8-099's own, and that is the point: §4-22 asks for EVERY colour the
    // Option prints, so one two-coloured Digimon is what lets this card be used at all. It was
    // "BlueRedmon" until 2026-08-22 — named after the card's colours back when the crawler had
    // them as Blue/Red. The printed card is Blue/Green.
    static BG: CardDef = CardDef {
        number: "T-BG",
        name: "BlueGreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // [Main]: suspend 1 opponent (iid 10), then place TWO suspended opponents (10 just-suspended +
    // 11 already-suspended) on the bottom of their owner's deck.
    #[test]
    fn main_suspends_then_returns_suspended_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &BG, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-BG", false));
        g.players[0].hand = vec!["BT8-099".into()];
        g.players[1].battle.push(inst(10, "T-OPP", false)); // unsuspended → suspended by step 1
        g.players[1].battle.push(inst(11, "T-OPP", true)); // already suspended
        g.players[1].battle.push(inst(12, "T-OPP", false)); // stays unsuspended → NOT eligible for step 2
        g.players[1].deck = vec!["T-OPP".into()]; // a non-empty deck so the bottom-return is observable
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // First ChooseDigimon with min=1,max=1 → the suspend (pick 10).
                DecisionKind::ChooseDigimon { min: 1, max: 1, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                // The mass pick (min 0) → return the two suspended ones (10 + 11). 12 is not offered.
                DecisionKind::ChooseDigimon {
                    options, min: 0, ..
                } => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .suspended
                    );
                    assert!(
                        options.contains(&10) && options.contains(&11) && !options.contains(&12),
                        "only suspended opponents are eligible (10 just-suspended, 11 already)"
                    );
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10, 11]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "10 returned to deck"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "11 returned to deck"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "12 (unsuspended) stays"
        );
        // Two cards landed at the deck bottom (index 0..2 are the returned tops, in pick order).
        assert!(
            c.players[1].deck.len() >= 3,
            "two returned + original deck card"
        );
    }

    // [Main]: the mass step is "up to 10" — choosing NONE is legal (only the suspend happens).
    #[test]
    fn main_mass_step_empty_is_legal() {
        let reg = Registry::new(vec![&CARD, &BG, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-BG", false));
        g.players[0].hand = vec!["BT8-099".into()];
        g.players[1].battle.push(inst(10, "T-OPP", false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { min: 1, max: 1, .. } => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])), // none
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let t = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert!(
            t.suspended,
            "10 was suspended but NOT returned (empty mass pick)"
        );
    }

    // [Security]: suspend 1, then return exactly 1 suspended to the deck bottom.
    #[test]
    fn security_suspends_then_returns_one() {
        let reg = Registry::new(vec![&CARD, &BG, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-BG", false)); // p1 attacker
        g.players[0].security = vec!["BT8-099".into()];
        g.players[1].battle.push(inst(10, "T-OPP", false)); // suspended by step 1, then returned
        g.players[1].deck = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] returned the suspended Digimon"
        );
    }
}
