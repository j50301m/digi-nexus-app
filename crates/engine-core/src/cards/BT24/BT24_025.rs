//! BT24-025 Shellmon（シェルモン） — Digimon / Blue / Lv.4 / DP 4000 / play 4 / Champion / Data /
//!   [Mollusk]/[Iliad]/[TS].
//! Digivolve: Blue Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   [Your Turn] When any of your other blue Digimon with the [TS] trait unsuspend, this Digimon
//!     may digivolve into [Venusmon] in the hand, ignoring level.
//!   [End of Your Turn] [Once Per Turn] 1 of your other Digimon with the [TS] trait may unsuspend.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)
//! Q&A: Q5605 — an unsuspend-phase trigger digivolve resolves DURING the unsuspend phase (the
//!   [When Digivolving] effects it triggers activate there). Q5603/Q5604 (blank answers): per the
//!   BT7-110/BT12-089 ignore-level convention only the LEVEL half of a requirement line is
//!   waived — colour/trait/name halves still bind — and when several lines qualify at distinct
//!   costs the player picks which one to pay.

use crate::card_query::catalog::bt24_025 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_025::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt24_025::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt24_025::UNSUSPEND_PICK;
use crate::decision::prompt::catalog::bt24_025::VENUSMON_PICK;

/// `[Your Turn]` `When::WhenUnsuspended` observer: another of your blue [TS] Digimon unsuspended
/// "[Venusmon]" — the bare-bracket exact name (alias-aware).
fn venusmon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
}

