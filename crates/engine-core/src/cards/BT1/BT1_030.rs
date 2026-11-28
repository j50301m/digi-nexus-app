//! BT1-030 Gomamon（ゴマモン） — Blue Lv.3 Digimon, DP 3000, play cost 3, Rookie, [Sea Beast], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Blue.
//! Effect: (none)
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: (none)
//!
//! Inherited `[On Deletion]` (`When::OnDeletion, ActiveAt::Inherited`): live while Gomamon is a
//! digivolution card under a carrier — when that carrier is deleted, its controller gains 1
//! memory (`Op::GainMemory { delta: 1 }`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-030",
    name: "ゴマモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Gain 1 memory.",
            "【消滅時】メモリーを+1する。",
            "【消滅時】記憶體+1。",
            "【消灭时】内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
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

    // A Lv.4 carrier sitting over Gomamon (Gomamon is the digivolution card below).
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A big opponent attacker to delete the carrier in battle.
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
    fn on_deletion_gains_one_memory_for_the_controller() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (p1 attacks)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // on p1's side so the turn doesn't end on the attack
        // p0 carrier (4000) over Gomamon, suspended so it can be attacked.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-030", "T-CARR"], true));
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false)); // 8000 attacker
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // p1's 8000 attacker deletes p0's 4000 carrier ⇒ inherited [On Deletion] gains p0 1 memory.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // carrier deleted
        assert_eq!(crate::memory_from(c, 0), before + 1); // controller (p0) gained 1 memory
    }
}
