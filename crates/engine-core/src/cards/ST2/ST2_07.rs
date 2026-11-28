//! ST2-07 Grizzlymon（グリズモン） — Blue Digimon, Lv.4, DP 6000, play cost 5, [Beast].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: ＜Blocker＞  /  [When Attacking] Lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! `＜Blocker＞` is a printed §16-5 keyword icon → `Property::Blocker` (engine-fixed
//! behaviour). The custom "[When Attacking] lose 2 memory" is an effect: losing
//! memory = `Op::GainMemory` with a negative delta on the controller.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST2-07",
    name: "グリズモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    // §8-1-2-1: digivolve from any Lv.3 for cost 2 (no color requirement).
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::BEAST],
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
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    static VANILLA_3000: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
        // p0 (turn player) attacks the player; [When Attacking] moves 2 memory to
        // the opponent's side (memory tracked from p0's view ⇒ -2).
        let reg = Registry::new(vec![&CARD, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "ST2-07"));
        g.players[1].security = vec!["T-OPT".into()]; // non-Digimon ⇒ just trashed
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, -2); // lost 2 memory
    }

    #[test]
    fn grizzlymon_can_block() {
        // <Blocker>: p1's Grizzlymon (DP 6000) blocks p0's 3000 attacker → target
        // switches, the blocker suspends, the 3000 attacker loses the battle.
        let reg = Registry::new(vec![&CARD, &SECOPT, &VANILLA_3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-VAN"));
        g.players[1].battle.push(on_field(2, "ST2-07"));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block with Grizzlymon
        assert_eq!(e.committed().players[0].battle.len(), 0); // 3000 attacker deleted
        assert!(e.committed().players[1].battle[0].suspended); // blocker suspended
        assert_eq!(e.committed().players[1].security.len(), 1); // security untouched
    }
}
