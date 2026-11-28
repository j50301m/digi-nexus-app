//! BT3-081 Devidramon（デビドラモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Evil Dragon], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: (none)
//!
//! Whole-card ownership: the only box is the inherited `[On Deletion] Gain 1 memory` (unconditional
//! — no "if it's your turn" qualifier). `When::OnDeletion` + `ActiveAt::Inherited` →
//! `Op::GainMemory { delta: 1 }` for the carrier's controller (the BT3-079 Tsukaimon idiom).

use crate::cards::prelude::*;

fn on_deletion_gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-081",
    name: "デビドラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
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
    traits: &[crate::TypeTrait::EVIL_DRAGON],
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
            run: |ctx| on_deletion_gain(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Devidramon under a weak top; the stack loses a battle and is deleted on the controller's own
    // turn → +1 memory.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT3-081", "T-TOP"], false)]; // 3000, the attacker
        g.players[1].battle = vec![inst(2, &["T-ATK"], true)]; // suspended 5000 — the stack dies into it
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the stack was deleted"
        );
        assert_eq!(c.memory, 2, "+1 memory for the deleted stack's controller");
    }
}
