//! BT2-010 Biyomon（ピヨモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Bird], Vaccine.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Deletion] If it's your turn, gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` self-trigger (`When::OnDeletion`): when this Digimon is deleted, gain 1 memory
//! — but only on the controller's own turn (`ctx.game.turn() == ctx.controller`).

use crate::cards::prelude::*;

fn on_deletion(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your turn"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-010",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::BIRD],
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
            "[On Deletion] If it's your turn, gain 1 memory.",
            "【消滅時】自分のターンのとき、メモリーを+1する。",
            "【消滅時】我方回合時，記憶體+1。",
            "【消灭时】当处于我方的回合时，内存值+1。",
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // "[On Deletion] If it's YOUR turn" — "your" = Biyomon's CONTROLLER. So Biyomon must be
    // deleted on its own controller's turn. p0 (turn player) owns Biyomon (2000) and attacks p1's
    // suspended ATTACKER (5000); Biyomon loses the battle and is deleted on p0's turn → +1 memory.
    #[test]
    fn gains_memory_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn — and p0 controls Biyomon, so it IS "your turn" for the effect
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT2-010"], false)]; // p0's Biyomon (2000), the attacker
        g.players[1].battle = vec![inst(2, &["T-ATK"], true)]; // suspended 5000 — Biyomon dies into it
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
            "Biyomon deleted in battle"
        );
        assert_eq!(c.memory, 2, "+1 memory on the controller's own turn");
    }

    // On the OPPONENT's turn (p1 attacks our Biyomon), no memory is gained (not "your turn").
    #[test]
    fn no_memory_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's (opponent's) turn — Biyomon belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT2-010"], true)]; // p0's Biyomon, suspended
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
            "Biyomon deleted"
        );
        assert_eq!(c.memory, -3, "no memory gain on the opponent's turn");
    }
}
