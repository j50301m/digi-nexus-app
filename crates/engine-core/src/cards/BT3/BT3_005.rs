//! BT3-005 Kakkinmon（カッキンモン） — Black Digi-Egg, Lv.2, In-Training, [Armor].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon is level 7, gain 1 memory.
//! Security: (none)

use crate::cards::prelude::*;

fn when_attacking_gain_if_level_7(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if top_level(ctx.game, ctx.registry, me) != 7 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-005",
    name: "カッキンモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::ARMOR],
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
            "[When Attacking][Once Per Turn] If this Digimon is level 7, gain 1 memory.",
            "【アタック時】[ターンに1回]このデジモンがLv.7のとき、メモリーを+1する。",
            "【攻擊時】[每回合1次]此數碼寶貝Lv.7時，記憶體+1。",
            "【攻击时】［每回合1次］当此数码宝贝为Lv.7时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_gain_if_level_7(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP7: CardDef = CardDef {
        number: "T-TOP7",
        name: "Top7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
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
    fn gains_memory_at_level_7() {
        let reg = Registry::new(vec![&CARD, &TOP7, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle = vec![inst(1, &["BT3-005", "T-TOP7"])];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        // memory is p0-signed: +1 means p0 (the attacker) gained 1.
        assert_eq!(e.committed().memory, 1, "gained 1 memory at level 7");
    }

    #[test]
    fn no_memory_below_level_7() {
        let reg = Registry::new(vec![&CARD, &TOP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle = vec![inst(1, &["BT3-005", "T-TOP6"])];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(e.committed().memory, 0, "no memory gain at level 6");
    }
}
