//! ST8-01 DemiVeemon（チビモン） — Blue Digi-Egg, Lv.2, In-Training, [Baby Dragon].
//! Effect: (none)
//! Inherited: [Your Turn] While you have 8 or more cards in your hand, this Digimon gets
//!            +1000 DP.
//! Security: (none)
//!
//! Inherited `[Your Turn]` continuous +1000 DP gated on the controller holding 8+ cards in
//! hand. The condition is a plain `hand.len()` field read (it never re-enters
//! `collect_modifiers`), so — unlike the keyword-reading ST5-01 — this persistent does NOT set
//! keywords; a plain `DpAndKeyword` returning only a DP modifier.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST8-01",
    name: "チビモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BABY_DRAGON],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| pctx.game.hand_len(pctx.controller) >= 8,
            grants: &[Modifier::Dp(1000)],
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
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // DemiVeemon inherited under a 2000-DP host; `effective_dp` of the host with `hand` cards
    // held on player `turn`'s turn.
    fn host_dp(turn: Pid, hand: usize) -> i32 {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = turn;
        g.players[0].battle.push(stack_of(1, &["ST8-01", "T-HOST"]));
        g.players[0].hand = vec![("T-HOST".to_string()).into(); hand];
        crate::effective_dp(&g, &reg, 1)
    }

    #[test]
    fn plus_1000_with_eight_cards_on_your_turn() {
        assert_eq!(host_dp(0, 8), 3000); // 2000 printed + 1000
    }

    #[test]
    fn no_bonus_with_seven_cards() {
        assert_eq!(host_dp(0, 7), 2000);
    }

    #[test]
    fn no_bonus_on_opponents_turn() {
        assert_eq!(host_dp(1, 8), 2000); // [Your Turn] only
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +1000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tST8-01` record.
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
        let reg = Registry::new(vec![&CARD, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST8-01", "T-HOST"]));
        g.players[0].hand = vec![("T-HOST".to_string()).into(); 8];
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000); // the fold DOES contribute +1000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
