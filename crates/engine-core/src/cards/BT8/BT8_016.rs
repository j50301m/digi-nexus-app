//! BT8-016 MasterTyrannomon（マスターティラノモン） — Red/Green Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Dinosaur],
//! Vaccine.
//! Digivolve: Red/Green Lv.4: Cost 4.
//! Effect: [Your Turn] All of your Digimon with [Tyrannomon] in their names gain ＜Security Attack +1＞.
//!         (This Digimon checks 1 additional security card.)
//! Inherited: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//! Security: (none)
//!
//! Q&A references: Q1702.

use crate::card_query::catalog::bt8_016 as query;
use crate::cards::prelude::*;

/// "a Digimon with [Tyrannomon] in its name" — alias-aware, Digimon only (the grant lands on field
/// Digimon).
fn is_tyrannomon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::PRINTED_1)
}

pub static CARD: CardDef = CardDef {
    number: "BT8-016",
    name: "マスターティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    persistent: &[
        // [Your Turn] all of YOUR [Tyrannomon]-named Digimon (incl. self, Q1702) gain ＜Security Attack +1＞.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(is_tyrannomon),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
            },
        },
        // [Inherited] printed ＜Security Attack +1＞ — the carrier this sits under checks 1 extra.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Tyrannomon]-named friendly Digimon (name-contains).
    static TYRANNOMON: CardDef = CardDef {
        number: "T-TYR",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-Tyrannomon friendly Digimon — never granted.
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A carrier top to bury MasterTyrannomon (for the inherited box).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1702: on YOUR turn, MasterTyrannomon grants ＜Security Attack +1＞ to itself (it is a
    // [Tyrannomon]-named Digimon) AND to your other [Tyrannomon]-named Digimon; a non-Tyrannomon
    // gets nothing.
    #[test]
    fn your_turn_grants_to_all_tyrannomon_incl_self() {
        let reg = Registry::new(vec![&CARD, &TYRANNOMON, &OTHER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.players[0].battle.push(inst(1, &["BT8-016"])); // MasterTyrannomon (the source)
        g.players[0].battle.push(inst(2, &["T-TYR"])); // another [Tyrannomon]
        g.players[0].battle.push(inst(3, &["T-OTH"])); // a non-Tyrannomon
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "Q1702: MasterTyrannomon grants the keyword to itself"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "another [Tyrannomon] is granted ＜Security Attack +1＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::SecurityAttack(1)),
            "a non-Tyrannomon is not granted"
        );
    }

    // [Your Turn] gate: on the OPPONENT's turn the grant is off (even self loses it).
    #[test]
    fn off_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &TYRANNOMON]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → [Your Turn] not live
        g.players[0].battle.push(inst(1, &["BT8-016"]));
        g.players[0].battle.push(inst(2, &["T-TYR"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "off on opp turn (self)"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "off on opp turn (other)"
        );
    }

    // The grant is YOUR Digimon only — an opponent's [Tyrannomon] is never granted.
    #[test]
    fn does_not_grant_to_opponent_tyrannomon() {
        let reg = Registry::new(vec![&CARD, &TYRANNOMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT8-016"]));
        g.players[1].battle.push(inst(10, &["T-TYR"])); // opponent's [Tyrannomon]
        assert!(
            !crate::has_keyword(&g, &reg, 10, Property::SecurityAttack(1)),
            "the opponent's [Tyrannomon] is not granted (your Digimon only)"
        );
    }

    // inherited ＜Security Attack +1＞: while buried under a carrier, the carrier checks 1 extra.
    #[test]
    fn inherited_security_attack_on_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT8-016", "T-CAR"])); // carrier over MasterTyrannomon
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "the inherited ＜Security Attack +1＞ grants to the carrier"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — persistent[1] (inherited) contributes ＜Security Attack
    /// +1＞ (proven above), so the fold lands a `MOD\tBT8-016` record.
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
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT8-016", "T-CAR"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1))); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
