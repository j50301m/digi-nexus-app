//! BT18-077 KaiserLeomon（カイザーレオモン） — Digimon / Purple·Yellow / Lv.4 / DP 7000 / play cost 6 / Hybrid /
//!   Variable / [Cyborg].
//! Digivolve: Purple·Yellow Lv.3: Cost 4. (Also onto a [Koichi Kimura] Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Koichi Kimura]: Cost 3/[Loweemon]: Cost 1
//!         ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//!         [On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! Security: (none)
//! Q&A: Q3023-3025/Q6653-6655 — spirit-from-Tamer semantics (the digivolved-from Tamer is NOT treated as
//!   a Digimon; bonus draw still happens; can't attack the turn the Tamer was played; a Tamer placed
//!   under is a digivolution card conferring its INHERITED — not security — effects).
//!
//! Q&A references: Q2913.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_077::DELETE_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-077",
    name: "カイザーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed Purple·Yellow Lv.3 cost-4 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Koichi Kimura]: Cost 3 (Tamer name_exact).
        DigivolveReq {
            cost: 3,
            name_exact: Some("木村輝一"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Loweemon]: Cost 1 (Digimon name_exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("レーベモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    // COLOUR spirit (the generic "from Tamer" line): onto a purple Tamer for the printed Lv.3 cost (4).
    digivolve_onto_tamer: &[
        SpiritEvolution {
            names: &["木村輝一"],
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Purple),
            cost: SpiritCost::Memory(4),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Yellow),
            cost: SpiritCost::Memory(4),
            ..SpiritEvolution::EMPTY
        },
    ],
    properties: &[Property::Retaliation],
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
            "[On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.",
            "【登場時】【進化時】Lv.4以下の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】消滅對方1隻Lv.4以下的數碼寶貝。",
            "【登场时】【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    // inherited ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOWEEMON: CardDef = CardDef {
        number: "T-LOW",
        name: "レーベモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static KOICHI: CardDef = CardDef {
        number: "T-KOI",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple, Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_retaliation() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT18-077"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "printed ＜Retaliation＞"
        );
    }

    // inherited ＜Retaliation＞ granted while buried.
    #[test]
    fn inherited_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-077", "T-O4"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "carrier gains inherited ＜Retaliation＞"
        );
    }

    // [When Digivolving]: delete an opponent ≤Lv4 Digimon; a Lv.5 is NOT a valid target.
    #[test]
    fn digivolving_deletes_le4_opponent() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["BT18-077".into()];
        g.players[0].deck = vec!["T-P3".into()];
        g.players[1].battle.push(inst(20, &["T-O4"])); // Lv.4 → deletable
        g.players[1].battle.push(inst(21, &["T-O5"])); // Lv.5 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&20) && !options.contains(&21),
                        "only ≤Lv4 targetable"
                    );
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
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤Lv4 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the Lv.5 opponent survives"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_deletes_le4_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-077".into()];
        g.players[1].battle.push(inst(20, &["T-O4"])); // Lv.4 → deletable
        g.players[1].battle.push(inst(21, &["T-O5"])); // Lv.5 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&20) && !options.contains(&21),
                        "only ≤Lv4 targetable"
                    );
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
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤Lv4 opponent was deleted by [On Play]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the Lv.5 opponent survives"
        );
    }

    // [Loweemon] named line: KaiserLeomon digivolves from a [Loweemon] for cost 1.
    #[test]
    fn loweemon_named_line() {
        let reg = Registry::new(vec![&CARD, &LOWEEMON, &PURPLE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LOW"]));
        g.players[0].hand = vec!["BT18-077".into()];
        g.players[0].deck = vec!["T-P3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![])); // no opp to delete
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-077"),
            "digivolved onto Loweemon via the named line"
        );
        assert_eq!(c.memory, 4, "[Loweemon] line cost 1 paid (5 → 4)");
    }

    // [Koichi Kimura] named line: KaiserLeomon onto a [Koichi Kimura] Tamer for the cheaper cost 3.
    #[test]
    fn koichi_named_line() {
        let reg = Registry::new(vec![&CARD, &KOICHI, &PURPLE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-KOI"]));
        g.players[0].hand = vec!["BT18-077".into()];
        g.players[0].deck = vec!["T-P3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    let pick = labels.iter().position(|l| l.en.contains('3')).unwrap_or(0);
                    e.answer_choice(Answer::Number(pick as i32))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-077"),
            "digivolved onto the Koichi Kimura Tamer"
        );
        assert_eq!(
            c.memory, 3,
            "the cheaper [Koichi Kimura] line cost 3 paid (6 → 3)"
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
            colors: &[Color::Purple],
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
        g.players[0].hand = vec!["BT18-077".into()];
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
            Some("BT18-077"),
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
        g.players[0].hand = vec!["BT18-077".into()];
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
            c.players[0].hand.iter().any(|x| x == "BT18-077"),
            "the hand card stayed put"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }

    #[test]
    fn printed_tamer_routes_accept_each_color_and_the_named_tamer() {
        let cases = [
            (&crate::cards::card_bt14_087::CARD, Some(4)),
            (&crate::cards::card_bt14_084::CARD, Some(4)),
            (&crate::cards::card_bt7_091::CARD, Some(3)),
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
