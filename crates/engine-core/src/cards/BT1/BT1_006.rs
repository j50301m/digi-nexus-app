//! BT1-006 Cupimon（キュピモン） — Yellow Digi-Egg, Lv.2, In-Training, [Mini Angel].
//! Effect: (none)
//! Inherited: [When Attacking] If you have 5 or more security cards, trigger ＜Draw 1＞ (Draw 1
//!            card from your deck).
//! Security: (none)
//!
//! Inherited `[When Attacking]` (live while Cupimon is a digivolution card under the attacker):
//! if the controller has ≥5 security cards, ＜Draw 1＞. NOT `[Once Per Turn]` (no such label).

use crate::cards::prelude::*;

fn when_attacking_draw(ctx: &Ctx) -> RunResult {
    let security = ctx.game.security_len(ctx.controller);
    if security < 5 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-006",
    name: "キュピモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINI_ANGEL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have 5 or more security cards, trigger ＜Draw 1＞ (Draw 1 card from your deck).",
            "【アタック時】自分のセキュリティが5枚以上あるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】我方安全區有5張以上卡片時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】当我方持有5张或更多的安防卡牌时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_draw(ctx),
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
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn draws_with_five_security() {
        let reg = Registry::new(vec![&CARD, &TOP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT1-006", "T-TOP"]));
        g.players[0].security = (0..5).map(|_| "T-SEC".into()).collect();
        g.players[1].security = vec!["T-SEC".into()]; // attack on the player resolves cleanly
        g.players[0].deck = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 1); // drew 1
    }

    #[test]
    fn no_draw_with_four_security() {
        let reg = Registry::new(vec![&CARD, &TOP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT1-006", "T-TOP"]));
        g.players[0].security = (0..4).map(|_| "T-SEC".into()).collect();
        g.players[1].security = vec!["T-SEC".into()];
        g.players[0].deck = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 0);
    }
}
