//! BT13-052 SymbareAngoramon（ジンバーアンゴラモン） — Green Digimon / Lv.4 / DP 5000 / play 5 / digivolve: Green Lv.3 cost 2.
//! Traits: Beastkin · Form Champion · Attribute Vaccine.
//! [Effect] ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Inherited] [All Turns] While your opponent has no unsuspended Digimon, this Digimon gets +1000 DP.
//! [Security] (none)
//! Q&A: Q2294 — a "while your opponent has no Digimon with XX" condition is ALSO met when the opponent
//!   has NO Digimon at all. So the +1000 holds when the opponent has zero unsuspended Digimon (incl.
//!   zero Digimon entirely).

use crate::cards::prelude::*;

/// The inherited `[All Turns]` +1000 while the CARRIER's controller's OPPONENT has no UNSUSPENDED
/// Digimon (Q2294: also met when they have no Digimon at all). A static instance read (no recompute).
fn plus_1000_if_opp_no_unsuspended_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    let opp_has_unsuspended = pctx.game.battle(opp).any(|i| {
        !i.suspended()
            && top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
    });
    !opp_has_unsuspended
}

pub static CARD: CardDef = CardDef {
    number: "BT13-052",
    name: "ジンバーアンゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    properties: &[Property::Jamming],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: plus_1000_if_opp_no_unsuspended_condition,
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn jamming_printed() {
        assert!(CARD.properties.contains(&Property::Jamming));
    }

    // Inherited [All Turns] +1000 while opponent has no unsuspended Digimon.
    #[test]
    fn inherited_plus_1000_when_opp_has_no_unsuspended() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        // SymbareAngoramon buried under a carrier → its inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT13-052", "T-CAR"], false));
        // Opponent has only a SUSPENDED Digimon → "no unsuspended" → +1000.
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "7000 + 1000 (opp all suspended)"
        );
        // Opponent gains an unsuspended Digimon → no bonus.
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "opp has an unsuspended Digimon → no bonus"
        );
    }

    // Q2294: also met when the opponent has NO Digimon at all.
    #[test]
    fn q2294_met_when_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT13-052", "T-CAR"], false));
        // Opponent has zero Digimon.
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "no opponent Digimon → +1000 (Q2294)"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT13-052` record.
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
            .push(inst(1, &["BT13-052", "T-CAR"], false));
        g.players[0].battle.push(inst(99, &["T-DEL"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
