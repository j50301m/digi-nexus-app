//! EX1-057 Wizardmon（ウィザーモン） — Digimon / Purple / Lv.4 / DP 3000 / play cost 5 / Champion / Data / [Wizard].
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon it
//!         was battling.)
//! Inherited: [Your Turn] All of your Digimon with ＜Retaliation＞ gain ＜Rush＞. (This Digimon can
//!         attack the turn it comes into play.)
//! Security: (none)
//!
//! - printed ＜Retaliation＞ = `Property::Retaliation` (§16-13, engine-fixed trigger keyword).
//! - inherited `[Your Turn]` board grant: "all of your Digimon WITH ＜Retaliation＞ gain ＜Rush＞" —
//!   a keyword-conditioned board-wide keyword grant. Expressed as a `Persistent` with
//!   `scope: Scope::YourAll` + `PersistentApply::KeywordGate { reads: Retaliation, grants: [Rush] }`
//!   (BT11-086 Mervamon precedent). `KeywordGate` reads each recipient's EFFECTIVE ＜Retaliation＞
//!   keyword via the recursion-bounded BASE keyword pass, so future entrants that gain ＜Retaliation＞
//!   are covered on read (no re-fire needed). `ActiveAt::Inherited` (this box is live while Wizardmon
//!   is a digivolution card under a higher Digimon), `TurnScope::YourTurn`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX1-057",
    name: "ウィザーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    // printed ＜Retaliation＞.
    properties: &[Property::Retaliation],
    // inherited [Your Turn]: all of your ＜Retaliation＞ Digimon gain ＜Rush＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::KeywordGate {
            reads: Property::Retaliation,
            grants: &[Property::Rush],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 Purple source under which Wizardmon's inherited box rides.
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ＜Retaliation＞ Digimon (should gain ＜Rush＞ from the inherited box).
    static RETAL_MON: CardDef = CardDef {
        number: "T-RET",
        name: "Retmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Retaliation],
        ..CardDef::EMPTY
    };
    // A plain Digimon (no ＜Retaliation＞ → gains nothing).
    static PLAIN_MON: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Wizardmon prints ＜Retaliation＞ on its top.
    #[test]
    fn prints_retaliation() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-057"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    // Inherited [Your Turn]: with Wizardmon buried under a Digimon, on the controller's turn every
    // friendly ＜Retaliation＞ Digimon gains ＜Rush＞; a plain Digimon and the opponent get nothing.
    #[test]
    fn inherited_grants_rush_to_retaliation_digimon_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST3, &RETAL_MON, &PLAIN_MON]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.next_iid = 50;
        // The carrier: HOST3 on top with Wizardmon as its digivolution card (inherited box live).
        g.players[0].battle.push(inst(1, &["EX1-057", "T-HOST3"]));
        g.players[0].battle.push(inst(2, &["T-RET"])); // a friendly ＜Retaliation＞ Digimon
        g.players[0].battle.push(inst(3, &["T-PLN"])); // a friendly plain Digimon
        g.players[1].battle.push(inst(10, &["T-RET"])); // an OPPONENT ＜Retaliation＞ Digimon
        // The carrier itself (HOST3 top) has ＜Retaliation＞ from buried Wizardmon? No — Wizardmon's
        // printed keyword is on WIZARDMON's top, which is now a digivolution card, so the carrier's
        // top (HOST3) does NOT print ＜Retaliation＞; it gets no ＜Rush＞ either.
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Rush),
            "friendly ＜Retaliation＞ gains ＜Rush＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Rush),
            "plain Digimon gains nothing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 10, Property::Rush),
            "opponent gains nothing"
        );
    }

    // [Your Turn] gating: on the OPPONENT's turn the grant is dormant.
    #[test]
    fn inherited_dormant_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST3, &RETAL_MON]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller is p0)
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-057", "T-HOST3"]));
        g.players[0].battle.push(inst(2, &["T-RET"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "dormant on the opponent's turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 2 (the beneficiary, NOT the source) to consult its modifiers — Wizardmon's inherited
    /// board-wide gate contributes ＜Rush＞ (proven above), so the fold lands a `MOD\tEX1-057`
    /// record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST3, &RETAL_MON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX1-057", "T-HOST3"])); // source, stays alive
        g.players[0].battle.push(inst(2, &["T-RET"])); // beneficiary
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 2, Property::Rush)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
