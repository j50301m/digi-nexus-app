//! EX8-002 Bukamon（プカモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser]/[DS].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [When Attacking] [Once Per Turn] If you have 0 memory, gain 1 memory.
//! Security: (none)
//!
//! - Inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`): fires
//!   when the CARRIER attacks. Gate: the controller's memory is exactly 0 (`ctx.memory_for(controller)`,
//!   the controller-signed view). If so → gain 1 memory (`Op::GainMemory { delta: 1 }`, controller-relative).
//!   No player choice.

use crate::cards::prelude::*;

/// `[When Attacking][Once Per Turn]`: if the controller has exactly 0 memory, gain 1 memory.
fn when_attacking_gain(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) != 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-002",
    name: "プカモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::DS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If you have 0 memory, gain 1 memory.",
            "【アタック時】[ターンに1回]メモリーが0なら、メモリー+1。",
            "【攻擊時】［每回合1次］若記憶體為0，記憶體+1。",
            "【攻击时】[每回合1次]若内存值为0，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_gain(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 carrier over Bukamon (so the inherited box is live when it attacks).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // 0 memory at the attack → gain 1 (p0's memory becomes +1). Revert-sensitive: no body → stays 0.
    #[test]
    fn gains_one_when_zero_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // exactly 0 for p0
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-002", "T-HOST"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 1, "gained 1 memory from 0");
    }

    // Non-zero memory → the gate fails, no gain (revert-proof gate).
    #[test]
    fn no_gain_when_memory_nonzero() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2; // p0 has 2 → gate fails
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-002", "T-HOST"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "memory unchanged when it was not 0"
        );
    }
}
