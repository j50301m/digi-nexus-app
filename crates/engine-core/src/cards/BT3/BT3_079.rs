//! BT3-079 Tsukaimon（ツカイモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [On Deletion] Gain 1 memory.
//! Security: (none)
//!
//! Whole-card ownership: the only box is the inherited `[On Deletion] Gain 1 memory` (no "if it's
//! your turn" qualifier, unlike BT2-010 — this gain is unconditional). `When::OnDeletion` +
//! `ActiveAt::Inherited` (live while Tsukaimon is a digivolution card under the deleted Digimon) →
//! `Op::GainMemory { delta: 1 }` for the carrier's controller.

use crate::cards::prelude::*;

fn on_deletion_gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-079",
    name: "ツカイモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::MAMMAL],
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
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Tsukaimon sits UNDER a weak top; that stack attacks a bigger suspended Digimon, loses the
    // battle and is deleted — the inherited [On Deletion] gains the controller 1 memory. Unlike
    // BT2-010 this fires regardless of whose turn it is, so this drives the OPPONENT's turn.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — gain is unconditional, so it still fires
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -2;
        g.next_iid = 10;
        // p0's stack (TOP over Tsukaimon, 2000) is suspended; p1 (turn player) attacks into it.
        g.players[0].battle = vec![inst(1, &["BT3-079", "T-TOP"], true)];
        g.players[1].battle = vec![inst(2, &["T-ATK"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the stack was deleted"
        );
        // p0-signed memory: a +1 gain for p0 moves -2 toward 0 → -1.
        assert_eq!(c.memory, -1, "+1 memory for the deleted stack's controller");
    }
}
