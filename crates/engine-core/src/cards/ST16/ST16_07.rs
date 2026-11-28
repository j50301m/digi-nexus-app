//! ST16-07 Meramon（メラモン） — Purple Digimon, Lv.4, DP 6000, play cost 5, Champion, [Flame], Data.
//! Digivolve: cost 2 from a Lv.3 Purple.
//! Effect: [On Deletion] Gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! Printed `[On Deletion]` (`ActiveAt::Top`): when Meramon is deleted, its controller gains 1
//! memory (`Op::GainMemory { delta: 1 }`).

use crate::cards::prelude::*;

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST16-07",
    name: "メラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::FLAME],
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
            "[On Deletion] Gain 1 memory.",
            "【消滅時】メモリー+1。",
            "【消滅時】記憶體+1。",
            "【消灭时】内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A big opponent attacker to delete Meramon in battle.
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
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (p1 attacks)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // on p1's side so the turn doesn't end on the attack
        // p0's Meramon (6000), suspended so it can be attacked.
        g.players[0].battle.push(stack_of(1, &["ST16-07"], true));
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false)); // 8000 attacker
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // p1's 8000 attacker deletes p0's 6000 Meramon ⇒ [On Deletion] gains p0 1 memory.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // Meramon deleted
        assert_eq!(crate::memory_from(c, 0), before + 1); // controller (p0) gained 1 memory
    }
}
