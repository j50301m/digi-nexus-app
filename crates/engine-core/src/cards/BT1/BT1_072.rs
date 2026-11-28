//! BT1-072 Woodmon（ウッドモン） — Green Lv.4 Digimon, DP 6000, play cost 5, Champion, [Vegetation], Virus.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead.)
//!         [When Attacking] Lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Blocker＞ printed icon = `Property::Blocker`.
//! - `[When Attacking] Lose 2 memory` = `Op::GainMemory { delta: -2 }` (a negative gain) for the
//!   controller (§4-1: memory may go negative, so this is unconditional).

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-072",
    name: "ウッドモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::VEGETATION],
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
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(CARD.digivolve[0].colors, &[Color::Green]);
    }

    #[test]
    fn when_attacking_loses_two_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        let mut atk = stack_of(1, &["BT1-072"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        // 3 - 2 = 1 memory on p0's side (and an unblocked player attack ends the turn separately).
        assert_eq!(crate::memory_from(e.committed(), 0), 1);
    }
}
