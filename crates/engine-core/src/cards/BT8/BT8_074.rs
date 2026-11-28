//! BT8-074 Soulmon（ソウルモン） — Purple Digimon, Lv.4, DP 4000, play cost 4, Champion, [Ghost], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When a card is trashed from your deck, gain 1 memory.
//! Security: (none)
//!
//! Whole-card ownership: the only box is the INHERITED deck-trash reactor. `When::WhenTrashedFromDeck`
//! + `ActiveAt::Inherited` (live while Soulmon sits as a digivolution card), `once_per_turn: true`
//!   (the printed [Once Per Turn]), gated to `[Your Turn]` → `Op::GainMemory { delta: 1 }` for the
//!   carrier's controller (the ST14-08 Beelzemon deck-trash idiom, here scoped to inherited + your
//!   turn). Q1759: cards merely REVEALED from the deck top (and the rest placed elsewhere) are NOT
//!   "trashed from your deck" — the event is emitted ONLY by the deck→trash op (`Op::TrashTopDeck`),
//!   never by a reveal op, so this fires only on a genuine deck mill.

use crate::cards::prelude::*;

fn deck_trash_gain_memory(ctx: &Ctx) -> RunResult {
    // [Your Turn] only — the deck-trash broadcast reaches both sides' field cards.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-074",
    name: "ソウルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
    traits: &[crate::TypeTrait::GHOST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When a card is trashed from your deck, gain 1 memory.",
            "【自分のターン】[ターンに1回]自分のデッキが破棄されたとき、メモリー+1。",
            "【我方回合】［每回合1次］我方卡組被廢除時，記憶體+1。",
            "【我方的回合】[每回合1次]当我方的卡组被丢弃时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTrashedFromDeck,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| deck_trash_gain_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] mills the top card of your deck — drives the deck-trash trigger.
    fn mill_one(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashTopDeck {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static MILLER: CardDef = CardDef {
        number: "T-MILLER",
        name: "Miller",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_one(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited: while Soulmon is a digivolution card, a deck mill on YOUR turn gains 1 memory.
    #[test]
    fn deck_trash_gains_one_memory_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT8-074", "T-TOP"])); // Soulmon under a top → inherited live
        g.players[0].battle.push(inst(2, &["T-MILLER"]));
        g.players[0].deck = vec!["D0".into(), "D1".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "+1 memory on the deck mill");
    }

    // [Once Per Turn]: a second mill the same turn does NOT gain again.
    #[test]
    fn once_per_turn_does_not_double() {
        let reg = Registry::new(vec![&CARD, &TOP, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT8-074", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-MILLER"]));
        g.players[0].deck = vec!["D0".into(), "D1".into(), "D2".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(e.committed().memory, 1);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "OPT used → no second gain");
    }

    // [Your Turn] gate: a mill on the OPPONENT's turn does NOT gain memory.
    #[test]
    fn no_gain_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &TOP, &MILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; the miller belongs to p1 but Soulmon is p0's
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT8-074", "T-TOP"])); // p0's Soulmon
        g.players[1].battle.push(inst(2, &["T-MILLER"])); // p1 mills p1's own deck
        g.players[1].deck = vec!["D0".into(), "D1".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        // p0's [Your Turn] inherited gate is closed on p1's turn (and the mill was p1's deck anyway).
        assert_eq!(e.committed().memory, 0);
    }
}
