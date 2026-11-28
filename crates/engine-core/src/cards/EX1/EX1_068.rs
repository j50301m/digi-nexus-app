//! EX1-068 Ice Wall!（アイスウォール！！） — Blue Option, play cost 1.
//! Effect: [Main] All of your opponent's Digimon gain "[When Attacking] Lose 2 memory" until the end
//!         of their next turn.
//! Inherited: (none)
//! Security: [Security] Gain 2 memory.
//!
//! - `[Main]` (NEW-2,): a sourceless timed aura (`Op::AddTimedAura`) with `side:
//!   AuraSide::Opponent` and `effect: Some(("EX1-068", 2))` — it grants the TRIGGERED body at
//!   effect index 2 ("[When Attacking] Lose 2 memory") to every opponent Digimon for the window.
//!   `collect_timed_aura_responders` surfaces the body keyed to the attacking recipient, so a
//!   later-entering opponent Digimon is also covered (Q3256) and the loss fires each time an
//!   opponent attacks (Q3255: the marker moves 2 toward the Ice Wall player). Q3257: the attack
//!   still happens on the opponent's turn, so the loss applies even with ≥1 memory on your side.
//! - effect index 2 is the GRANTED body — it never sits on the field (an Option trashes itself), so
//!   the normal field trigger sweep never scans it; only the aura surfaces it.
//! - `[Security]`: `Op::GainMemory { +2 }` for the security owner.

use crate::cards::prelude::*;

fn main_grant_aura(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        // Grant this card's effect index 2 ("[When Attacking] Lose 2 memory") to the opponent's board.
        effect: Some((CARD.number.to_string(), 2)),
        side: AuraSide::Opponent,
        duration: Duration::UntilEndOfOpponentsNextTurn,
        immunity: None,
    }]))
}

// Effect index 2: the GRANTED body. Runs as the recipient's own — `ctx.controller` is the attacking
// opponent Digimon's controller, so it loses 2 memory (the marker moves toward the Ice Wall player).
fn granted_lose_two_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-068",
    name: "アイスウォール！！",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(1),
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
                "[Security] Gain 2 memory.",
                "【セキュリティ】メモリーを+2する。",
                "【安全區】記憶體+2。",
                "【安防】内存值+2。",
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
                "[Main] All of your opponent's Digimon gain \"[When Attacking] Lose 2 memory\" until the end of their next turn.",
                "【メイン】次の相手のターン終了時まで、相手のデジモン全てに「【アタック時】メモリーを-2する。」の効果を与える。",
                "【主要】在下一個對方回合結束前，造成對方數碼寶貝全體「【攻擊時】記憶體-2。」的效果。",
                "【主要】直到下个对方的回合结束时为止，给与对方所有的数码宝贝“【攻击时】内存值-2。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Lose 2 memory",
                "【アタック時】メモリーを-2する。",
                "【攻擊時】記憶體-2。",
                "【攻击时】内存值-2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant_aura(ctx),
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
        // Index 2: the granted "[When Attacking] Lose 2 memory" body (never scanned on field).
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_lose_two_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static BLUEMON: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The opponent's attacker.
    static OPPMON: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BLUEMON, &OPPMON])
    }

    // [Main] grants the aura; then when p1's Digimon attacks on p1's turn, p1 loses 2 memory
    // (the marker moves toward p0, the Ice Wall player).
    #[test]
    fn opponent_attack_loses_two_memory() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 1;
        g.phase = Phase::Main;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-BLUE"])); // §4-22 blue source for the option
        g.players[0].hand = vec!["EX1-068".into()];
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        // Use Ice Wall on p0's turn.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            e.committed()
                .timed_auras()
                .iter()
                .any(|a| a.effect.is_some()),
            "an effect-granting aura is standing"
        );
        // Hand the turn to p1 (memory to p1's side) and have p1's Digimon attack p0.
        let mut g2 = e.committed().clone();
        g2.turn = 1;
        g2.turn_count = 2;
        g2.phase = Phase::Main;
        g2.memory = -2; // memory on p1's side (their turn)
        let before = g2.memory;
        let mut e2 = Engine::new(g2, &reg);
        let mut r = e2.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e2.answer_choice(Answer::Iids(vec![]));
        }
        // p1 lost 2 memory → the signed marker (p0's view) increased by 2.
        assert_eq!(
            e2.committed().memory,
            before + 2,
            "p1 lost 2 memory on attacking (marker moved toward p0)"
        );
    }

    // [Security] gains the flipper 2 memory.
    #[test]
    fn security_gains_two_memory() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = -1;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-BLUE"]));
        g.players[1].security = vec!["EX1-068".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        // p1 (security owner) gained 2 → marker moved toward p1 (more negative in p0's view).
        assert!(
            e.committed().memory <= -1,
            "the [Security] granted p1 memory"
        );
    }

    // box #1 [Security] (real drive): p0 attacks p1 (a legal declaration — the attacker belongs to
    // the active player); p1's checked security card gains p1 2 memory.
    #[test]
    fn security_gains_two_memory_for_the_defender() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0; // p0 (the attacker's owner) is active
        g.turn_count = 1;
        g.phase = Phase::Main;
        g.memory = 1;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-BLUE"])); // the attacker
        g.players[1].security = vec!["EX1-068".into()]; // p1 defends and owns the checked card
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        // p1 gained 2 → the p0-signed marker moved 2 MORE NEGATIVE (toward p1).
        assert_eq!(
            e.committed().memory,
            before - 2,
            "the security-triggered [Security] gained p1 (the defender) 2 memory"
        );
    }
}
