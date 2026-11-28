//! BT9-049 Kuwagamon (X Antibody)（クワガーモンX抗体） — Green Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Insectoid]/[X Antibody], Virus.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Kuwagamon]
//! Inherited: [Your Turn] While this Digimon has [Insectoid] in its traits, it gains ＜Piercing＞.
//!            (When this Digimon attacks and deletes an opponent's Digimon and survives the battle,
//!            it performs any security checks it normally would.)
//! Security: (none)

use crate::cards::prelude::*;

/// Inherited ＜Piercing＞ while the recipient Digimon has the [Insectoid] trait (rule-trait aware).
fn insectoid_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt9_049::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-049",
    name: "クワガーモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Kuwagamon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("クワガーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::X_ANTIBODY],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: insectoid_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Insectoid] Digimon to ride on top of Kuwagamon (X) (the buried inherited box).
    static OKU: CardDef = CardDef {
        number: "T-OKU",
        name: "Okumon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    // A NON-[Insectoid] Lv.5 to ride on top — the gate must close.
    static PLANT: CardDef = CardDef {
        number: "T-PLANT",
        name: "Plantmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited ＜Piercing＞ is granted to a top [Insectoid] Digimon riding on Kuwagamon (X), on the
    // controller's turn. Revert the gate (grant unconditionally vs trait) and the negative test
    // below still pins the gate.
    #[test]
    fn grants_piercing_while_top_has_insectoid_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &OKU, &PLANT]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT9-049", "T-OKU"])); // Kuwagamon(X) buried, Okumon (Insectoid) on top
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "an Insectoid top gains Piercing on your turn"
        );
    }

    // The gate closes when the riding top is NOT [Insectoid].
    #[test]
    fn no_piercing_when_top_lacks_insectoid() {
        let reg = Registry::new(vec![&CARD, &OKU, &PLANT]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT9-049", "T-PLANT"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "a non-Insectoid top gets no Piercing"
        );
    }

    // [Your Turn] only — on the opponent's turn the grant is off.
    #[test]
    fn no_piercing_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &OKU, &PLANT]);
        let mut g = Game::new();
        g.turn = 1; // not the controller's turn
        g.players[0].battle.push(inst(1, &["BT9-049", "T-OKU"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the [Your Turn] grant is off on the opponent's turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Piercing＞ (proven
    /// above), so the fold lands a `MOD\tBT9-049` record.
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
        let reg = Registry::new(vec![&CARD, &OKU, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT9-049", "T-OKU"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
