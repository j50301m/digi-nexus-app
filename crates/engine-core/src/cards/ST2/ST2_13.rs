//! ST2-13 Hammer Spark（ハンマースパーク） — Blue Option, play cost 0.
//! Effect: [Main] Gain 1 memory.
//! Security: [Security] Gain 2 memory.
//! Inherited: (none)
//!
//! [Main]: the user gains 1 memory (memory shifts toward the user's side).
//! [Security]: the defender (security-stack owner) gains 2 memory when this
//! card is revealed. `ctx.controller` inside a `[Security]` effect is the
//! defender, so `Op::GainMemory { player: ctx.controller, delta: 2 }` moves
//! memory 2 steps toward the defender.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST2-13",
    name: "ハンマースパーク",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(0),
    effect_texts: &[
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
                "[Main] Gain 1 memory.",
                "【メイン】メモリーを+1する。",
                "【主要】記憶體+1。",
                "【主要】内存值+1。",
            ),
        },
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
                "[Security] Gain 2 memory.",
                "【セキュリティ】メモリーを+2する。",
                "【安全區】記憶體+2。",
                "【安防】内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Blue Digimon on the field satisfies §4-22 color requirement for a Blue Option.
    static BLUE_DIGI: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_gains_one_memory() {
        // §4-22: using a Blue Option requires a Blue Digimon/Tamer on the field.
        // Put a Blue Digimon on p0's battle area to satisfy the color requirement.
        // Set memory high enough that after paying 0 cost and gaining 1 the turn
        // doesn't end (turn ends at ≥10 for p0 = memory ≥ 10, so start at 5).
        let reg = Registry::new(vec![&CARD, &BLUE_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST2-13".into()];
        g.players[0].battle.push(on_field(1, "T-BLU")); // satisfies Blue color req
        g.memory = 5; // starting memory, gain 1 → 6 (doesn't cross the turn-end threshold)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 6); // gained 1 memory
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST2-13".to_string())
        ); // option trashed
    }

    #[test]
    fn security_gains_two_memory_for_defender() {
        // p0 attacks p1's player; p1 reveals Hammer Spark from security →
        // [Security] fires with controller = p1 (the defender), gaining 2 memory
        // for p1. Memory tracks from p0's view: p1 gaining 2 ⇒ memory goes to -2.
        let reg = Registry::new(vec![&CARD, &BLUE_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-BLU")); // p0 attacker
        g.players[1].security = vec!["ST2-13".into()]; // Hammer Spark in p1's security
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        // p1 gained 2 memory ⇒ memory (from p0's view) moved to -2.
        assert_eq!(e.committed().memory, -2);
        assert_eq!(e.committed().players[1].security.len(), 0); // card checked and removed
    }
}
