//! ST3-05 Angemon（エンジェモン） — Yellow Digimon, Lv.4, DP 4000, play cost 5, Champion, [Angel].
//! Digivolve: cost 2 from a Lv.3 Yellow.
//! Effect: (none)
//! Inherited: [When Attacking] If you have 4 or more security cards, gain 1 memory.
//! Security: (none)
//!
//! Inherited `[When Attacking]` (`ActiveAt::Inherited`, live while Angemon is a
//! digivolution card under the attacker): if the controller has ≥4 security cards, gain
//! 1 memory.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST3-05",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ANGEL],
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
            "[When Attacking] If you have 4 or more security cards, gain 1 memory.",
            "【アタック時】自分のセキュリティが4枚以上あるとき、メモリーを+1する。",
            "【攻擊時】我方的安全區有4張以上卡片時，記憶體+1。",
            "【攻击时】当我方持有4张或更多的安防卡牌时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if ctx.game.security_len(ctx.controller) >= 4 {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                } else {
                    Ok(Outcome::Nothing)
                }
            },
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
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run_attack_with_security(p0_security: usize) -> i32 {
        let reg = Registry::new(vec![&CARD, &TOP, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST3-05", "T-TOP"])); // Angemon under attacker
        g.players[0].security = vec!["T-OPT".into(); p0_security];
        g.players[1].security = vec!["T-OPT".into()]; // resolves the attack cleanly
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        e.committed().memory
    }

    #[test]
    fn gains_memory_with_four_or_more_security() {
        assert_eq!(run_attack_with_security(4), 1); // +1 memory
    }

    #[test]
    fn no_memory_with_three_security() {
        assert_eq!(run_attack_with_security(3), 0); // condition not met
    }
}
