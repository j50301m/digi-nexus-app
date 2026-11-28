//! BT18-025 Korikakumon（ブリザーモン） — Digimon / Blue·Red / Lv.4 / DP 7000 / play cost 6 / Hybrid / Variable /
//!   [Beast].
//! Digivolve: Blue·Red Lv.3: Cost 4. (Also onto a [Tommy Himi] Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Tommy Himi]: Cost 3/[Kumamon]: Cost 1
//!         ＜Jamming＞
//!         [On Play] [When Digivolving] Until the end of your opponent's turn, 1 of their Digimon with
//!           no digivolution cards can't suspend.
//!         (Rule) Trait: Has [Ice-Snow] Type.
//! Inherited: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)
//! Q&A: Q2943-2945/Q6599-6601 — digivolving from a Tamer (the colour spirit / the [Tommy Himi] line)
//!   does NOT treat the Tamer as a Digimon; bonus draw still happens; can't attack the played turn.
//!
//! Q&A references: Q2913.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_025::RESTRICT_PICK;

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon with NO digivolution cards can't suspend
/// until the end of the opponent's turn.
fn lock_no_dv_opp(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_digivolution_cards(0),
        false,
        &RESTRICT_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-025",
    name: "ブリザーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed Blue·Red Lv.3 cost-4 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Tommy Himi]: Cost 3 (Tamer name_exact).
        DigivolveReq {
            cost: 3,
            name_exact: Some("氷見友樹"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Kumamon]: Cost 1 (Digimon name_exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("チャックモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    attribute: Attribute::Variable,
    rule_traits: &["氷雪型"],
    // COLOUR spirit: onto a blue Tamer (treated as a Lv.3 Digimon) for the printed Lv.3 cost (4).
    digivolve_onto_tamer: &[
        SpiritEvolution {
            names: &["氷見友樹"],
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Blue),
            cost: SpiritCost::Memory(4),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Red),
            cost: SpiritCost::Memory(4),
            ..SpiritEvolution::EMPTY
        },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Until the end of your opponent's turn, 1 of their Digimon with no digivolution cards can't suspend.",
            "【登場時】【進化時】相手のターン終了まで、進化元を持たない相手のデジモン1体はレストできない。",
            "【登場時】【進化時】在對方回合結束前，對方1隻未持有進化元的數碼寶貝無法休息。",
            "【登场时】【进化时】直到对方的回合结束为止，对方1只没有进化源的数码宝贝无法转换为休息状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| lock_no_dv_opp(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| lock_no_dv_opp(ctx),
            },
        ),
    ],
    persistent: &[
        // Printed ＜Jamming＞ on the top box.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Jamming)],
            },
        },
        // Inherited ＜Jamming＞.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Jamming)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BR3: CardDef = CardDef {
        number: "T-BR3",
        name: "BlueRed3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_NODV: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TOMMY: CardDef = CardDef {
        number: "T-TOM",
        name: "氷見友樹",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] + printed ＜Jamming＞: digivolve into Korikakumon, lock an opp no-dv Digimon's
    // suspend, and the carrier has ＜Jamming＞.
    #[test]
    fn digivolving_locks_no_dv_opp_and_has_jamming() {
        let reg = Registry::new(vec![&CARD, &BR3, &OPP_NODV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BR3"]));
        g.players[0].hand = vec!["BT18-025".into()];
        g.players[0].deck = vec!["T-BR3".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"])); // no dv-cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the opp no-dv Digimon can't suspend"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "Korikakumon has ＜Jamming＞"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_locks_no_dv_opp() {
        let reg = Registry::new(vec![&CARD, &OPP_NODV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-025".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"])); // no dv-cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the opp no-dv Digimon can't suspend from the [On Play]"
        );
    }

    // Onto a [Tommy Himi] blue Tamer: the colour spirit makes the blue Tamer a legal target, and the
    // cheaper `[Tommy Himi]` name_exact line (cost 3) wins over the colour-spirit printed cost (4).
    #[test]
    fn spirit_evolves_onto_tommy() {
        let reg = Registry::new(vec![&CARD, &TOMMY, &BR3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TOM"]));
        g.players[0].hand = vec!["BT18-025".into()];
        g.players[0].deck = vec!["T-BR3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-025"),
            "Korikakumon onto Tommy"
        );
        assert_eq!(
            c.memory, 3,
            "the cheaper [Tommy Himi] line cost 3 paid (6 → 3)"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT18-025".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 4, "the spirit line cost 4");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-025"),
            "the Hybrid stacked onto the Tamer"
        );
    }

    // A Tamer outside both printed colors and the named requirement cannot host this card.
    #[test]
    fn spirit_evolution_refuses_the_wrong_tamer_colour() {
        static WRONG_TAMER: CardDef = CardDef {
            number: "T-WTAM",
            name: "Wrong Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static WRONG_FILL: CardDef = CardDef {
            number: "T-WFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn wrong_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &WRONG_TAMER, &WRONG_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(wrong_inst(1, "T-WTAM"));
        g.players[0].hand = vec!["BT18-025".into()];
        g.players[0].deck = vec!["T-WFILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "the wrong-colour Tamer offers no line");
        let c = e.committed();
        assert_eq!(c.memory, 12, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT18-025"),
            "the hand card stayed put"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }

    #[test]
    fn printed_tamer_routes_accept_each_color_and_the_named_tamer() {
        let cases = [
            (&crate::cards::card_bt14_083::CARD, Some(4)),
            (&crate::cards::card_bt14_082::CARD, Some(4)),
            (&crate::cards::card_bt7_086::CARD, Some(3)),
            (&crate::cards::card_bt14_088::CARD, None),
        ];
        let mut defs = vec![&CARD];
        defs.extend(cases.iter().map(|(source, _)| *source));
        let reg = Registry::new(defs);
        for (source, cost) in cases {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[source.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![source.number.into(); 4];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action),
                cost.is_some(),
                "printed Tamer eligibility for {}",
                source.number,
            );
            let Some(cost) = cost else { continue };
            let mut engine = Engine::new(g, &reg);
            let mut result = engine.act(action);
            for _ in 0..12 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let kind = &engine.decision().expect("decision").kind;
                let answer = match kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => crate::card_test_choices::first_complete_selection(kind),
                };
                result = engine.answer_choice(answer);
            }
            assert_eq!(result, StepResult::Idle);
            let committed = engine.committed();
            assert_eq!(
                committed.players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number),
            );
            assert_eq!(committed.memory, 10 - cost, "{}", source.number);
        }
    }
}
