//! BT5-012 Monochromon（モノクロモン） — Red Digimon, Lv.4, DP 5000, play cost 6, Champion, [Ankylosaur], Data.
//! Digivolve: Red Lv.3: Cost 1.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//!         [When Attacking] Lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Blocker＞: printed `Property::Blocker`.
//! - `[When Attacking]` lose 2 memory: `Op::GainMemory { delta: -2 }` (the sign is from the
//!   controller's point of view; the engine signs it for the controller). No decision.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT5-012",
    name: "モノクロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::ANKYLOSAUR],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_blocker_icon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT5-012"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    #[test]
    fn attacking_loses_two_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        let mut a = inst(1, &["BT5-012"]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        g.players[1].security = vec!["BT5-012".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "3 − 2 = 1 (controller lost 2 memory)"
        );
    }
}