/// → this Digimon may digivolve into [Venusmon] in hand, ignoring level.
fn other_unsuspend_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.iid != me
            && m.owner == ctx.controller
            && m.facts.is_digimon
            && m.facts.matches_trait(&query::PRINTED_1)
            && m.facts.colors.contains(&Color::Blue)
    }) {
        return Ok(Outcome::Nothing);
    }
    // "[Venusmon] in the hand" (bare-bracket exact name, alias-aware) — the slots this Digimon can
    // actually digivolve into, read on the same level-waived axis the op declares.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt24_025::IGNORE_LEVEL.mode(),
        LineScope::PrintedRequirements,
        None,
        &venusmon_card,
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &VENUSMON_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        // "ignoring level" waives the LEVEL half only; colour, trait and name halves still bind, and
        // several qualifying lines at distinct costs are the player's choice (§8-1-2-1).
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::bt24_025::IGNORE_LEVEL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[End of Your Turn][OPT]`: 1 of your other [TS] Digimon may unsuspend.
fn end_of_turn_unsuspend(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "End of YOUR Turn"
    }
    let cands = ctx.all_digimons(
        Filter::your_digimon()
            .with_trait(&crate::card_query::catalog::bt24_025::PRINTED_1)
            .exclude(ctx.self_iid.clone()),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-025",
    name: "シェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MOLLUSK,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["水棲型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your other Digimon with the [TS] trait may unsuspend.",
                "【自分のターン終了時】[ターンに1回]特徴に「TS」を持つ他の自分のデジモン1体をアクティブにできる。",
                "【我方回合結束時】［每回合1次］我方1隻其他擁有「TS」特徵的數碼寶貝可以置為活動狀態。",
                "【我方的回合结束时】[每回合1次]可以将我方另1只拥有“TS”特征的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your other blue Digimon with the [TS] trait unsuspend, this Digimon may digivolve into [Venusmon] in the hand, ignoring level.",
                "【自分のターン】特徴に「TS」を持つ青の他の自分のデジモンがアクティブになったとき、このデジモンを手札の「ウェヌスモン」にLv.を無視して進化できる。",
                "【我方回合】我方其他擁有「TS」特徵藍色的數碼寶貝為活動狀態時，此數碼寶貝可無視Lv.進化成手牌中的「維納斯獸」。",
                "【我方的回合】当我方其它拥有“TS”特征的蓝色数码宝贝转换为活跃状态时，可以将此数码宝贝无视Lv.数值进化成手牌中的“维纳斯兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| other_unsuspend_digivolve(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_unsuspend(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Venusmon] with a dual-requirement shape: blue Lv.5 cost 4 + Lv.5 w/[TS] cost 3 —
    // Shellmon (blue, [TS], Lv.4) qualifies for BOTH once level is ignored.
    static VENUS: CardDef = CardDef {
        number: "T-VEN",
        name: "ウェヌスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[
            DigivolveReq {
                colors: &[Color::Blue],
                level: Some(5),
                cost: 4,
                ..DigivolveReq::EMPTY
            },
            DigivolveReq {
                level: Some(5),
                traits: &["TS"],
                cost: 3,
                ..DigivolveReq::EMPTY
            },
        ],
        traits: &[crate::TypeTrait::OLYMPOS_XII],
        ..CardDef::EMPTY
    };
    // A blue [TS] Digimon (the unsuspend observer subject / unsuspend target).
    static BLUETS: CardDef = CardDef {
        number: "T-BTS",
        name: "Bluetsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A blue Digimon WITHOUT [TS] — its unsuspend must not trigger the digivolve.
    static BLUEPLAIN: CardDef = CardDef {
        number: "T-BPL",
        name: "Blueplainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    /// A [Venusmon] whose only line wants a RED Lv.5 — waiving the level leaves the colour half.
    static VENUS_RED_LINE: CardDef = CardDef {
        number: "T-VENR",
        name: "ウェヌスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::OLYMPOS_XII],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [End of Your Turn] unsuspends the other [TS] Digimon; the unsuspend (still your turn)
    // triggers the [Your Turn] observer → Shellmon digivolves into the hand [Venusmon], ignoring
    // level. Both printed lines qualify at once, so §8-1-2-1 asks which one to pay.
    #[test]
    fn end_of_turn_unsuspend_chains_into_venusmon_digivolve() {
        let reg = Registry::new(vec![&CARD, &VENUS, &BLUETS, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-025"], false));
        g.players[0].battle.push(inst(2, &["T-BTS"], true)); // suspended other blue [TS]
        g.players[0].hand = vec!["T-VEN".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[1].deck = vec!["T-FILL".into(); 3]; // p1's turn draw after the pass
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // ends your turn → [End of Your Turn] fires
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "[End of Your Turn]: the other [TS] Digimon unsuspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-VEN"),
            "Shellmon digivolved into [Venusmon] ignoring level"
        );
    }

    // "Ignoring level" waives the LEVEL half only — a red Lv.5 line still refuses this blue
    // Shellmon, so nothing digivolves.
    #[test]
    fn a_source_the_printed_line_rejects_does_not_digivolve() {
        // A [Main] driver that unsuspends iid 2 during your own Main phase.
        static UNSUSPENDER: CardDef = CardDef {
            number: "T-UNS",
            name: "Unsusmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Unsuspend {
                                iid: ctx.game.test_reference(2),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VENUS_RED_LINE, &BLUETS, &FILL, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-025"], false));
        g.players[0].battle.push(inst(2, &["T-BTS"], true));
        g.players[0].battle.push(inst(3, &["T-UNS"], false));
        g.players[0].hand = vec!["T-VENR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["BT24-025".to_string()]),
            "the stack is untouched"
        );
        assert_eq!(c.players[0].hand, ["T-VENR"], "the card stayed in hand");
        assert_eq!(c.memory, 5);
    }

    // A non-[TS] blue Digimon unsuspending does NOT open the digivolve window.
    #[test]
    fn non_ts_unsuspend_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &VENUS, &BLUEPLAIN, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; passing runs p0's unsuspend phase
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-025"], false));
        g.players[0].battle.push(inst(2, &["T-BPL"], true)); // suspended, blue, NOT [TS]
        g.players[0].hand = vec!["T-VEN".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            // Any gate answered "no" — but none should be the digivolve gate.
            let d = e.decision().expect("d");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(DIGIVOLVE_GATE.text()),
                "no digivolve offer for a non-[TS] unsuspend"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEN"),
            "[Venusmon] stayed in hand"
        );
    }

    // Inherited ＜Jamming＞ while buried + (Rule) Aquatic.
    #[test]
    fn inherited_jamming_and_rule_trait() {
        let reg = Registry::new(vec![&CARD, &VENUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-025", "T-VEN"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞ when buried"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "水棲型"),
            "(Rule) [Aquatic]"
        );
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_end_of_turn_keeps_active_printed_recipients_and_decline()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, accept) in [(false, true), (true, true), (true, false)] {
            // Trusted snapshot: the selected recipient satisfies this card's printed color, role and trait.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(1, &[CARD.number], false),
                state_instance(2, &["BT24-024"], rested),
                state_instance(3, &["BT24-024"], true),
                state_instance(4, &["ST1-03"], true),
            ];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(&mut engine, &registry, Ok(Action::Pass)),
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("end-of-turn selection")?;
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = d.kind.selection_kind()
            else {
                return Err("own optional selection".into());
            };
            assert_eq!(options, &vec![2, 3]);
            assert_eq!((*min, *max), (1, 1));
            assert_eq!(
                state_selection_answer(
                    &mut engine,
                    &registry,
                    if accept {
                        Answer::Iids(vec![2])
                    } else {
                        Answer::Optional(None)
                    }
                )?,
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(rested && !accept)
            );
            for iid in [3, 4] {
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(true)
                );
            }
            let step = engine.completed_steps().first().ok_or("completed pass")?;
            assert_eq!(step.events.iter().filter(|event| matches!(event, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(CARD.number))).count(), usize::from(accept));
            assert_eq!(step.events.iter().filter(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(2))).count(), usize::from(rested && accept));
        }
        Ok(())
    }
}
