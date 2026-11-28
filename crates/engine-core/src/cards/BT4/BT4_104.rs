//! BT4-104 Blinding Ray（絶光衝） — Yellow Option, play cost 0.
//! Effect: [Main] Trash the top card of your security stack. Then, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - `[Main]` (`ActiveAt::Hand`): trash the top card of YOUR OWN security stack
//!   (`Op::TrashSecurityTop { n: 1 }`), then `Op::GainMemory { delta: 2 }`. Q1268: the memory gain
//!   is UNCONDITIONAL — an empty security stack just trashes nothing (the op no-ops) but you still
//!   gain 2.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-104",
    name: "絶光衝",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(0),
    effect_texts: &[EffectText {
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
            "[Main] Trash the top card of your security stack. Then, gain 2 memory.",
            "【メイン】自分のセキュリティを上から1枚破棄する。その後、メモリーを+2する。",
            "【主要】從我方安全區最上面廢除1張卡片。之後，記憶體+2。",
            "【主要】丢弃我方安防区最上方的1张卡牌。此后，内存值+2。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(Outcome::Sequence(vec![
                Op::TrashSecurityTop {
                    player: ctx.controller,
                    n: 1,
                },
                Op::GainMemory {
                    player: ctx.controller,
                    delta: 2,
                },
            ]))
        },
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YSRC: CardDef = CardDef {
        number: "T-YSRC",
        name: "Yellow Source",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Trash the top security card, then gain 2 memory.
    #[test]
    fn trashes_top_security_and_gains_two() {
        let reg = Registry::new(vec![&CARD, &YSRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].hand = vec!["BT4-104".into()];
        g.players[0].battle.push(inst(1, "T-YSRC")); // yellow source
        g.players[0].security = vec!["T-YSRC".into(), "T-YSRC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "top security trashed");
        // memory: 0 → use cost 0 → +2 = 2 on p0's side.
        assert_eq!(crate::memory_from(c, 0), 2);
    }

    // Q1268: empty security stack still gains 2 memory.
    #[test]
    fn gains_two_with_empty_security() {
        let reg = Registry::new(vec![&CARD, &YSRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].hand = vec!["BT4-104".into()];
        g.players[0].battle.push(inst(1, "T-YSRC"));
        g.players[0].security = vec![]; // empty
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
            2,
            "empty security still gains 2 (Q1268)"
        );
    }
}
