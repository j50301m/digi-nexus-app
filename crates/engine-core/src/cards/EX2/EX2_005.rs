//! EX2-005 Hopmon（ホップモン） — Black Digi-Egg, Lv.2, In-Training, [Baby Dragon].
//! Digivolve: (Digi-Egg — none)
//! Effect: (none)
//! Inherited: [Your Turn] While you have a black Tamer in play, this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

fn while_black_tamer_dp_1000_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        let is_tamer =
            top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        is_tamer && pctx.effective_colors(&inst.iid()).contains(&Color::Black)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX2-005",
    name: "ホップモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BABY_DRAGON],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: while_black_tamer_dp_1000_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 carrier over Hopmon (its inherited box is live), DP 1000 so the bonus is visible.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLACK_TAMER: CardDef = CardDef {
        number: "T-BTAM",
        name: "Black Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTAM",
        name: "Red Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HOST, &BLACK_TAMER, &RED_TAMER])
    }

    #[test]
    fn black_tamer_in_play_grants_plus_1000_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.players[0].battle.push(inst(1, &["EX2-005", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-BTAM"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 1000 + 1000);
    }

    #[test]
    fn no_bonus_on_opponent_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — [Your Turn] scope off
        g.phase = Phase::Main;
        g.players[0].battle.push(inst(1, &["EX2-005", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-BTAM"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 1000);
    }

    #[test]
    fn non_black_tamer_grants_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].battle.push(inst(1, &["EX2-005", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-RTAM"])); // red Tamer — wrong colour
        assert_eq!(crate::effective_dp(&g, &reg, 1), 1000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tEX2-005` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &BLACK_TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX2-005", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-BTAM"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
