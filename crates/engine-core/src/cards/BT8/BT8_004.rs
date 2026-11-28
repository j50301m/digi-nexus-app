//! BT8-004 Bibimon（ビビモン） — Green Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Opponent's Turn] While all of your Digimon are suspended, this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

/// Whether every field Digimon the controller has is suspended (and there is at least one).
fn all_your_digimon_suspended(pctx: &PersistentCtx) -> bool {
    let mut any = false;
    for inst in pctx.game.battle(pctx.controller) {
        let is_digimon =
            top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !is_digimon {
            continue;
        }
        any = true;
        if !inst.suspended() {
            return false;
        }
    }
    any
}

pub static CARD: CardDef = CardDef {
    number: "BT8-004",
    name: "ビビモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: all_your_digimon_suspended,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Carrier suspended + every other Digimon suspended ⇒ +1000 on the opponent's turn.
    #[test]
    fn plus_1000_when_all_suspended() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-004", "T-TOP"], true));
        g.players[0].battle.push(stack_of(2, &["T-OTHER"], true));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000 + 1000);
    }

    // One of your Digimon is unsuspended ⇒ no buff.
    #[test]
    fn no_buff_when_one_unsuspended() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-004", "T-TOP"], true));
        g.players[0].battle.push(stack_of(2, &["T-OTHER"], false)); // unsuspended
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "one unsuspended → no buff"
        );
    }

    // A Tamer is not a Digimon — an unsuspended Tamer does NOT block the buff.
    #[test]
    fn tamer_does_not_count() {
        let reg = Registry::new(vec![&CARD, &TOP, &TAMER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-004", "T-TOP"], true));
        g.players[0].battle.push(stack_of(2, &["T-TMR"], false)); // unsuspended Tamer — ignored
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 1000,
            "Tamer ignored; all Digimon suspended"
        );
    }

    // [Opponent's Turn]: no buff on your own turn even when all suspended.
    #[test]
    fn no_buff_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-004", "T-TOP"], true));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "[Opponent's Turn] off on your turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// +1000 (proven above), so the fold lands a `MOD\tBT8-004` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-004", "T-TOP"], true));
        g.players[1].battle.push(stack_of(99, &["T-DEL"], false)); // owned by the turn player (p1)
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
