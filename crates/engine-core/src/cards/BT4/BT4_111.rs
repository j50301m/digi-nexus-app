//! BT4-111 Jack Raid（ジャックレイド） — Purple Option, play cost 0.
//! Effect: [Main] Gain 1 memory for every 10 cards in your trash.
//! Inherited: (none)
//! Security: [Security] Gain 2 memory.
//!
//! - effect[0] `[Main]` (`ActiveAt::Hand`): `Op::GainMemory { delta: trash.len() / 10 }` (floor
//!   division). Q1278: the count is read at activation, BEFORE this Option goes to the trash (§9-1-5
//!   trashes the used Option AFTER its effects), so this card is NOT yet in the trash — 9 cards in
//!   trash stays 9, gaining 0.
//! - effect[1] `[Security]`: gain 2 memory (`Op::GainMemory { delta: 2 }`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-111",
    name: "ジャックレイド",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(0),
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
                "[Main] Gain 1 memory for every 10 cards in your trash.",
                "【メイン】自分のトラッシュ10枚ごとに、メモリーを+1する。",
                "【主要】我方廢卡區每有10張卡片，記憶體+1。",
                "【主要】我方的废弃区中每有10张卡牌，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let trash = ctx.game.trash_len(ctx.controller);
                let gain = (trash / 10) as i32;
                if gain == 0 {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: gain,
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

    static PSRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purple Source",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // 23 cards in trash → 2 memory (floor 23/10). The used Jack Raid is not counted yet.
    #[test]
    fn gains_one_per_ten_trash() {
        let reg = Registry::new(vec![&CARD, &PSRC, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].hand = vec!["BT4-111".into()];
        g.players[0].battle.push(inst(1, "T-PSRC")); // purple source
        g.players[0].trash = (0..23)
            .map(|_| "T-JUNK".to_string())
            .map(Into::into)
            .collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(crate::memory_from(e.committed(), 0), 2, "floor(23/10) = 2");
    }

    // effect[1] [Security]: gain 2 memory off a security check.
    #[test]
    fn security_gains_two_memory() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-ATK"));
        g.players[0].security = vec!["BT4-111".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            2,
            "gained 2 memory via [Security]"
        );
    }

    // Q1278: 9 cards in trash → 0 (this card isn't the 10th yet — it trashes after the effect).
    #[test]
    fn nine_trash_gains_zero() {
        let reg = Registry::new(vec![&CARD, &PSRC, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].hand = vec!["BT4-111".into()];
        g.players[0].battle.push(inst(1, "T-PSRC"));
        g.players[0].trash = (0..9)
            .map(|_| "T-JUNK".to_string())
            .map(Into::into)
            .collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            0,
            "9 trash → 0 memory (Q1278)"
        );
    }
}
