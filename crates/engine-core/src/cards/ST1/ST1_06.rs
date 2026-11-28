//! ST1-06 Coredramon（コアドラモン） — Red Digimon, Lv.4, DP 6000, play cost 5, [Dragon].
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: <Blocker>  /  [When Attacking] Lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! `<Blocker>` is a printed §16-5 keyword icon → `Property::Blocker` (engine-fixed
//! behaviour). The custom "[When Attacking] lose 2 memory" is an effect: losing
//! memory = `Op::GainMemory` with a negative delta on the controller.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-06",
    name: "コアドラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Champion,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    // §8-1-2-1: digivolve from any Lv.3 for cost 2 (no color requirement).
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DRAGON],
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
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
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
        g.players[0].battle.push(on_field(1, "ST1-06"));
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
    fn coredramon_can_block() {
        // <Blocker>: p1's Coredramon (DP 6000) blocks p0's 3000 attacker → target
        // switches, the blocker suspends, the 3000 attacker loses the battle.
        let reg = Registry::new(vec![&CARD, &SECOPT, &VANILLA_3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-VAN"));
        g.players[1].battle.push(on_field(2, "ST1-06"));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block with Coredramon
        assert_eq!(e.committed().players[0].battle.len(), 0); // 3000 attacker deleted
        assert!(e.committed().players[1].battle[0].suspended); // blocker suspended
        assert_eq!(e.committed().players[1].security.len(), 1); // security untouched
    }

    static VANILLA_3000: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // A Lv.3 GREEN base — the printed circle is RED, so this source must be REFUSED.
    static GREEN_LV3: CardDef = CardDef {
        number: "T-GRN",
        name: "Grnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn digivolves_from_lv3_for_cost_two() {
        // §8-1: digivolve ST1-06 (Lv.4) from a RED Lv.3 base — the printed line. The cost-2
        // line is paid (memory shifts toward the opponent ⇒ -2 from p0's view) and the
        // card stacks on top.
        let reg = Registry::new(vec![&CARD, &VANILLA_3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-VAN"));
        g.players[0].hand.push("ST1-06".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, -2); // §8-1-3: cost 2 paid toward the opponent
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-VAN", "ST1-06"]); // stacked on top
        assert_eq!(c.players[0].hand.len(), 0); // moved out of hand
    }

    #[test]
    fn a_green_lv3_cannot_digivolve_into_this_red_card() {
        // The printed Digivolve Cost circle is RED (`.../cardlist/card/ST1-06.png`): red Lv.3,
        // cost 2. The card file used to hold `colors: &[]`, which is "from ANY colour", so a
        // GREEN Lv.3 digivolved into this red Coredramon for 2 — and a test asserted it did.
        let reg = Registry::new(vec![&CARD, &GREEN_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-GRN"));
        g.players[0].hand.push("ST1-06".into());
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-GRN"],
            "the green source did not digivolve"
        );
        assert_eq!(c.players[0].hand, vec!["ST1-06".to_string()]);
        assert_eq!(c.memory, before, "and nothing was paid");
    }
}
