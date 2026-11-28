//! BT11-037 Kotemon（コテモン） — Yellow Digimon, Lv.3, DP 3000, play cost 4, Rookie, [Reptile], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!           opponent to attack it instead.)
//!         [Your Turn] This Digimon can't attack players.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q2071.

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT11-037",
    name: "コテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
    properties: &[Property::Blocker],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::AttackPlayers)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUSP: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // O2: can't attack the player, but can attack a (suspended) opponent Digimon.
    #[test]
    fn cant_attack_player_but_can_attack_digimon() {
        let reg = Registry::new(vec![&CARD, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3; // not the first turn, so Kotemon can act
        g.players[0].battle.push(stack_of(1, &["BT11-037"], false));
        g.players[1].battle.push(stack_of(10, &["T-SUSP"], true)); // suspended target
        let actions = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !actions.iter().any(|a| matches!(
                a,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                }
            )),
            "no player-targeted attack"
        );
        assert!(
            actions.iter().any(|a| matches!(
                a,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10)
                }
            )),
            "a Digimon attack is still offered"
        );
    }

    #[test]
    fn blocker_and_restriction_present() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(CARD.persistent.len(), 1);
        assert_eq!(CARD.persistent[0].turn, TurnScope::YourTurn);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes the AttackPlayers restriction
    /// (proven via `collect_modifiers` above), so the fold lands a `MOD\tBT11-037` record.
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
        g.turn_count = 3;
        g.players[0].battle.push(stack_of(1, &["BT11-037"], false));
        g.players[0].battle.push(stack_of(99, &["T-DEL"], false));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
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
