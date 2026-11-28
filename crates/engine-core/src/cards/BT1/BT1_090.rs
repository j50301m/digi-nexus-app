//! BT1-090 Gravity Crush（グラビティプレス） — Red Option, play cost 0.
//! Effect: [Main] Gain 2 memory. At end of turn, lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! The gain is immediate; the scheduled loss repeats at this turn's end timings.
//! Q5524/Q5525 by analogy; direct confirmation for memory repayment remains pending.

use crate::cards::prelude::*;

fn main_gain(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::GainMemory {
            player: p,
            delta: 2,
        },
        Op::GainMemoryAtEndOfTurn {
            player: p,
            delta: -2,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-090",
    name: "グラビティプレス",
    card_type: CardType::Option,
    colors: &[Color::Red],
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
            "[Main] Gain 2 memory. At end of turn, lose 2 memory.",
            "【メイン】メモリーを+2する。このターン終了時、メモリーを-2する。",
            "【主要】記憶體+2。此回合結束時，記憶體-2。",
            "【主要】内存值+2。当本回合结束时，内存值-2。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| main_gain(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RDIGI: CardDef = CardDef {
        number: "T-RDG",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_gains_2_now_and_schedules_minus_2() {
        let reg = Registry::new(vec![&CARD, &RDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["BT1-090".into()];
        g.players[0].battle.push(on_field(1, "T-RDG")); // §4-22 red source
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 2, "+2 gained immediately");
        assert_eq!(
            c.pending_eot_memory
                .iter()
                .map(|pending| (pending.player, pending.delta))
                .collect::<Vec<_>>(),
            vec![(0usize, -2)],
            "-2 scheduled for end of turn"
        );
    }
}
