//! ST14-01 Yaamon（ヤーモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has the [Wizard] or [Demon Lord]
//!            trait, trash the top 2 cards of your deck.
//! Security: (none)

use crate::cards::prelude::*;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let host_is_wizard_dl = ctx
        .self_iid
        .clone()
        .clone()
        .and_then(|iid| top_card_def(ctx.game, ctx.registry, iid))
        .is_some_and(|d| {
            wizard_or_demon_lord(
                &d,
                &crate::card_query::catalog::st14_01::TRAIT_EXACT_1,
                &crate::card_query::catalog::st14_01::TRAIT_EXACT_2,
            )
        });
    if !host_is_wizard_dl {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST14-01",
    name: "ヤーモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If this Digimon has the [Wizard] or [Demon Lord] trait, trash the top 2 cards of your deck.",
            "【アタック時】[ターンに1回]このデジモンが特徴に「魔人型」か「魔王型」を持つとき、自分のデッキの上から2枚破棄する。",
            "【攻擊時】［每回合1次］此數碼寶貝擁有「魔人型」或「魔王型」的特徵時，從我方卡組最上面廢除2張卡片。",
            "【攻击时】[每回合1次]当此数码宝贝拥有“魔人型”或“魔王型”特征时，丢弃我方卡组最上方的2张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WIZHOST: CardDef = CardDef {
        number: "T-WIZHOST",
        name: "Wizhost",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::WIZARD],
        ..CardDef::EMPTY
    };
    static PLAINHOST: CardDef = CardDef {
        number: "T-PLAINHOST",
        name: "Plainhost",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::EVIL],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].deck = vec!["X1".into(), "X2".into(), "X3".into()];
        g.players[1].security = vec!["X4".into()]; // so attacking the player doesn't end it
        g
    }

    #[test]
    fn wizard_host_trashes_top_2() {
        let reg = Registry::new(vec![&CARD, &WIZHOST, &PLAINHOST]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(stack_of(1, &["ST14-01", "T-WIZHOST"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].trash.len(), 2);
        assert_eq!(e.committed().players[0].deck.len(), 1);
    }

    #[test]
    fn non_wizard_host_does_not_trash() {
        let reg = Registry::new(vec![&CARD, &WIZHOST, &PLAINHOST]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(stack_of(1, &["ST14-01", "T-PLAINHOST"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(e.committed().players[0].deck.len(), 3);
    }
}
