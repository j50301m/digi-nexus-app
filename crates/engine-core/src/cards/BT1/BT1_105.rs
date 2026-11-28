//! BT1-105 Blast Fire（ブラストファイア） — Yellow Option, play cost 4.
//! Effect: [Main] Change the original DP of 1 of your opponent's Digimon to 3000 until the
//!         end of your opponent's next turn.
//! Inherited: (none)
//! Security: (none)
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_105::TARGET_PROMPT;

fn main_set_dp(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::SetBaseDp {
                iid,
                value: 3000,
                duration: Duration::UntilEndOfOpponentsNextTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT1-105",
    name: "ブラストファイア",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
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
            "[Main] Change the original DP of 1 of your opponent's Digimon to 3000 until the end of your opponent's next turn.",
            "【メイン】次の相手のターン終了時まで、相手のデジモン1体の元々のDPを3000に変更する。",
            "【主要】在下一個對方回合結束前，對方1隻數碼寶貝的原始DP值變更為3000。",
            "【主要】直到下个对方的回合结束时为止，将对方1只数码宝贝原本的DP变为3000。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| main_set_dp(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YDIGI: CardDef = CardDef {
        number: "T-YDG",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] changes an 11000-DP Digimon's original DP to 3000. (Revert the BaseDp handling in
    // effective_dp_from → it would read 11000 and this assert fails.)
    #[test]
    fn main_changes_original_dp_to_3000() {
        let reg = Registry::new(vec![&CARD, &YDIGI, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["BT1-105".into()];
        g.players[0].battle.push(on_field(1, "T-YDG")); // §4-22 yellow source
        g.players[1].battle.push(on_field(10, "T-BIG")); // 11000 → 3000
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 3000);
    }
}
