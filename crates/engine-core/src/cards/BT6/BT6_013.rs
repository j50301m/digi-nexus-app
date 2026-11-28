//! BT6-013 Megadramon（メガドラモン） — Red Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Cyborg], Virus.
//! Digivolve: Lv.4 Red: Cost 3 / Lv.4 Black: Cost 3 (an OR — a Red OR a Black Lv.4 source).
//! Effect: [Your Turn] This Digimon is also treated as black.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//!
//! Q&A references: Q1407, Q1408.

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "BT6-013",
    name: "メガドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    // "Red/Black Lv.4" is an OR (digivolve from a red OR a black Lv.4 source) → two alternative
    // lines, NOT a single Red+Black source (the jsonl collapses both shapes into one two-colour
    // entry; the AND case is rare — only e.g. Chaosmon, whose card text says "BOTH colours").
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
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
                grants: &[Modifier::AddColor(Color::Black)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn treated_as_black_on_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-013"]));
        assert!(
            crate::effective_colors(&g, &reg, 1).contains(&Color::Black),
            "also black on your turn",
        );
        // OPPONENT's turn ⇒ red only.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.players[0].battle.push(stack_of(1, &["BT6-013"]));
        assert!(!crate::effective_colors(&g2, &reg, 1).contains(&Color::Black));
    }

    #[test]
    fn inherited_plus_2000_while_buried_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        // Megadramon buried under T-TOP (10000) ⇒ 10000 + 2000 = 12000 on your turn.
        g.players[0].battle.push(stack_of(1, &["BT6-013", "T-TOP"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000);
        // opponent's turn ⇒ no inherited bonus.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.players[0]
            .battle
            .push(stack_of(1, &["BT6-013", "T-TOP"]));
        assert_eq!(crate::effective_dp(&g2, &reg, 1), 10000);
    }

    /// Modifier coverage: a real deletion through `Engine` forces the immunity fold on
    /// iid 1 to consult its modifiers — persistent[1] (inherited) contributes +2000 (proven via
    /// `effective_dp` above), so the fold lands a `MOD\tBT6-013` record.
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
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-013", "T-TOP"]));
        g.players[0].battle.push(stack_of(99, &["T-DEL"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
    #[test]
    fn added_color_allows_using_matching_option() {
        static OPTION: CardDef = CardDef {
            number: "TEST-COLOR-OPTION",
            card_type: CardType::Option,
            colors: &[Color::Black],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPTION]);
        for source in [true, false] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            if source {
                g.players[0]
                    .battle
                    .push(Instance::new(1, vec![CARD.number.into()]));
            }
            g.players[0].hand = vec![OPTION.number.into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::Idle
            );
            assert_eq!(e.committed().memory, i32::from(source));
            assert_eq!(e.committed().players[0].hand.is_empty(), source);
        }
    }
}
