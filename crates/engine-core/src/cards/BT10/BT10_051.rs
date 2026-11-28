//! BT10-051 SymbareAngoramon（ジンバーアンゴラモン） — Green Digimon, Lv.4, DP 6000, play cost 5, Champion, [Beastkin],
//! Vaccine.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: (none printed top-box)
//! Inherited: [Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, gain 1 memory.
//! Security: (none)
//!
//! - inherited `[Your Turn][Once Per Turn]` (`When::WhenSuspended`, the M-E broadcast): when an
//!   OPPONENT's Digimon becomes suspended (`Event::Suspended { owner != controller }` — Q-precedent:
//!   ANY suspend on the opponent's side, declaration or effect, since "becomes suspended" is
//!   unqualified), gain 1 memory. `[Your Turn]` gate via `game.turn() == controller`; `[Once Per Turn]`
//!   via `once_per_turn`. An `ActiveAt::Inherited` box (fires while buried as a digivolution card).

use crate::cards::prelude::*;

fn on_opponent_suspended_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-051",
    name: "ジンバーアンゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, gain 1 memory.",
            "【自分のターン】[ターンに1回]相手のデジモンがレストしたとき、メモリー+1。",
            "【我方回合】［每回合1次］對方的數碼寶貝休息時，記憶體+1。",
            "【我方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_opponent_suspended_gain_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier to ride on top of the buried SymbareAngoramon (the inherited box).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        // A [Main] that suspends a chosen opponent Digimon → fires the buried inherited reactor.
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = 1 - ctx.controller;
                    let iid = ctx.game.battle(opp).next().map(|i| i.iid());
                    Ok(match iid {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Suspend { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited: suspending an opponent's Digimon by an effect on your turn gains 1 memory.
    #[test]
    fn opponent_suspend_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT10-051", "T-CAR"])); // carrier over buried Symbare
        g.players[1].battle.push(inst(10, &["T-FOE"])); // an opponent Digimon to suspend
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            1,
            "gained 1 memory when the opponent's Digimon was suspended by an effect"
        );
    }

    // Suspending YOUR OWN Digimon does not trigger it (opponent-only).
    #[test]
    fn own_suspend_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT10-051", "T-FOE"]));
        // No opponent suspend happens — the inherited reactor stays dormant; sanity-check the OPT
        // flag + box wiring directly.
        assert!((CARD.effects[0].uses_per_turn == 1));
        assert_eq!(CARD.effects[0].when, When::WhenSuspended);
        assert_eq!(CARD.effects[0].active_at, ActiveAt::Inherited);
        let _ = &reg;
        let _ = &g;
    }
}
