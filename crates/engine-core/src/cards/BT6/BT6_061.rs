//! BT6-061 Gigadramon（ギガドラモン） — Black Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Cyborg], Virus.
//! Digivolve: Black/Red Lv.4: Cost 3.
//! Effect: [Your Turn] This Digimon is also treated as red.
//! Inherited: [Opponent's Turn] This Digimon gets +2000 DP.
//! Security: (none)
//!
//! Q&A references: Q1455, Q1456.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-061",
    name: "ギガドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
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
    ],
    traits: &[crate::TypeTrait::CYBORG],
    persistent: &[
        Persistent {
            // [Your Turn] This Digimon is also treated as red.
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::AddColor(Color::Red)],
            },
        },
        Persistent {
            // [Inherited][Opponent's Turn] This Digimon gets +2000 DP.
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::OpponentTurn,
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

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: Gigadramon's effective colours include Red on its controller's turn.
    #[test]
    fn treated_as_red_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-061"]));
        let colors = crate::effective_colors(&g, &reg, 1);
        assert!(colors.contains(&Color::Red), "treated as red on your turn");
        assert!(colors.contains(&Color::Black), "still black");
    }

    #[test]
    fn not_treated_as_red_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0].battle.push(stack_of(1, &["BT6-061"]));
        let colors = crate::effective_colors(&g, &reg, 1);
        assert!(!colors.contains(&Color::Red), "black only off your turn");
    }

    // Inherited [Opponent's Turn] +2000 DP: lands on the host while buried, only off your turn.
    #[test]
    fn inherited_plus_2000_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-061", "T-HOST"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000); // 6000 + 2000
    }

    #[test]
    fn no_inherited_bonus_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0; // your turn — [Opponent's Turn] inactive
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-061", "T-HOST"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000);
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn, matching persistent[1]'s `[Opponent's Turn]` window — forces the
    /// immunity fold on iid 1 to consult its modifiers — the inherited persistent contributes
    /// +2000 (proven above), so the fold lands a `MOD\tBT6-061` record.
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
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-061", "T-HOST"]));
        g.players[1].battle.push(stack_of(99, &["T-DEL"])); // owned by the turn player (p1)
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000); // the fold DOES contribute +2000

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::OpponentTurn, 2000);
    }
    #[test]
    fn added_color_allows_using_matching_option() {
        static OPTION: CardDef = CardDef {
            number: "TEST-COLOR-OPTION",
            card_type: CardType::Option,
            colors: &[Color::Red],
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
