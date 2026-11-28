//! BT4-057 GrapLeomon（グラップレオモン） — Green Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Beastkin], Vaccine.
//! Digivolve: cost 2 from a Lv.4 Green.
//! Effect: [When Attacking] Gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! A `[When Attacking]` self-trigger that adds 1 to the controller's memory
//! (`Op::GainMemory { delta: 1 }`) — no decision.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-057",
    name: "グラップレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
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
    traits: &[crate::TypeTrait::BEASTKIN],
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
            "[When Attacking] Gain 1 memory.",
            "【アタック時】メモリーを+1する。",
            "【攻擊時】記憶體+1。",
            "【攻击时】内存值+1。",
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

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn when_attacking_gains_one_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        g.players[0].battle.push(on_field(1, "BT4-057"));
        g.players[1].security = vec!["BT4-057".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            1,
            "[When Attacking] gained 1 memory"
        );
    }
}
