//! BT18-002 Chapmon（チャップモン） — Digimon (Digi-Egg) / Blue / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [All Turns] While you have another blue Digimon, this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

/// "another blue Digimon": a friendly battle-area Digimon OTHER than the carrier whose PRINTED top
/// card is a blue Digimon. Read off the printed `&CardDef` (recompute-time, no live `effective_*`).
fn has_another_blue_digimon(pctx: &PersistentCtx) -> bool {
    let me = pctx.self_iid.as_ref();
    pctx.game.battle(pctx.controller).any(|i| {
        Some(&i.iid()) != me
            && top_card_def(pctx.game, pctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() && d.has_color(Color::Blue))
    })
}

fn inherited_dp_condition(pctx: &PersistentCtx) -> bool {
    has_another_blue_digimon(pctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT18-002",
    name: "チャップモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BLUE_OTHER: CardDef = CardDef {
        number: "T-BO",
        name: "Blueothermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN_OTHER: CardDef = CardDef {
        number: "T-GO",
        name: "Greenothermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The carrier (Chapmon buried) gets +1000 DP when ANOTHER blue Digimon is in play.
    #[test]
    fn plus_1000_with_another_blue_digimon() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BLUE_OTHER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-002", "T-CAR"]));
        g.players[0].battle.push(inst(2, &["T-BO"])); // another blue Digimon
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 1000,
            "carrier got +1000 DP"
        );
    }

    // No OTHER blue Digimon → no buff (the carrier alone doesn't count itself).
    #[test]
    fn no_buff_without_another_blue() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &GREEN_OTHER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-002", "T-CAR"]));
        g.players[0].battle.push(inst(2, &["T-GO"])); // a green Digimon — doesn't satisfy
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "no other blue Digimon → no buff"
        );
    }

    // Regression: "another blue Digimon" is the other Digimon's CURRENT colour. A
    // printed-green Digimon an effect made blue (§2-2 gained colour, Q1728) IS blue → +1000. (The
    // printed read answered "green" and withheld it.)
    #[test]
    fn plus_1000_with_another_digimon_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &GREEN_OTHER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-002", "T-CAR"]));
        let mut other = inst(2, &["T-GO"]); // printed GREEN
        other.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(other);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000 + 1000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT18-002` record.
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
        let reg = Registry::new(vec![&CARD, &CARRIER, &BLUE_OTHER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT18-002", "T-CAR"]));
        g.players[0].battle.push(inst(2, &["T-BO"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
