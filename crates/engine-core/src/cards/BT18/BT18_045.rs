//! BT18-045 Pomumon（ポームモン） — Digimon / Green / Lv.3 / DP 2000 / play cost 3 / Rookie / Data / [Vegetation].
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [All Turns] While this Digimon is suspended, all of your other Digimon get +1000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// `[All Turns]` `Scope::YourOther`: while THIS Pomumon is suspended, +1000 DP to the controller's
/// OTHER Digimon. The closure runs once per recipient; the gate reads the SOURCE's suspended state.
fn while_self_suspended_other_plus_1000_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| inst.suspended())
}

pub static CARD: CardDef = CardDef {
    number: "BT18-045",
    name: "ポームモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourOther,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: while_self_suspended_other_plus_1000_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // While Pomumon (iid 1) is suspended, the OTHER Digimon (iid 2) gets +1000 DP; Pomumon itself is
    // not buffed (Scope::YourOther). When Pomumon is unsuspended, no buff.
    #[test]
    fn other_plus_1000_only_while_self_suspended() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-045"], true)); // Pomumon SUSPENDED
        g.players[0].battle.push(inst(2, &["T-OTH"], false)); // the other Digimon
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000 + 1000,
            "other Digimon +1000 while Pomumon suspended"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "Pomumon itself is not buffed (YourOther)"
        );
        // Unsuspend Pomumon → the buff drops.
        g.players[0].battle[0].suspended = false;
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "no buff while Pomumon is unsuspended"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 2 (the beneficiary, NOT the source) to consult its modifiers — Pomumon's persistent
    /// contributes +1000 while suspended (proven via `effective_dp` above), so the fold lands a
    /// `MOD\tBT18-045` record.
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
        let reg = Registry::new(vec![&CARD, &OTHER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT18-045"], true)); // source, stays alive, suspended
        g.players[0].battle.push(inst(2, &["T-OTH"], false)); // beneficiary
        g.players[0].battle.push(inst(99, &["T-DEL"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 2), 6000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 2),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
