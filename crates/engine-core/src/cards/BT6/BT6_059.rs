//! BT6-059 Machmon（マッハモン） — Black Digimon, Lv.4, DP 5000, play cost 4, Champion, [Cyborg], Vaccine.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: ＜Decoy (Black)＞ (When one of your other black Digimon would be deleted by an
//!         opponent's effect, you may delete this Digimon to prevent that deletion.)
//! Inherited: (none)
//! Security: (none)
//!
//! A5 (§16-18): a printed ＜Decoy (Black)＞ icon — `Property::Decoy { colors: &[Color::Black] }`.
//! The Decoy poll lives in the engine's would-be-deleted path (it protects ANOTHER black Digimon by
//! deleting Machmon); a printed icon is a top-only `properties` entry.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-059",
    name: "マッハモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Decoy {
        colors: &[Color::Black],
        traits: &[],
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACKMON: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A colourless [Main] "delete 1 of your opponent's Digimon" — an opponent-effect deletion.
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(t),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Decoy (Black)＞: an opponent's effect would delete p0's OTHER black Digimon; by deleting
    // Machmon, that Digimon isn't deleted.
    #[test]
    fn decoy_saves_a_black_digimon_from_an_opponents_effect() {
        let reg = Registry::new(vec![&CARD, &BLACKMON, &KILL]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT (p1) is acting / it's their effect
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-059"])); // Machmon (the Decoy)
        g.players[0].battle.push(stack_of(3, &["T-BLK"])); // the black Digimon to protect
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // p1 targets the black Digimon (iid 3).
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![3])),
            StepResult::AwaitDecision
        );
        // ＜Decoy＞: p0 may delete Machmon (iid 1) to prevent. Choose to.
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 3)); // black Digimon saved
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // Machmon deleted as the cost
    }
}
