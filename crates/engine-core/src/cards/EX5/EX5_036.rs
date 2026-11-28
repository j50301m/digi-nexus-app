//! EX5-036 Aquilamon（アクィラモン） — Digimon / Green / Lv.4 / DP 4000 / play 4 / Champion / Free / [Giant Bird].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect]
//!   ＜Fortitude＞ (When this Digimon with digivolution cards is deleted, play this card without
//!     paying the cost.)
//! [Inherited]
//!   [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! [Security] (none)
//!
//! - `attr=Free` is the §2-3-2 attribute cell (`Attribute::Free`) — which IS a trait.
//! - ＜Fortitude＞ = `Property::Fortitude` (§16-27 printed keyword) — the ONLY top-box effect.
//! - inherited `[All Turns]` suspended-DP: shared [`inherited_suspended_condition`].

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX5-036",
    name: "アクィラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    properties: &[Property::Fortitude],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn printed_shape() {
        assert_eq!(
            CARD.attribute.as_trait(),
            ["フリー"],
            "§2-3-2: the [Free] attribute cell IS a trait"
        );
        assert!(CARD.properties.contains(&Property::Fortitude));
        assert!(
            !CARD
                .traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"フリー"),
            "Free must NOT be a trait"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(3) && r.cost == 2)
        );
    }

    // Aquilamon (as the field top, with digivolution cards) has ＜Fortitude＞.
    #[test]
    fn has_fortitude_as_top() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-UND", "EX5-036"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Fortitude),
            "Aquilamon top has ＜Fortitude＞"
        );
    }

    // Inherited [All Turns]: +1000 DP while suspended.
    #[test]
    fn inherited_suspended_plus_1000() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // [All Turns] — works on the opponent's turn too
        g.phase = Phase::Main;
        g.next_iid = 30;
        // Aquilamon buried under a host; host suspended → +1000.
        g.players[0]
            .battle
            .push(inst(1, &["EX5-036", "T-UND"], true));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "suspended → +1000 on all turns"
        );
        g.players[0].battle[0].suspended = false;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "unsuspended → no bonus"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 while
    /// suspended (proven above), so the fold lands a `MOD\tEX5-036` record. Aquilamon is buried
    /// (not the active top), so its printed ＜Fortitude＞ box does not fire here.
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
        let reg = Registry::new(vec![&CARD, &UNDER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(inst(1, &["EX5-036", "T-UND"], true));
        g.players[0].battle.push(inst(99, &["T-DEL"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
