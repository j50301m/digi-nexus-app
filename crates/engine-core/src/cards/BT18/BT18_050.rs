//! BT18-050 Petaldramon（ペタルドラモン） — Digimon / Green / Lv.4 / DP 6000 / play cost 6 / Hybrid / Variable /
//!   [Vegetation].
//! Digivolve: Green Lv.3: Cost 3. (Also onto a green Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Arbormon]: Cost 1
//!         [On Play] [When Digivolving] 1 of your level 4 or lower Digimon with [Plant] or [Vegetation]
//!           in any of its traits may unsuspend.
//! Inherited: [When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.
//! Security: (none)
//! Q&A: Q6624-6629 — digivolving from a Tamer (the colour spirit / the [Arbormon] line) does NOT treat
//!   the Tamer as a Digimon; the bonus draw still happens; can't attack the turn the Tamer was played;
//!   the Tamer placed under is a digivolution card conferring its INHERITED effects.

use crate::card_query::catalog::bt18_050 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_050::INH_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt18_050::UNSUSPEND_PICK;

/// 「特徴に「植物型」を含むLv.4以下のデジモン」
fn lv4_plant_or_vegetation(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.is_level_at_most(4) && d.matches_trait(&query::TRAIT_CONTAINS_VEGETATION)
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // §1-3-3: an already-active qualifying Digimon remains a legal target.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().max_level(4))
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| lv4_plant_or_vegetation(&d))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "may unsuspend" = an optional pick (0..1): the player may decline by choosing none.
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &UNSUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}

/// inherited `[When Attacking][OPT]`: suspend 1 opponent Digimon.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INH_SUSPEND_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Suspend { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-050",
    name: "ペタルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Arbormon]: Cost 1 (Digimon name_exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("アルボルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION],
    attribute: Attribute::Variable,
    // COLOUR spirit: digivolve from hand onto a green Tamer (treated as a Lv.3 Digimon) for the printed
    // Lv.3 line cost (3).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Green),

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体をレストさせる。",
                "【攻擊時】［每回合1次］使對方1隻數碼寶貝休息。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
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
                "[On Play] [When Digivolving] 1 of your level 4 or lower Digimon with [Plant] or [Vegetation] in any of its traits may unsuspend.",
                "【登場時】【進化時】特徴に「植物型」を含むLv.4以下の自分のデジモン1体をアクティブにできる。",
                "【登場時】【進化時】我方1隻含有「植物型」特徵Lv.4以下的數碼寶貝可置為活動狀態。",
                "【登场时】【进化时】可以将我方1只特征中包含“植物型”且等级不高于Lv.4的数码宝贝转换为活跃状态。",
            ),
        },
    ],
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    // A ≤Lv4 [Plant] Digimon to unsuspend.
    static PLANT4: CardDef = CardDef {
        number: "T-P4",
        name: "Plant4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ANCIENT_PLANT], // contains the 「植物型」 fragment
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: unsuspend a suspended ≤Lv4 [Plant] Digimon.
    #[test]
    fn when_digivolving_unsuspends_plant() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &PLANT4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3"], false)); // the digivolving source (→ Petaldramon)
        g.players[0].battle.push(inst(2, &["T-P4"], true)); // a suspended ≤Lv4 [Plant]
        g.players[0].hand = vec!["BT18-050".into()];
        g.players[0].deck = vec!["T-G3".into()];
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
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
            "the suspended ≤Lv4 [Plant] Digimon was unsuspended"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_unsuspends_plant() {
        let reg = Registry::new(vec![&CARD, &PLANT4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-050".into()];
        g.players[0].battle.push(inst(2, &["T-P4"], true)); // a suspended ≤Lv4 [Plant]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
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
            "the suspended ≤Lv4 [Plant] Digimon was unsuspended from [On Play]"
        );
    }

    // effect[2] inherited [When Attacking][OPT]: suspend 1 opponent Digimon.
    #[test]
    fn inherited_when_attacking_suspends_opponent() {
        static OPP: CardDef = CardDef {
            number: "T-OPP",
            name: "Oppmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREEN3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // Petaldramon buried under a top (ActiveAt::Inherited needs it NOT be its own top).
        g.players[0]
            .battle
            .push(inst(1, &["BT18-050", "T-G3"], false));
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended by the inherited box"
        );
    }

    // The newly evolved active Petaldramon is itself a qualifying recipient.
    #[test]
    fn active_self_remains_a_candidate() -> Result<(), Box<dyn std::error::Error>> {
        let reg = Registry::new(vec![&CARD, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3"], false));
        g.players[0].hand = vec!["BT18-050".into()];
        g.players[0].deck = vec!["T-G3".into()];
        let mut e = Engine::new(g, &reg);
        // §1-3-3: already-active self remains selectable.
        let r = state_input(
            &mut e,
            &reg,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        );
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            state_selection_answer(&mut e, &reg, Answer::Iids(vec![1]))?,
            StepResult::Idle
        );
        Ok(())
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() -> Result<(), Box<dyn std::error::Error>> {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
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
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT18-050".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            state_input(
                &mut e,
                &reg,
                Ok(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                })
            ),
            StepResult::AwaitDecision
        );
        let d = e.decision().ok_or("active plant recipient")?;
        let DecisionKind::ChooseDigimon {
            options, min, max, ..
        } = d.kind.selection_kind()
        else {
            return Err("expected active Petaldramon choice".into());
        };
        assert_eq!(options, &vec![1]);
        assert_eq!((*min, *max), (0, 1));
        assert_eq!(
            state_selection_answer(&mut e, &reg, Answer::Iids(vec![1]))?,
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-050"),
            "the Hybrid stacked onto the Tamer"
        );
        Ok(())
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
    fn state_selection_active_qualified_recipient_can_be_selected_or_declined()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, accept) in [(false, true), (true, true), (true, false)] {
            // Trusted snapshot: each named recipient satisfies this card's printed trait and level restrictions.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(2, &["ST4-04"], rested),
                state_instance(3, &["ST4-04"], true),
                state_instance(4, &["ST1-03"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 })
                ),
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("own unsuspend selection")?;
            let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind() else {
                return Err("own selection".into());
            };
            assert_eq!(options, &vec![2, 3, 30]);
            let answer = if accept {
                Answer::Iids(vec![2])
            } else {
                Answer::Iids(vec![])
            };
            assert_eq!(
                state_selection_answer(&mut engine, &registry, answer)?,
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, 4);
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
        }
        Ok(())
    }

    #[test]
    fn state_selection_inherited_can_choose_an_already_rested_opponent()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for rested in [false, true] {
            // Trusted snapshot: Lillymon evolved over Petaldramon; old Lillymon may attack.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![state_instance(1, &[CARD.number, "ST4-10"], false)];
            game.players[1].battle = vec![
                state_instance(10, &["ST1-03"], rested),
                state_instance(11, &["ST1-03"], false),
            ];
            game.players[1].security = vec!["ST1-03".into(); 2];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player
                    })
                ),
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("inherited suspend")?;
            let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind() else {
                return Err("opponent selection".into());
            };
            assert_eq!(options, &vec![10, 11]);
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Iids(vec![10]))?,
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .map(|i| i.suspended),
                Some(true)
            );
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 11)
                    .map(|i| i.suspended),
                Some(false)
            );
            assert_eq!(
                engine
                    .committed()
                    .used_counts()
                    .iter()
                    .filter(|((_, card, _), _)| card == CARD.number)
                    .map(|(_, count)| *count)
                    .sum::<u8>(),
                1
            );
        }
        Ok(())
    }
}
