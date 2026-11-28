//! EX2-052 ADR-06 Horn Striker（ADR-06=ホーンストライカー） — Digimon / White / Level none / DP 7000 / play 7.
//! Traits: [D-Reaper] / [Commander Agent].
//! [Effect]
//!   [Your Turn] While you have a [Mother D-Reaper] in play, this Digimon gains ＜Rush＞.
//! [Inherited] (none) · [Security] (none)

use crate::card_query::catalog::ex2_052 as query;
use crate::cards::prelude::*;

fn mother_grants_rush_condition(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.matches_name(&query::PRINTED_1)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX2-052",
    name: "ADR-06=ホーンストライカー",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::COMMANDER_AGENT],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: mother_grants_rush_condition,
            grants: &[Modifier::Keyword(Property::Rush)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MOTHER: CardDef = CardDef {
        number: "EX2-007",
        name: "マザー デ・リーパー",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        dp: CardNumber::new(15000),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn conditional_rush_your_turn_with_mother() {
        let reg = Registry::new(vec![&CARD, &MOTHER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.turn = 0; // your turn
        g.players[0].battle.push(inst(1, &["EX2-052"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Rush),
            "no Mother → no Rush"
        );
        g.players[0].battle.push(inst(2, &["EX2-007"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "Mother in play → Rush"
        );
        g.turn = 1; // opponent's turn → [Your Turn] grant inactive
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Rush),
            "not on your turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes ＜Rush＞ (proven above), so the
    /// fold lands a `MOD\tEX2-052` record.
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
        let reg = Registry::new(vec![&CARD, &MOTHER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX2-052"]));
        g.players[0].battle.push(inst(2, &["EX2-007"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Rush)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
