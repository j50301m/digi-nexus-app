//! BT9-101 Ground Fang（グラウンドファング） — Green Option, play cost 8.
//! Effect: [Main] Return 1 of your opponent's suspended Digimon and 1 of their suspended Tamers to
//!         the bottom of their owners' decks.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Two boxes share ONE run (`[Security]` = "Activate this card's [Main]
//! effect", the BT8-106 reuse pattern):
//! - `[Main]` / `[Security]`: TWO independent labeled picks — (1) one opponent SUSPENDED Digimon
//!   (`Filter::opponent_digimon().suspended(true)`), (2) one opponent SUSPENDED Tamer (the
//!   opponent-side `card_type: Tamer` filter, also `.suspended(true)`) — each `Op::ReturnToDeckBottom`
//!   (ST9-05 / §4-7-8: the top card to the owner's deck bottom, under-cards + links trashed). Q1906:
//!   "activate as many as possible" — each clause is independent, so a missing target just skips that
//!   pick (no gate; both are mandatory when a target exists). Tamers live in the same `battle` Vec
//!   (the BT5-112 `card_type: Some(CardType::Tamer)` filter idiom).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_101::DIGIMON_PICK;
use crate::decision::prompt::catalog::bt9_101::TAMER_PICK;

/// The opponent-side SUSPENDED-Tamer filter (the AND-only `Filter` has a `card_type` field;
/// Tamers share the `battle` Vec — the BT5-112 idiom).
fn opponent_suspended_tamer() -> Filter {
    Filter::opponent_digimon()
        .card_type(Some(CardType::Tamer))
        .suspended(true)
}

fn main_ground_fang(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) one opponent suspended Digimon (mandatory when one exists; missing → skipped, Q1906).
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &DIGIMON_PICK,
    )? {
        ops.push(Op::ReturnToDeckBottom { iid, top: false });
    }
    // (2) one opponent suspended Tamer (independent; missing → skipped, Q1906).
    if let Some(iid) = ctx.pick_digimon_prompt(opponent_suspended_tamer(), false, &TAMER_PICK)? {
        ops.push(Op::ReturnToDeckBottom { iid, top: false });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT9-101",
    name: "グラウンドファング",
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
                "[Main] Return 1 of your opponent's suspended Digimon and 1 of their suspended Tamers to the bottom of their owners’ decks.",
                "【メイン】レスト状態の相手のデジモンとテイマー1体ずつをデッキの下に戻す。",
                "【主要】將對方休息狀態的數碼寶貝和馴獸師各1隻放回卡組下面。",
                "【主要】将对方1只处于休息状态的数码宝贝和1张处于休息状态的驯兽师放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_ground_fang(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_ground_fang(ctx),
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
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // [Main]: a suspended Digimon AND a suspended Tamer go to the bottom of the opponent's deck.
    #[test]
    fn main_returns_suspended_digimon_and_tamer_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-101".into()];
        g.players[0].battle.push(inst(1, "T-GRN", false)); // §4-22 colour source
        g.players[1].battle.push(inst(10, "T-FOE", true)); // suspended Digimon
        g.players[1].battle.push(inst(11, "T-TMR", true)); // suspended Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "suspended Digimon returned"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "suspended Tamer returned"
        );
        // §4-7-8: both returned to the BOTTOM of the owner's deck. The Digimon is returned first then
        // the Tamer, and each `ReturnToDeckBottom` prepends (deck index 0 = the very bottom), so the
        // Tamer (returned last) settles at index 0 above the Digimon at index 1.
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-FOE"),
            "Digimon at deck bottom"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-TMR"),
            "Tamer at deck bottom too"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-TMR"),
            "the last returned card sits at the very bottom"
        );
    }

    // [Main]: an UNSUSPENDED Digimon is not a target (only suspended).
    #[test]
    fn main_ignores_unsuspended_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-101".into()];
        g.players[0].battle.push(inst(1, "T-GRN", false));
        g.players[1].battle.push(inst(10, "T-FOE", false)); // UNSUSPENDED
        let mut e = Engine::new(g, &reg);
        let mut offered_digimon = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            if let DecisionKind::ChooseDigimon { options, .. } = &e.decision().expect("d").kind
                && options.contains(&10)
            {
                offered_digimon = true;
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(!offered_digimon, "unsuspended Digimon is never a target");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "it stays on the field"
        );
    }

    // effect[1] [Security]: activates the same return-to-deck-bottom body off a security check —
    // the attacker (suspended by declaring) is returned.
    #[test]
    fn security_returns_the_suspended_attacker() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FOE", false)); // unsuspended until it declares
        g.players[0].security = vec!["BT9-101".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if !options.is_empty() => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker left the field via [Security]"
        );
        assert!(c.players[1].deck.iter().any(|x| x == "T-FOE"));
    }

    // Q1906: with ONLY a suspended Tamer (no suspended Digimon), the Tamer half still resolves.
    #[test]
    fn main_resolves_tamer_only_when_no_suspended_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-101".into()];
        g.players[0].battle.push(inst(1, "T-GRN", false));
        g.players[1].battle.push(inst(11, "T-TMR", true)); // only a suspended Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if !options.is_empty() => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the lone suspended Tamer is returned (Q1906)"
        );
    }
}
