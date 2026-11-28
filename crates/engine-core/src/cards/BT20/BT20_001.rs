//! BT20-001 DemiVeemon（チビモン） — Digimon (Digi-Egg) / Red / Lv.2 / In-Training / [Baby Dragon].
//! Effect: (none)
//! Inherited: [Your Turn] This Digimon with 4 or more digivolution cards gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

/// "This Digimon with 4 or more digivolution cards" — the carrier's own digivolution-card count ≥4.
fn plus2000_with_four_or_more_dv_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .map_or(0, |instance| instance.digivolution_len())
        >= 4
}

pub static CARD: CardDef = CardDef {
    number: "BT20-001",
    name: "チビモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BABY_DRAGON],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: plus2000_with_four_or_more_dv_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (DemiVeemon buried) — a Lv.4 red Digimon.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A generic under-card used to pad the digivolution stack.
    static PAD: CardDef = CardDef {
        number: "T-PAD",
        name: "Padmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] + 4 digivolution cards → carrier gets +2000 DP. The stack here is
    // [egg, PAD, PAD, PAD, HOST(top)] → 4 under-cards below the top.
    #[test]
    fn plus_2000_with_four_dv_cards_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &PAD]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(
            1,
            &["BT20-001", "T-PAD", "T-PAD", "T-PAD", "T-HOST"],
        ));
        // 5000 + 2000 = 7000 (4 dv-cards: the egg + 3 PADs under the HOST top).
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000, "4 dv-cards → +2000");
    }

    // Fewer than 4 dv-cards → no bonus; and the bonus drops off the opponent's turn.
    #[test]
    fn no_bonus_below_four_or_off_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &PAD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // [egg, PAD, PAD, HOST] = 3 dv-cards (below 4) → no bonus.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT20-001", "T-PAD", "T-PAD", "T-HOST"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "3 dv-cards → no bonus"
        );
        // Add one more under-card → 4 dv-cards → bonus on.
        g.players[0].battle[0].stack_mut().insert(3, "T-PAD".into()); // now [egg, PAD, PAD, PAD, HOST]
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "now 4 dv-cards → +2000"
        );
        // Opponent's turn → [Your Turn] inactive.
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "opponent's turn → inactive"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT20-001` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &PAD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(
            1,
            &["BT20-001", "T-PAD", "T-PAD", "T-PAD", "T-HOST"],
        ));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
