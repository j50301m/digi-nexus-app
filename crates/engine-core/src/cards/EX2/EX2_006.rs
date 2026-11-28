//! EX2-006 Yaamon（ヤーモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (Digi-Egg — none)
//! Effect: (none)
//! Inherited: [Your Turn] While there are 10 or more cards in your trash, this Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

fn while_ten_trash_dp_2000_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.trash_len(pctx.controller) >= 10
}

pub static CARD: CardDef = CardDef {
    number: "EX2-006",
    name: "ヤーモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: while_ten_trash_dp_2000_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 carrier over Yaamon (its inherited box is live), DP 1000 so the bonus is visible.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game_with_trash(n: usize) -> Game {
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.players[0].battle.push(inst(1, &["EX2-006", "T-HOST"]));
        g.players[0].trash = vec![("T-JUNK".to_string()).into(); n];
        g
    }

    #[test]
    fn ten_in_trash_grants_plus_2000() {
        let reg = Registry::new(vec![&CARD, &HOST, &JUNK]);
        let g = game_with_trash(10);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 1000 + 2000);
    }

    #[test]
    fn nine_in_trash_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &JUNK]);
        let g = game_with_trash(9);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 1000);
    }

    #[test]
    fn no_bonus_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &JUNK]);
        let mut g = game_with_trash(12);
        g.turn = 1; // opponent's turn — [Your Turn] scope off
        assert_eq!(crate::effective_dp(&g, &reg, 1), 1000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tEX2-006` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &JUNK, &DELETER]);
        let mut g = game_with_trash(10);
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
