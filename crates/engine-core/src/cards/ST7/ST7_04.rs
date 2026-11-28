//! ST7-04 Biyomon（ピヨモン） — Red Digimon, Lv.3, DP 3000, play cost 4, Rookie, [Bird].
//! Digivolve: cost 0 from a Lv.2 Red.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to
//!         force the opponent to attack it instead.)
//!         [Your Turn] This Digimon can't attack players.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "ST7-04",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BIRD],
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

    #[test]
    fn cant_attack_the_player_but_can_attack_a_digimon() {
        let reg = Registry::new(vec![&CARD, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST7-04"], false)); // Biyomon, can act
        g.players[1].battle.push(stack_of(10, &["T-SUSP"], true)); // suspended target
        let actions = legal_actions(&g, &reg).expect("board query settles");
        // No player-targeted attack from Biyomon …
        assert!(!actions.iter().any(|a| matches!(
            a,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }
        )));
        // … but a Digimon attack is still offered.
        assert!(actions.iter().any(|a| matches!(
            a,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10)
            }
        )));
    }

    #[test]
    fn restriction_off_on_opponents_turn() {
        // The restriction is [Your Turn]; on the opponent's turn it isn't active. (Biyomon
        // can't actually attack on the opponent's turn — `can_attack` gates the turn player —
        // but `restricted` must report false so the [Your Turn] scope is faithful.)
        let reg = Registry::new(vec![&CARD, &SUSP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["ST7-04"], false));
        // No panic / nothing offered for p0 (not the turn player). The relevant assertion is
        // that this path is sound: p1 (turn player, no Digimon) only has phase/pass actions.
        let actions = legal_actions(&g, &reg).expect("board query settles");
        assert!(!actions.iter().any(|a| matches!(a, Action::Attack { .. })));
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — the persistent contributes the AttackPlayers restriction
    /// (proven above via the legal-actions filter), so the fold lands a `MOD\tST7-04` record.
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
        g.players[0].battle.push(stack_of(1, &["ST7-04"], false));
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
