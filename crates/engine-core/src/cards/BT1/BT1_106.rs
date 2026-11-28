//! BT1-106 Symphony No. 1 ＜Polyphony＞（第一曲≪ポリフォニー≫） — Yellow Option, play cost 5.
//! Effect: [Main] 1 of your opponent's Digimon gets -7000 DP for the turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_106::DEBUFF_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "BT1-106",
    name: "第一曲≪ポリフォニー≫",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(5),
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
            "[Main] 1 of your opponent's Digimon gets -7000 DP for the turn.",
            "【メイン】このターンの間、相手のデジモン1体のDPを-7000する。",
            "【主要】此回合內，對方1隻數碼寶貝的DP值-7000。",
            "【主要】本回合中，对方1只数码宝贝的DP-7000。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(
                match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)? {
                    Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                        iid,
                        delta: -7000,
                        duration: Duration::ThisTurn,
                    }]),
                    None => Outcome::Nothing,
                },
            )
        },
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_debuffs_opponent_to_deletion() {
        // 6000 DP foe gets -7000 → 0 DP → deleted by the §17 rule check.
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-SRC")); // yellow source
        g.players[0].hand = vec!["BT1-106".into()];
        g.players[1].battle.push(on_field(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 0); // -7000 → 0 → deleted
    }
}
