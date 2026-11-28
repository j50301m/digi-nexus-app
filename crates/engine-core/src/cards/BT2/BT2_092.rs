//! BT2-092 Radiation Blade（ダブルエッジ） — Red Option, play cost 3.
//! Effect: [Main] Up to 2 of your Digimon gain ＜Security Attack +1＞ (This Digimon checks 1
//!         additional security card) for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[Main]` (`When::Main`, `ActiveAt::Hand`): an "up to 2" mass pick (`pick_digimons_prompt` with
//! min 0, max 2 — labeled, no yes/no gate) over the controller's Digimon, granting each
//! ＜Security Attack +1＞ for the turn (`Op::GrantKeyword { Kw::SecurityAttack(1), Duration::ThisTurn }`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_092::GRANT_PICK;

fn main_grant(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_prompt(Filter::your_digimon(), 0, 2, &GRANT_PICK)?;
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets,
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-092",
    name: "ダブルエッジ",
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
            "[Main] Up to 2 of your Digimon gain ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
            "【メイン】このターンの間、自分のデジモン2体までは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
            "【主要】此回合內，我方至多2隻數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
            "【主要】本回合中，我方的最多2只数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| main_grant(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn grants_security_attack_to_two_chosen() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT2-092".into()];
        g.players[0].battle = vec![inst(1, &["T-RED"]), inst(2, &["T-RED"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1, 2])), StepResult::Idle);
        let c = e.committed();
        for iid in [1, 2] {
            assert!(
                crate::has_keyword(c, &reg, iid, Property::SecurityAttack(1)),
                "both chosen Digimon gained ＜Security Attack +1＞"
            );
        }
    }

    #[test]
    fn choosing_zero_is_legal_noop() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT2-092".into()];
        g.players[0].battle = vec![inst(1, &["T-RED"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        assert!(!crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }
}
