//! EX3-046 Commandramon（コマンドラモン） — Digimon / Black / Lv.3 / DP 2000 / play 3 / Rookie / Virus /
//!   [Cyborg]/[D-Brigade].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect]
//!   ＜Decoy ([D-Brigade])＞ (When one of your other Digimon with [D-Brigade] in its traits would be
//!     deleted by an opponent's effect, you may delete this Digimon to prevent that deletion.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! - printed icon ＜Decoy＞ by TRAIT (§16-18) — `Property::Decoy { traits: ["D-ブリガード"] }`. The
//!   engine's `Sim::decoy_prevent_leave` handles the protector sacrifice; the def only declares the
//!   protected set. Modelled after BT3-059 (vanilla Commandramon stats) + ST19-02 Junkmon (Decoy by
//!   trait).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX3-046",
    name: "コマンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
    properties: &[Property::Decoy {
        colors: &[],
        traits: &["D-ブリガード"],
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Another [D-Brigade] Digimon (the protected target).
    static BRIG: CardDef = CardDef {
        number: "T-BRIG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };

    // An opponent Option that deletes 1 of YOUR (p0's) [D-Brigade] Digimon by effect.
    fn delete_brigade(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(
            crate::FilterData::opponent_digimon()
                .with_trait(const { &crate::TraitRef::test_exact("D-ブリガード") }),
            false,
        )?
        else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[], // colourless test helper → no §4-22 colour requirement
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_brigade(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Decoy ([D-Brigade])＞: an opponent effect would delete p0's OTHER [D-Brigade] Digimon; by
    // deleting Commandramon, that Digimon isn't deleted. p1 is the turn player (their Option deletes).
    #[test]
    fn decoy_prevents_deletion_of_another_brigade() {
        let reg = Registry::new(vec![&CARD, &BRIG, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's effect deletes
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // memory on p1's side so they can act
        g.next_iid = 10;
        // p0 controls Commandramon (the Decoy) + another [D-Brigade] Digimon (protected).
        g.players[0].battle = vec![inst(1, &["EX3-046"]), inst(2, &["T-BRIG"])];
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // p1 picks which [D-Brigade] to delete → the protected one (iid 2).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&2) && options.contains(&1) =>
                {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                // p0's ＜Decoy＞ offer: sacrifice Commandramon (iid 1) to save iid 2.
                DecisionKind::ChooseDigimon { options, .. } if options == vec![1] => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the protected [D-Brigade] Digimon survives (Decoy paid)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Commandramon was deleted as the ＜Decoy＞ cost"
        );
    }
}
