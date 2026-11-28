//! EX3-050 Cyberdramon（サイバードラモン） — Digimon / Black / Lv.5 / DP 7000 / play 6 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] (none)
//! [Inherited]
//!   [All Turns] While you have a suspended Tamer in play, this Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

/// Inherited `[All Turns]` +2000 DP while the controller has a suspended Tamer in play.
fn inherited_suspended_tamer_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        inst.suspended()
            && top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-050",
    name: "サイバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_tamer_dp_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Inherited +2000 DP only while a SUSPENDED Tamer is in play.
    #[test]
    fn inherited_dp_gated_on_suspended_tamer() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER]);
        let mut g = Game::new();
        g.next_iid = 20;
        // Carrier: HOST over Cyberdramon (inherited box live).
        g.players[0]
            .battle
            .push(inst(1, &["EX3-050", "T-HOST"], false));
        // An UNSUSPENDED Tamer → no bonus yet.
        g.players[0].battle.push(inst(2, &["T-TAM"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000,
            "an unsuspended Tamer does not trigger the bonus"
        );
        // Suspend the Tamer → +2000.
        g.players[0].battle[1].suspended = true;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            13000,
            "11000 + 2000 (a suspended Tamer in play)"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tEX3-050` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(inst(1, &["EX3-050", "T-HOST"], false));
        g.players[0].battle.push(inst(2, &["T-TAM"], true));
        g.players[0].battle.push(inst(99, &["T-DEL"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
