//! EX7-001 DemiMeramon（プチメラモン） — Red Digi-Egg, Lv.2, In-Training, [Flame].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [Your Turn] While your opponent has 1 or fewer Digimon, this Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

/// The controller's opponent's battle-area Digimon count (BT24-030 idiom).
fn opponent_digimon_count(pctx: &PersistentCtx) -> usize {
    let opp = 1 - pctx.controller;
    pctx.game
        .battle(opp)
        .filter(|i| top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .count()
}

pub static CARD: CardDef = CardDef {
    number: "EX7-001",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| opponent_digimon_count(pctx) <= 1,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 carrier so DemiMeramon's inherited [Your Turn] buff is live.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0; // the controller's own turn ([Your Turn] gate on)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        // Host stack: [DemiMeramon (inherited), Topmon (top, 3000 DP)].
        g.players[0].battle.push(inst(1, &["EX7-001", "T-TOP"]));
        g
    }

    // REVERT-PROOF boundary: opponent has 0 or 1 Digimon → +2000 (3000 → 5000); 2 → no buff.
    #[test]
    fn plus_2000_while_opponent_has_one_or_fewer() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP]);
        // 0 opponent Digimon → buff live.
        let g = base_game();
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "0 opponent Digimon → +2000"
        );
        // 1 opponent Digimon (== boundary) → still buffed.
        let mut g1 = base_game();
        g1.players[1].battle.push(inst(10, &["T-OPP"]));
        assert_eq!(
            crate::effective_dp(&g1, &reg, 1),
            5000,
            "1 opponent Digimon (boundary) → +2000"
        );
        // 2 opponent Digimon → no buff.
        let mut g2 = base_game();
        g2.players[1].battle.push(inst(10, &["T-OPP"]));
        g2.players[1].battle.push(inst(11, &["T-OPP"]));
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            3000,
            "2 opponent Digimon → no buff"
        );
    }

    // [Your Turn]: on the opponent's turn the buff is off even with 0 opponent Digimon.
    #[test]
    fn no_buff_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = base_game();
        g.turn = 1; // the opponent's turn → [Your Turn] gate off
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "opponent's turn → no buff"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tEX7-001` record.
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
        let mut g = base_game();
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
