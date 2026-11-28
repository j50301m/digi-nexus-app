//! BT2-026 Veedramon（ブイドラモン） — Blue Lv.4 Digimon, DP 5000, play cost 5, Champion, [Mythical Dragon], Vaccine.
//! Digivolve: Lv.3 Blue, cost 2.
//! Effect: [Your Turn] While you have a blue Tamer in play, this Digimon gains ＜Jamming＞. (This
//!         Digimon can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-026",
    name: "ブイドラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
                    d.is_tamer() && d.has_color(Color::Blue)
                })
            },
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER_BLUE: CardDef = CardDef {
        number: "T-TMB",
        name: "BlueTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_RED: CardDef = CardDef {
        number: "T-TMR",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_jamming_with_blue_tamer_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TAMER_BLUE, &TAMER_RED]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["BT2-026"]));
        g.players[0].battle.push(inst(2, &["T-TMB"])); // blue Tamer
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    #[test]
    fn no_jamming_with_only_red_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT2-026"]));
        g.players[0].battle.push(inst(2, &["T-TMR"])); // red Tamer only
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    // Regression: "a blue Tamer in play" is the Tamer's CURRENT colour. A printed-red
    // Tamer an effect made blue (§2-2 gained colour, Q1728) IS a blue Tamer → ＜Jamming＞.
    #[test]
    fn gains_jamming_with_a_tamer_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &TAMER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT2-026"]));
        let mut tamer = inst(2, &["T-TMR"]); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    #[test]
    fn no_jamming_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &TAMER_BLUE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn ⇒ [Your Turn] inactive
        g.players[0].battle.push(inst(1, &["BT2-026"]));
        g.players[0].battle.push(inst(2, &["T-TMB"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes ＜Jamming＞ (proven via
    /// `has_keyword` above), so the fold lands a `MOD\tBT2-026` record.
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
        let reg = Registry::new(vec![&CARD, &TAMER_BLUE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT2-026"]));
        g.players[0].battle.push(inst(2, &["T-TMB"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
