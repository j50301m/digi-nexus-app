//! BT4-001 Sakuttomon（サクットモン） — Red Digi-Egg, Lv.2, In-Training, [Weapon].
//! Effect: [When Attacking][Once Per Turn] If this Digimon is level 7, gain 1 memory.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-001",
    name: "サクットモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::WEAPON],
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
            "[When Attacking][Once Per Turn] If this Digimon is level 7, gain 1 memory.",
            "【アタック時】［ターンに1回］このデジモンがLv.7のとき、メモリーを+1する。",
            "【攻擊時】［每回合1次］此數碼寶貝LV7時，記憶體+1。",
            "【攻击时】[每回合1次]当此数码宝贝为Lv.7时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(Outcome::Nothing);
                };
                // "If this Digimon is level 7" — the carrier's active top printed level.
                if top_level(ctx.game, ctx.registry, me) != 7 {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            },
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
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn level_7_attacker_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TOP7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-001", "T-TOP7"])); // Sakuttomon under a Lv.7 top
        g.players[1].security = vec!["T-TOP7".into(), "T-TOP7".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // Attack the player (no defender) — the inherited [When Attacking] fires.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            1,
            "level-7 attacker gained 1 memory"
        );
    }

    #[test]
    fn non_level_7_attacker_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-001", "T-TOP6"]));
        g.players[1].security = vec!["T-TOP6".into(), "T-TOP6".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            0,
            "a Lv.6 attacker gains no memory"
        );
    }
}
