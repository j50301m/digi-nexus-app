//! BT1-092 Nuclear Laser（ヌークリアレーザー） — Red Option, play cost 3.
//! Effect: [Main] Trigger ＜Draw 2＞ (Draw 2 cards from your deck). Then 1 of your Digimon gets
//!         +2000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! [Main]: draw 2 (`Op::Draw`), then give 1 chosen Digimon +2000 DP for the turn (`Op::ModifyDp`,
//! `Duration::ThisTurn`). The DP buff is "1 of your Digimon" = mandatory if able; skipped when you
//! have no Digimon (the draw still happens).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_092::DP_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT1-092",
    name: "ヌークリアレーザー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
            "[Main] Trigger ＜Draw 2＞ (Draw 2 cards from your deck). Then 1 of your Digimon gets +2000 DP for the turn.",
            "【メイン】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、このターンの間、自分のデジモン1体のDPを+2000する。",
            "【主要】《2抽》（從我方的卡組中抽取2張卡片）。之後，在這個回合，我方1隻數碼寶貝的DP值+2000。",
            "【主要】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，本回合中，我方1只数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(Outcome::then_sequence(
                vec![Op::Draw {
                    player: ctx.controller,
                    n: 2,
                }],
                |ctx, _drawn| {
                    let Some(target) =
                        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::ModifyDp {
                        iid: target,
                        delta: 2000,
                        duration: Duration::ThisTurn,
                    }]))
                },
            ))
        },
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn draws_two_then_buffs() {
        let reg = Registry::new(vec![&CARD, &RDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT1-092".into()];
        g.players[0].deck = vec!["D0".into(), "D1".into(), "D2".into()];
        g.players[0].battle.push(on_field(1, "T-RDG"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 2); // drew 2 (option left the hand)
        assert_eq!(crate::effective_dp(c, &reg, 1), 7000); // 5000 + 2000
    }
    #[test]
    fn real_draw_finishes_before_dp_choice_even_when_partial() {
        let reg = Registry::new(
            ["BT1-092", "ST1-02", "ST1-03", "ST1-04"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        for available in [3, 1, 0] {
            for has_target in [false, true] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 3;
                g.memory = 10;
                g.players[0].hand = vec!["BT1-092".into()];
                g.players[0].deck = vec!["ST1-02".into(); available];
                if has_target {
                    g.players[0].battle = vec![on_field(1, "ST1-03"), on_field(2, "ST1-04")];
                } else {
                    g.players[0].breeding.push(on_field(1, "ST1-03"));
                }
                let mut e = Engine::new(g, &reg);
                let action = Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                };
                assert!(
                    crate::legal_actions(e.committed(), &reg)
                        .expect("board query settles")
                        .contains(&action)
                );
                let result = e.act(action);
                assert_eq!(
                    e.game().players[0].hand,
                    vec!["ST1-02".to_string(); available.min(2)]
                );
                assert_eq!(e.game().players[0].deck.len(), available.saturating_sub(2));
                if has_target {
                    assert_eq!(result, StepResult::AwaitDecision);
                    assert!(
                        matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, .. } if options == &[1, 2])
                    );
                    let before = crate::effective_dp(e.game(), &reg, 2);
                    assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
                    assert_eq!(crate::effective_dp(e.committed(), &reg, 2), before + 2000);
                } else {
                    assert_eq!(result, StepResult::Idle);
                }
                assert_eq!(e.committed().players[0].trash, ["BT1-092"]);
            }
        }
    }
}
