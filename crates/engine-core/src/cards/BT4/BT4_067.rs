//! BT4-067 Sealsdramon（シールズドラモン） — Black Digimon, Lv.4, DP 6000, play cost 5, Champion, [Cyborg]/[D-Brigade], Virus.
//! Digivolve: cost 2 from a Lv.3 Black.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!         opponent to attack it instead.)
//!         [When Attacking] Lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Blocker＞: printed `Property::Blocker` icon (§16-5), no `effects` entry.
//! - `[When Attacking] Lose 2 memory`: a `When::WhenAttacking` self-trigger (no target gate) → the
//!   controller loses 2 (`Op::GainMemory { delta: -2 }`).
//!
//! The dump once held `dp: null` here — a promo printing overwriting the base row. The base row
//! now reads 6000, the same as the printed card.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-067",
    name: "シールズドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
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
    fn when_attacking_loses_two_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2; // not turn 1 ⇒ no summoning sickness
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT4-067"]));
        g.players[1].security = vec!["x".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 1, "lost 2 memory (3 → 1)");
    }
}
