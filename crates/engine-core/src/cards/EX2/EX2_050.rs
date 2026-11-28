//! EX2-050 ADR-05 Creep Hands（ADR-05=クリープハンズ） — Digimon / White / Level none / DP 6000 / play 5.
//! Traits: [D-Reaper] / [Grappling Agent].
//! [Effect]
//!   [Opponent's Turn] While you have a [Mother D-Reaper] in play, this Digimon gains ＜Blocker＞.
//! [Inherited] (none) · [Security] (none)

use crate::card_query::catalog::ex2_050 as query;
use crate::cards::prelude::*;

fn mother_grants_blocker_condition(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.matches_name(&query::PRINTED_1)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX2-050",
    name: "ADR-05=クリープハンズ",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::GRAPPLING_AGENT],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: mother_grants_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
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
    fn conditional_blocker_opponent_turn_with_mother() {
        let reg = Registry::new(vec![&CARD, &MOTHER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.turn = 1; // opponent's turn (p0 defending)
        g.players[0].battle.push(inst(1, &["EX2-050"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no Mother → no Blocker"
        );
        g.players[0].battle.push(inst(2, &["EX2-007"])); // Mother D-Reaper in play
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "Mother in play → Blocker"
        );
        g.turn = 0; // your turn → [Opponent's Turn] grant inactive
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "not on your turn"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching this persistent's `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the persistent contributes ＜Blocker＞
    /// (proven above), so the fold lands a `MOD\tEX2-050` record.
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
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["EX2-050"]));
        g.players[0].battle.push(inst(2, &["EX2-007"]));
        g.players[1].battle.push(inst(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker)); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
