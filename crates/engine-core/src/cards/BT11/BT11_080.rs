//! BT11-080 Devimon（デビモン） — Purple Digimon, Lv.4, DP 5000, play cost 5, Champion, [Fallen Angel], Virus.
//! Digivolve: Purple Lv.3: Cost 2 / Yellow Lv.3: Cost 2.
//! Effect: [Your Turn] While you have a yellow Digimon or Tamer in play, this Digimon gains ＜Rush＞
//!         (This Digimon may attack the turn it was played) and ＜Retaliation＞. (When this Digimon
//!         is deleted in battle, delete the Digimon it battled.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// "a yellow Digimon or Tamer in play" — any controller battle-area card (Digimon OR Tamer) whose
/// top is yellow.
fn yellow_digimon_or_tamer(d: &FieldCard<'_>) -> bool {
    (d.is_digimon() || d.is_tamer()) && d.has_color(Color::Yellow)
}

pub static CARD: CardDef = CardDef {
    number: "BT11-080",
    name: "デビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
                    yellow_digimon_or_tamer(d)
                })
            },
            grants: &[
                Modifier::Keyword(Property::Rush),
                Modifier::Keyword(Property::Retaliation),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "Yeltamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YELLOW_DIGI: CardDef = CardDef {
        number: "T-YD",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] + a yellow Digimon in play → gains ＜Rush＞ and ＜Retaliation＞.
    #[test]
    fn gains_rush_and_retaliation_with_yellow_digimon() {
        let reg = Registry::new(vec![&CARD, &YELLOW_DIGI]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-080"]));
        g.players[0].battle.push(inst(2, &["T-YD"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "gains ＜Rush＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "gains ＜Retaliation＞"
        );
    }

    // A yellow TAMER also satisfies "yellow Digimon or Tamer".
    #[test]
    fn yellow_tamer_also_grants() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-080"]));
        g.players[0].battle.push(inst(2, &["T-YT"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "a yellow Tamer also grants ＜Rush＞"
        );
    }

    // Regression: "a yellow Digimon or Tamer in play" is the card's CURRENT colour. A
    // printed-purple Digimon (a second Devimon) an effect made yellow (§2-2 gained colour, Q1728)
    // IS yellow → ＜Rush＞. (The printed read answered "purple" and withheld it.)
    #[test]
    fn gains_rush_with_a_digimon_that_is_yellow_only_by_effect() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-080"]));
        let mut ally = inst(2, &["BT11-080"]); // printed PURPLE
        ally.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(ally);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Rush));
    }

    // No yellow card in play → no grant.
    #[test]
    fn no_grant_without_yellow() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-080"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Rush),
            "no yellow ⇒ no ＜Rush＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "no yellow ⇒ no ＜Retaliation＞"
        );
    }

    // [Your Turn] only — on the opponent's turn the grant is off even with a yellow Digimon.
    #[test]
    fn off_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &YELLOW_DIGI]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-080"]));
        g.players[0].battle.push(inst(2, &["T-YD"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Rush),
            "[Your Turn] off on opponent turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes ＜Rush＞/＜Retaliation＞ (proven
    /// via `has_keyword` above), so the fold lands a `MOD\tBT11-080` record.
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
        let reg = Registry::new(vec![&CARD, &YELLOW_DIGI, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT11-080"]));
        g.players[0].battle.push(inst(2, &["T-YD"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Rush)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
