//! EX12-004 Onibimon（オニビモン） — Digi-Egg / Purple / Lv.2 / In-Training / [Ghost]/[Shambala]/[TB].
//! Number: EX12-004 · Name: Onibimon · Card Type: Digi-Egg · Colour: Purple · Level: 2 · DP: — ·
//!   Cost: — · Form: In-Training · Traits: [Ghost]/[Shambala]/[TB].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Your Turn] This Digimon with the [TB] trait gains ＜Execute＞.
//! [Security] (none)
//!
//! Q&A references: Q6722, Q6728.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX12-004",
    name: "オニビモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::GHOST,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |c| {
                // "This Digimon with the [TB] trait" — the CARRIER's effective (rule-aware) traits.
                c.this_instance()
                    .and_then(|inst| top_card_def(c.game, c.registry, inst.iid()))
                    .is_some_and(|d| {
                        crate::card_query::catalog::ex12_004::TRAIT_EXACT_1.matches(&d)
                    })
            },
            grants: &[Modifier::Keyword(Property::Execute)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    static TB_HOST: CardDef = CardDef {
        number: "T-TBHOST",
        name: "T-TBHOST",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SHAMBALA, crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLAINHOST4",
        name: "T-PLAINHOST4",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL4",
        name: "T-SMALL4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn tb_carrier_gains_execute() {
        // The end-of-turn window mechanics of a GRANTED ＜Execute＞ (attack offer + §16-38
        // self-deletion) are proven engine-side by engage_and_material_conditions_tests::new9 — this test pins the
        // card's own grant: the effective keyword appears on a [TB] carrier on your turn.
        let reg = Registry::new(vec![&CARD, &TB_HOST, &SMALL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-004", "T-TBHOST"]));
        g.players[1].battle.push(inst(10, &["T-SMALL4"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Execute),
            "the [TB] carrier gains ＜Execute＞ from the inherited grant"
        );
    }

    #[test]
    fn non_tb_carrier_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST]);
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["EX12-004", "T-PLAINHOST4"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Execute),
            "\"This Digimon with the [TB] trait\" — a non-TB carrier gains nothing"
        );
    }

    #[test]
    fn inactive_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &TB_HOST]);
        let mut g = game();
        g.turn = 1; // [Your Turn] — the grant is off on the opponent's turn
        g.players[0].battle.push(inst(1, &["EX12-004", "T-TBHOST"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Execute));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the inherited persistent contributes ＜Execute＞ (proven
    /// above), so the fold lands a `MOD\tEX12-004` record.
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
        let reg = Registry::new(vec![&CARD, &TB_HOST, &DELETER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-004", "T-TBHOST"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Execute)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
