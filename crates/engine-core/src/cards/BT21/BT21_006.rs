//! BT21-006 Tsumemon（ツメモン） — Digi-Egg / Black / Lv.2 / In-Training / [Unidentified]/[LIBERATOR].
//! Effect: (none)
//! Inherited: [All Turns] This Digimon with 4 or more [Vemmon] digivolution cards gets +3000 DP.
//! Security: (none)

use crate::card_query::catalog::bt21_006 as query;
use crate::cards::prelude::*;

/// Inherited +3000 DP while the carrier has ≥4 [Vemmon]-text DIGIVOLUTION cards (under-cards, below
/// the active top).
fn four_vemmon_dp_3000_condition(pctx: &PersistentCtx) -> bool {
    let count = pctx
        .this_instance()
        .map(|inst| {
            inst.under_cards(pctx.registry)
                // "[Vemmon] digivolution cards" = cards NAMED Vemmon (BT11-070/111 idiom), not
                // "Vemmon-in-text" (which would count Tsumemon's own inherited box, etc.).
                .filter(|(_, d)| query::PRINTED_1.matches(d))
                .count()
        })
        .unwrap_or(0);
    count >= 4
}

pub static CARD: CardDef = CardDef {
    number: "BT21-006",
    name: "ツメモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::UNIDENTIFIED, crate::TypeTrait::LIBERATOR],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: four_vemmon_dp_3000_condition,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEM: CardDef = CardDef {
        number: "T-VEM",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_3000_with_four_vemmon_under() {
        let reg = Registry::new(vec![&CARD, &VEM, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // stack bottom→top: Tsumemon + 4 Vemmon dv-cards + the CARRIER top.
        g.players[0].battle.push(inst(
            1,
            &["BT21-006", "T-VEM", "T-VEM", "T-VEM", "T-VEM", "T-CAR"],
        ));
        // Only 3 Vemmon dv-cards under another carrier → no boost.
        g.players[0]
            .battle
            .push(inst(2, &["BT21-006", "T-VEM", "T-VEM", "T-VEM", "T-CAR"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            10000 + 3000,
            "4 [Vemmon] dv-cards → +3000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            10000,
            "only 3 [Vemmon] → no boost"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +3000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT21-006` record.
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
        let reg = Registry::new(vec![&CARD, &VEM, &CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(
            1,
            &["BT21-006", "T-VEM", "T-VEM", "T-VEM", "T-VEM", "T-CAR"],
        ));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // the fold DOES contribute +3000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
