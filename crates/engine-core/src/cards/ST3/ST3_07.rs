//! ST3-07 Unimon（ユニモン） — Yellow Digimon, Lv.4, DP 6000, play cost 5, Champion, [Mythical Beast].
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: <Blocker> (When an opponent's Digimon attacks, you may suspend this Digimon to
//!         force the opponent to attack it instead.) [When Attacking] Lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! `<Blocker>` is the fixed `Property::Blocker` icon. `[When Attacking] Lose 2 memory` is
//! `Op::GainMemory { delta: -2 }` for the controller (memory moves toward the opponent).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST3-07",
    name: "ユニモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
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
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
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
            "【攻擊時】記憶-2。",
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
    fn has_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(on_field(1, "ST3-07"));
        let e = Engine::new(g, &reg);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Blocker
        ));
    }

    #[test]
    fn attacking_loses_two_memory() {
        let reg = Registry::new(vec![&CARD, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // 3 - 2 = 1, stays on p0's side
        g.players[0].battle.push(on_field(1, "ST3-07"));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 1); // lost 2 memory
    }
}
