//! EX1-056 DemiDevimon（ピコデビモン） — Digimon / Purple / Lv.3 / DP 2000 / play 3 / Rookie / Virus / [Evil].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon it was
//!     battling.)
//!   [Your Turn] While you don't have a Digimon with [Myotismon] in its name in play, this Digimon
//!     can't attack your opponent's Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3241 — this Digimon CAN still attack your opponent (the player) while you have no
//!   [Myotismon]-name Digimon in play; only Digimon-targeted attacks are barred. Q3242 — if this
//!   Digimon attacks the player and is BLOCKED by an opponent's Digimon, conduct that battle as
//!   normal (the restriction only bars DECLARING an opponent's Digimon as the attack target).

use crate::card_query::catalog::ex1_056 as query;
use crate::cards::prelude::*;

/// `[Your Turn]`: bar Digimon-targeted attacks while you have no [Myotismon]-name Digimon in play.
fn restrict_unless_myotismon_condition(pctx: &PersistentCtx) -> bool {
    let has_myotismon = pctx.game.battle(pctx.controller).any(|b| {
        top_card_def(pctx.game, pctx.registry, b.iid())
            .is_some_and(|d| d.is_digimon() && d.matches_name(&query::PRINTED_1))
    });
    !has_myotismon
}

pub static CARD: CardDef = CardDef {
    number: "EX1-056",
    name: "ピコデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL],
    properties: &[Property::Retaliation],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: restrict_unless_myotismon_condition,
            grants: &[Modifier::Restrict(Restriction::AttackDigimon)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A field Digimon whose name contains "Myotismon" (lifts the restriction).
    static MYO: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: with no [Myotismon] in play, the AttackDigimon restriction is live; adding a
    // [Myotismon]-name Digimon lifts it; on the opponent's turn it is dormant.
    #[test]
    fn cant_attack_digimon_without_myotismon() {
        let reg = Registry::new(vec![&CARD, &MYO]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX1-056"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackDigimon)),
            "no [Myotismon] in play → can't attack opponent Digimon"
        );
        // A [Myotismon]-name Digimon in play lifts the restriction.
        g.players[0].battle.push(inst(2, &["T-MYO"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackDigimon)),
            "a [Myotismon] in play removes the restriction"
        );
        // On the opponent's turn the [Your Turn] persistent is dormant.
        g.players[0].battle.pop();
        g.turn = 1;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackDigimon)),
            "the restriction is [Your Turn]-scoped"
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes the AttackDigimon restriction
    /// (proven above), so the fold lands a `MOD\tEX1-056` record.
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
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX1-056"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackDigimon)),
            "the fold DOES contribute the restriction"
        );

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
}
