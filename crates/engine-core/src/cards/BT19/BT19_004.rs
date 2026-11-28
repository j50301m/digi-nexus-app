//! BT19-004 Tokomon（トコモン） — Digimon (Digi-Egg) / Green / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn] While you have another green Digimon, this Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

/// "While you have another green Digimon" — a green Digimon the controller owns that is NOT the
/// carrier this egg sits under.
fn plus2000_while_another_green_condition(pctx: &PersistentCtx) -> bool {
    // "another green Digimon": each instance's CURRENT colour (— a treated-as-green
    // Digimon counts; `Filter::color` in-fold deliberately reads printed, so ask per-instance).
    pctx.game.battle(pctx.controller).any(|i| {
        Some(i.iid()) != pctx.self_iid.clone()
            && top_card_def(pctx.game, pctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() && d.has_color(Color::Green))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT19-004",
    name: "トコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: plus2000_while_another_green_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (Tokomon buried) — a green Digimon.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // ANOTHER green Digimon.
    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-green Digimon (does NOT satisfy the gate).
    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] + another green Digimon in play → carrier gets +2000 DP.
    #[test]
    fn plus_2000_with_another_green_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &GREEN]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0]
            .battle
            .push(stack_of(1, &["BT19-004", "T-HOST"])); // carrier (iid 1)
        g.players[0].battle.push(stack_of(2, &["T-GRN"])); // another green
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // 3000 + 2000
    }

    // Regression: "another green Digimon" is the other Digimon's CURRENT colour. A
    // printed-blue Digimon an effect made green (§2-2 gained colour, Q1728) IS green → +2000. (The
    // printed read answered "blue" and withheld it.)
    #[test]
    fn plus_2000_with_another_digimon_that_is_green_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &HOST, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT19-004", "T-HOST"]));
        let mut other = stack_of(2, &["T-BLU"]); // printed BLUE
        other.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(other);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000);
    }

    // No bonus when the only other friendly is non-green, when alone, or on the opponent's turn.
    #[test]
    fn no_bonus_without_another_green_or_off_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &GREEN, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        // Carrier alone (the carrier itself is green but "another" excludes it).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT19-004", "T-HOST"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000, "alone → no bonus");
        // Add only a non-green friendly → still no bonus.
        g.players[0].battle.push(stack_of(2, &["T-BLU"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "non-green doesn't count"
        );
        // Add another green, but on the opponent's turn → [Your Turn] inactive.
        g.players[0].battle.push(stack_of(3, &["T-GRN"]));
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "opponent's turn → inactive"
        );
        g.turn = 0;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "your turn + another green → +2000"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT19-004` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &GREEN, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT19-004", "T-HOST"]));
        g.players[0].battle.push(stack_of(2, &["T-GRN"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
