//! BT3-040 Shakkoumon（シャッコウモン） — Yellow Digimon, Lv.5, DP 7000, play cost 8, [Mutant], Free.
//! Digivolve: Yellow Lv.4: Cost 3 / Blue Lv.4: Cost 3 (a two-colour source line → two alternatives).
//! Effect: [Your Turn] This Digimon is also treated as blue.
//!         [Opponent's Turn] All of your opponent's Digimon with no digivolution cards gain
//!         ＜Security Attack -1＞. (This Digimon checks 1 fewer security card.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;
// The NEW-6 recipient predicate: a field Digimon (§4-3-1, so a battle-area DigiEgg counts; a Tamer
// does NOT — the text is "your opponent's Digimon") with no digivolution cards (stack is just its top).
fn no_digivolution_cards(def: &FieldCard<'_>, inst: crate::CardInstanceRead<'_>) -> bool {
    def.is_digimon() && inst.digivolution_len() == 0
}

pub static CARD: CardDef = CardDef {
    number: "BT3-040",
    name: "シャッコウモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Free,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
            colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::MUTANT],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::AddColor(Color::Blue)],
            },
        },
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(no_digivolution_cards),
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::SecurityAttack(-1))],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // NEW-5: on Shakkoumon's OWN turn it is also blue; on the opponent's turn it is yellow only.
    #[test]
    fn treated_as_blue_on_your_turn_only() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-040"]));
        g.turn = 0; // Shakkoumon's controller's turn
        assert_eq!(
            crate::FilterData::your_digimon()
                .color(Color::Blue)
                .legal(&g, &reg, 0),
            vec![1],
            "also blue on its own turn"
        );
        g.turn = 1; // opponent's turn → yellow only
        assert!(
            crate::FilterData::your_digimon()
                .color(Color::Blue)
                .legal(&g, &reg, 0)
                .is_empty()
        );
        assert_eq!(
            crate::FilterData::your_digimon()
                .color(Color::Yellow)
                .legal(&g, &reg, 0),
            vec![1]
        );
    }

    // NEW-6: on the OPPONENT's turn, the opponent's Digimon WITH NO digivolution cards gets
    // ＜Security Attack -1＞ (a single-card stack); one WITH digivolution cards does not.
    #[test]
    fn opponent_no_digivolution_digimon_get_security_attack_minus1() {
        static OPP: CardDef = CardDef {
            number: "T-OPP",
            name: "Oppmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.turn = 1; // [Opponent's Turn] (Shakkoumon's controller is p0; p1 is the turn player)
        g.players[0].battle.push(inst(1, &["BT3-040"])); // Shakkoumon
        g.players[1].battle.push(inst(10, &["T-OPP"])); // opp, no digivolution cards
        g.players[1].battle.push(inst(11, &["T-EGG", "T-OPP"])); // opp, HAS a digivolution card
        // iid 10 (no digivolution cards) gets the −1.
        assert!(crate::has_keyword(
            &g,
            &reg,
            10,
            Property::SecurityAttack(-1)
        ));
        // iid 11 (has a digivolution card) does NOT.
        assert!(!crate::has_keyword(
            &g,
            &reg,
            11,
            Property::SecurityAttack(-1)
        ));
    }

    // NEW-6: the grant is `[Opponent's Turn]` only — on Shakkoumon's own turn the opponent's Digimon
    // are NOT debuffed (and the grant never lands on the controller's own Digimon — `!friendly`).
    #[test]
    fn no_debuff_on_your_turn_and_never_on_your_own_digimon() {
        static MON: CardDef = CardDef {
            number: "T-MON",
            name: "コエモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MON]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.turn = 0; // Shakkoumon's OWN turn
        g.players[0].battle.push(inst(1, &["BT3-040"]));
        g.players[0].battle.push(inst(2, &["T-MON"])); // controller's own Digimon, no digivolution cards
        g.players[1].battle.push(inst(10, &["T-MON"])); // opponent, no digivolution cards
        // On the controller's own turn the [Opponent's Turn] grant is closed → no −1 anywhere.
        assert!(!crate::has_keyword(
            &g,
            &reg,
            10,
            Property::SecurityAttack(-1)
        ));
        // And it never lands on the controller's own Digimon (a `!friendly` scope).
        g.turn = 1;
        assert!(!crate::has_keyword(
            &g,
            &reg,
            2,
            Property::SecurityAttack(-1)
        ));
    }

    /// Modifier coverage: a real deletion through `Engine` — issued by the OPPONENT
    /// during their own turn (matching persistent[1]'s `[Opponent's Turn]` window), deleting
    /// their OWN Digimon — forces the immunity fold on iid 10 to consult its modifiers —
    /// Shakkoumon's board-wide persistent contributes ＜Security Attack -1＞ (proven above), so
    /// the fold lands a `MOD\tBT3-040` record.
    #[test]
    fn engine_run_lands_the_mod_record() {
        static OPP: CardDef = CardDef {
            number: "T-OPP",
            name: "Oppmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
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
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT3-040"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(99, &["T-DEL"])); // owned by the turn player (p1)
        assert!(crate::has_keyword(
            &g,
            &reg,
            10,
            Property::SecurityAttack(-1)
        )); // the fold DOES contribute

        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 99 }), StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().all(|i| i.iid != 10),
            "the deletion must actually have resolved, landing the MOD consultation inside the run"
        );
    }
    #[test]
    fn added_color_allows_using_matching_option() {
        static OPTION: CardDef = CardDef {
            number: "TEST-COLOR-OPTION",
            card_type: CardType::Option,
            colors: &[Color::Blue],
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
