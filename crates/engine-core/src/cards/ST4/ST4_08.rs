//! ST4-08 Kabuterimon（カブテリモン） — Green Digimon, Lv.4, DP 5000, play cost 6, Champion, [Insectoid], Vaccine.
//! Digivolve: cost 1 from a Lv.3 Green.
//! Effect: ＜Blocker＞  /  [When Attacking] Lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! `<Blocker>` is the printed §16-5 keyword icon → `Property::Blocker` (engine-fixed). The
//! custom "[When Attacking] Lose 2 memory" is a top-card effect: lose memory =
//! `Op::GainMemory` with a negative delta on the controller.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST4-08",
    name: "カブテリモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::INSECTOID],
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
        g.players[0].battle.push(on_field(1, "ST4-08"));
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
    fn kabuterimon_can_block() {
        // <Blocker>: p1's Kabuterimon (DP 5000) blocks p0's 3000 attacker → the blocker
        // suspends (exercising the M-E suspend path, no Izzy in play ⇒ no extra trigger)
        // and the attacker loses the battle.
        let reg = Registry::new(vec![&CARD, &SECOPT, &VANILLA_3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-VAN"));
        g.players[1].battle.push(on_field(2, "ST4-08"));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block with Kabuterimon
        assert_eq!(e.committed().players[0].battle.len(), 0); // 3000 attacker deleted
        assert!(e.committed().players[1].battle[0].suspended); // blocker suspended
        assert_eq!(e.committed().players[1].security.len(), 1); // security untouched
    }

    #[test]
    fn digivolves_from_green_lv3_for_cost_one() {
        let reg = Registry::new(vec![&CARD, &VANILLA_GREEN_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "T-GRN3"));
        g.players[0].hand.push("ST4-08".into());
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
        assert_eq!(c.memory, 9); // started 10, cost-1 paid
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-GRN3", "ST4-08"]);
    }

    static VANILLA_GREEN_LV3: CardDef = CardDef {
        number: "T-GRN3",
        name: "Grn3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
}
