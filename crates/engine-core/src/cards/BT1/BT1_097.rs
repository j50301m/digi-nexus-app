//! BT1-097 Boring Storm（ボーリンストーム） — Blue Option, play cost 1.
//! Effect: [Main] Trigger ＜Draw 1＞ (Draw 1 card from your deck).
//! Inherited: (none)
//! Security: [Security] Trigger ＜Draw 2＞ (Draw 2 cards from your deck).
//!
//! [Main]: draw 1 (`Op::Draw`). [Security]: draw 2 — no pick, no prompt.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-097",
    name: "ボーリンストーム",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(1),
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
                "[Main] Trigger ＜Draw 1＞ (Draw 1 card from your deck).",
                "【メイン】≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【主要】《1抽》（從我方的卡組中抽取1張卡片）",
                "【主要】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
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
                "[Security] Trigger ＜Draw 2＞ (Draw 2 cards from your deck).",
                "【セキュリティ】≪2ドロー≫（自分のデッキからカードを2枚引く）",
                "【安全區】《2抽》（從我方的卡組中抽取2張卡片）。",
                "【安防】《抽2张卡》（从我方的卡组上方抽取2张卡牌）",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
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
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 2,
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

    static BDIGI: CardDef = CardDef {
        number: "T-BDG",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_draws_one() {
        let reg = Registry::new(vec![&CARD, &BDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 1;
        g.players[0].hand = vec!["BT1-097".into()];
        g.players[0].deck = vec!["D0".into(), "D1".into()];
        g.players[0].battle.push(on_field(1, "T-BDG")); // §4-22 blue source
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // Deck top = the `Vec` tail, so ＜Draw 1＞ takes "D1" (the option itself left the hand).
        assert_eq!(c.players[0].hand, vec!["D1".to_string()]);
        assert_eq!(c.players[0].deck.len(), 1);
    }

    #[test]
    fn security_draws_two() {
        let reg = Registry::new(vec![&CARD, &BDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-BDG"));
        g.players[1].deck = vec!["D0".into(), "D1".into(), "D2".into()];
        g.players[1].security = vec!["BT1-097".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].hand.len(), 2); // drew 2
    }
}
