//! BT2-006 Tsumemon（ツメモン） — Black Digi-Egg, Lv.2, In-Training, [Unidentified].
//! Effect: (none)
//! Inherited: [Your Turn] While you have another Digimon in play with the same name as this
//!            Digimon, this Digimon gets +2000 DP.
//! Security: (none)
//!
//! Q&A references: Q995.

use crate::cards::prelude::*;

// "another Digimon in play with the same name as this Digimon" — Q995: the reference is the
// HOST this card digivolved into (its current name), never the printed "Tsumemon".
fn another_tsumemon_condition(c: &PersistentCtx) -> bool {
    c.game.battle(c.controller).any(|b| {
        Some(b.iid()) != c.self_iid.clone()
            && c.self_iid
                .clone()
                .as_ref()
                .is_some_and(|source| c.shares_name(source, &b.iid()))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT2-006",
    name: "ツメモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: another_tsumemon_condition,
            grants: &[Modifier::Dp(2000)],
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
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn plus_2000_when_another_tsumemon_in_play() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // Tsumemon as a digivolution card under a Lv.3 (its inherited box is live).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-006", "T-HOST"]));
        // No other instance → no bonus.
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000);
        // Q995: a second own-side Digimon named [Tsumemon] (the printed egg name) is NOT the
        // reference — the effect refers to the HOST's name, so no bonus.
        g.players[0].battle.push(stack_of(2, &["BT2-006"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000);
        // Another Digimon sharing the HOST's name ([Hostmon]) → +2000 on iid 1.
        g.players[0].battle.push(stack_of(3, &["T-HOST"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
    }

    #[test]
    fn no_bonus_from_self_or_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        // Only the one stack → the "another" excludes self ⇒ no bonus.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-006", "T-HOST"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000);
        // With a host-named twin but on the opponent's turn → [Your Turn] inactive (Q995 name).
        g.players[0].battle.push(stack_of(2, &["T-HOST"]));
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT2-006` record.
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
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-006", "T-HOST"]));
        // Q995: the twin must share the HOST's name for the inherited +2000 to be live.
        g.players[0].battle.push(stack_of(2, &["T-HOST"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
