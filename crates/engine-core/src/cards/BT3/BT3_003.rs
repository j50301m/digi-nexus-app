//! BT3-003 Upamon（ウパモン） — Yellow Digi-Egg, Lv.2, In-Training, [Amphibian].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If you have 3 or fewer security cards, trigger
//!            ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! Inherited `[When Attacking][Once Per Turn]` (`ActiveAt::Inherited`, `once_per_turn: true`):
//! a static board read of the controller's own security count (≤ 3) → ＜Draw 1＞
//! (`Op::Draw{n:1}`). Above 3 ⇒ no op.

use crate::cards::prelude::*;

fn when_attacking_draw_if_low_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-003",
    name: "ウパモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::AMPHIBIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】[每回合1次]",
            "【攻击时】［每回合1次］",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If you have 3 or fewer security cards, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】[ターンに1回]自分のセキュリティが3枚以下のとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】[每回合1次]我方的安全區有3張卡片以下時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】［每回合1次］当我方持有的安防卡牌不多于3张时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_draw_if_low_security(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn draws_when_three_or_fewer_security() {
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["BT3-003", "T-TOP"])];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].security = vec!["T-FILL".into(); 3]; // exactly 3 → draws
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "drew 1 at 3 security"
        );
    }

    #[test]
    fn no_draw_above_three_security() {
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["BT3-003", "T-TOP"])];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].security = vec!["T-FILL".into(); 4]; // 4 → no draw
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            0,
            "no draw at 4 security"
        );
    }
}
