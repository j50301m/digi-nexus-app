//! BT11-049 Vegiemon（ベジーモン） — Green Digimon, Lv.4, DP 3000, play cost 4, Champion, [Carnivorous Plant],
//! Virus.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [Start of Your Turn] Gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[Start of Your Turn]` = `When::StartOf(Phase::Unsuspend)` (start of your turn = the
//!   §6-2 unsuspend phase). Gain 1 memory for the controller (`Op::GainMemory { delta: 1 }`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT11-049",
    name: "ベジーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CARNIVOROUS_PLANT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Turn]",
            "【自分のターン開始時】",
            "【我方回合開始時】",
            "【我方的回合开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Turn] Gain 1 memory.",
            "【自分のターン開始時】メモリー+1。",
            "【我方回合開始時】記憶體+1。",
            "【我方的回合开始时】内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: gain 1 memory when one AdvancePhase processes the Unsuspend phase.
    #[test]
    fn start_of_turn_gains_one_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT11-049"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            1,
            "+1 memory at the start of the turn"
        );
    }
}
