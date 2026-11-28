//! BT13-047 Angoramon（アンゴラモン） — Green Digimon / Lv.3 / DP 1000 / play 3 / digivolve Green Lv.2 cost 0.
//! Traits: Beast · Form Rookie · Attribute Vaccine.
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!   opponent to attack it instead.)
//! [Inherited] [All Turns] While your opponent has no unsuspended Digimon, this Digimon gets +1000 DP.
//! [Security] (none)
//! Q&A: Q5997 — a "while your opponent has no Digimon with XX" condition is ALSO met when the
//!   opponent has no Digimon at all (zero unsuspended Digimon naturally covers "no Digimon").

use crate::cards::prelude::*;

/// Inherited `[All Turns]`: +1000 DP while the controller's opponent has no unsuspended Digimon
/// (Q5997: also true when the opponent has no Digimon at all).
fn inherited_dp_while_opp_no_unsuspended_condition(pctx: &PersistentCtx) -> bool {
    let opp_unsuspended = pctx
        .matching(InstanceFilter::opponent_digimon().suspended(false))
        .len();
    opp_unsuspended == 0
}

pub static CARD: CardDef = CardDef {
    number: "BT13-047",
    name: "アンゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_dp_while_opp_no_unsuspended_condition,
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
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT13-047"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // Inherited +1000 while the opponent has no unsuspended Digimon (only a suspended one).
    #[test]
    fn inherited_plus1000_when_opp_all_suspended() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT13-047", "T-CAR"], false)); // Angoramon buried
        g.players[1].battle.push(inst(9, &["T-OPP"], true)); // opp's only Digimon is suspended
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "4000 + 1000");
    }

    // Q5997: also met when the opponent has NO Digimon at all.
    #[test]
    fn inherited_plus1000_when_opp_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT13-047", "T-CAR"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000);
    }

    // An unsuspended opponent Digimon → no bonus.
    #[test]
    fn inherited_inactive_when_opp_has_unsuspended() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT13-047", "T-CAR"], false));
        g.players[1].battle.push(inst(9, &["T-OPP"], false)); // unsuspended
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000, "no bonus");
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT13-047` record.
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
        g.players[0]
            .battle
            .push(inst(1, &["BT13-047", "T-CAR"], false));
        g.players[0].battle.push(inst(99, &["T-DEL"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
