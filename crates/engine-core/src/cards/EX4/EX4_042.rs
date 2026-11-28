//! EX4-042 DarkMaildramon（ダークメイルドラモン） — Black/Blue Digimon, Lv.4, DP 4000, play cost 4, Champion, [Cyborg], Virus.
//! Digivolve: Black/Blue Lv.3: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! Effect: [Your Turn] This Digimon and all Digimon with [Knightmon] or [Knightsmon] in their names
//!         are unblockable.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::ex4_042 as query;
use crate::cards::prelude::*;

fn knight_named(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && (d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-042",
    name: "ダークメイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Unblockable)],
            },
        },
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(knight_named),
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Unblockable)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KNIGHTMON: CardDef = CardDef {
        number: "T-KN",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: DarkMaildramon and a friendly [Knightmon] are unblockable; a plain Digimon isn't.
    #[test]
    fn your_turn_makes_self_and_knightmon_unblockable() {
        let reg = Registry::new(vec![&CARD, &KNIGHTMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(inst(1, &["EX4-042"]));
        g.players[0].battle.push(inst(2, &["T-KN"]));
        g.players[0].battle.push(inst(3, &["T-PLN"]));
        crate::persistent_test_support::assert_block_prevented(&g, &reg, 2, true);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
            "self unblockable"
        );
        assert!(
            crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
            "Knightmon unblockable"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 3)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
            "plain Digimon not affected"
        );
    }

    // On the opponent's turn the grant is off.
    #[test]
    fn off_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &KNIGHTMON]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(inst(1, &["EX4-042"]));
        g.players[0].battle.push(inst(2, &["T-KN"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable))
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::Unblockable))
        );
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — persistent[0] contributes the Unblockable restriction to
    /// itself (proven above), so the fold lands a `MOD\tEX4-042` record.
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
        g.players[0].battle.push(inst(1, &["EX4-042"]));
        g.players[0].battle.push(inst(99, &["T-DEL"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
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
