//! BT1-035 Leomon（レオモン） — Blue Lv.4 Digimon, DP 5000, play cost 5, Champion, [Beastkin], Vaccine.
//! Digivolve: cost 2 from a Lv.3 Blue.
//! Effect: [On Deletion] Gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! Printed `[On Deletion]` (`ActiveAt::Top`): when Leomon is deleted, its controller gains 2
//! memory (`Op::GainMemory { delta: 2 }`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-035",
    name: "レオモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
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
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Gain 2 memory.",
            "【消滅時】メモリーを+2する。",
            "【消滅時】記憶體+2。",
            "【消灭时】内存值+2。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 2,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A big opponent attacker to delete Leomon in battle.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn on_deletion_gains_two_memory_for_the_controller() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (p1 attacks)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // on p1's side so the turn doesn't end on the attack
        g.players[0].battle.push(stack_of(1, &["BT1-035"], true)); // Leomon (5000), suspended target
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false)); // 8000 attacker
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // Leomon deleted
        assert_eq!(crate::memory_from(c, 0), before + 2); // controller (p0) gained 2 memory
    }
}
