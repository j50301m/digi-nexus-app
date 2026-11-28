//! ST5-08 DarkTyrannomon（ダークティラノモン） — Black Digimon, Lv.4, DP 5000, play cost 6, Champion, [Dinosaur], Virus.
//! Digivolve: cost 1 from a Lv.3 Black.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to
//!   force the opponent to attack it instead.)  /  [When Attacking] Lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! `<Blocker>` is the printed §16-5 keyword icon → `Property::Blocker`. "[When Attacking]
//! Lose 2 memory" = a top-card `Op::GainMemory` with a negative delta on the controller.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST5-08",
    name: "ダークティラノモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Champion,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 1,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Lose 2 memory.",
            "【アタック時】メモリーを-2する。",
            "【攻擊時】記憶體-2。",
            "【攻击时】内存值-2。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: -2,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static VANILLA_3000: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn when_attacking_loses_two_memory() {
        let reg = Registry::new(vec![&CARD, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "ST5-08"));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, -2); // lost 2 memory (toward the opponent's side)
    }

    #[test]
    fn blocker_can_block() {
        // <Blocker>: DarkTyrannomon (DP 5000) blocks a 3000 attacker → it suspends as cost
        // and the attacker loses the battle.
        let reg = Registry::new(vec![&CARD, &SECOPT, &VANILLA_3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-VAN"));
        g.players[1].battle.push(on_field(2, "ST5-08"));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block with DarkTyrannomon
        assert_eq!(e.committed().players[0].battle.len(), 0); // 3000 attacker deleted
        assert!(e.committed().players[1].battle[0].suspended); // blocker suspended
    }
}
