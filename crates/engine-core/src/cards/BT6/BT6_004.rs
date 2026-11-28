//! BT6-004 Pinamon（ピナモン） — Green Digi-Egg, Lv.2, In-Training, [Bird].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If you attack an opponent's Digimon, trigger ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//!
//! References: Q1400, §11-2-7-6.

use crate::cards::prelude::*;

fn when_attacking_digimon(ctx: &Ctx) -> RunResult {
    if matches!(
        ctx.event.clone(),
        Event::Attacking {
            target: AttackTarget::Digimon(_),
            ..
        }
    ) {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT6-004",
    name: "ピナモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BIRD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If you attack an opponent's Digimon, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】［ターンに1回］相手のデジモンにアタックしたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］攻擊對方的數碼寶貝時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当攻击对方的数码宝贝时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_digimon(ctx),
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
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000), // beats the target so the attacker survives to read its hand
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VICT: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn draws_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &VICT, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-004", "T-TOP"], false));
        g.players[0].deck = vec!["T-VICT".into(), "T-VICT".into()];
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true));
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), before + 1);
    }

    #[test]
    fn no_draw_when_attacking_the_player() {
        let reg = Registry::new(vec![&CARD, &TOP, &VICT, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-004", "T-TOP"], false));
        g.players[0].deck = vec!["T-VICT".into()]; // the only card the Draw could take
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        // Attacked the player ⇒ the inherited Draw never fired, so p0's deck still has its 1 card.
        assert_eq!(
            e.committed().players[0].deck.len(),
            1,
            "no inherited draw on a player attack",
        );
    }
}
