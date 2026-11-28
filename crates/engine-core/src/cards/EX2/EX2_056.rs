//! EX2-056 Takato Matsuki（松田啓人） — Tamer / Red / play cost 3.
//! Effect: [Your Turn] When an opponent's Digimon is deleted, you may suspend this Tamer to gain 1
//!         memory.
//!         [Your Turn] When one of your Digimon would digivolve into a Digimon with [Gallantmon] or
//!         [Growlmon] in its name, that Digimon gains "[When Digivolving] ＜Blitz＞ (This Digimon can
//!         attack when your opponent has 1 or more memory.)" for the turn.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//! Q3348: the [When Digivolving] effect is granted in the Would window and remains even if
//! the digivolution later fails because its cost cannot be paid.
//! The granted body offers the effect attack at When Digivolving, not a later Main action.

use crate::card_query::catalog::ex2_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_056::SUSPEND_GATE;

/// "a Digimon with [Gallantmon] or [Growlmon] in its name" (§2-3-1-3 name-contains).
fn gallantmon_or_growlmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_GALLANTMON)
        || d.matches_name(&query::NAME_CONTAINS_GROWLMON)
}

const ON_OPPONENT_DIGIMON_DELETED_STAGES: EffectStage =
    EffectStage::If {
        condition: |ctx, _| {
            if ctx.game.turn() != ctx.controller {
                return false; // [Your Turn]
            }
            if !ctx.event.deletions().iter().any(|m| {
                m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon)
            }) {
                return false;
            }

            let Some(me) = ctx.self_iid.clone() else {
                return false;
            };
            // §15-7: the "by suspending this Tamer" cost is unavailable if it is already suspended.
            if is_suspended(ctx.game, me) || false {
                return false;
            }
            true
        },
        then: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&SUSPEND_GATE),
            payment: CostPlan::One(CostPart::SuspendSelf),
            benefit: &EffectStage::Process(|ctx, _| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            }),
        }),
    };

fn on_digivolve_grant_blitz(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::WouldDigivolve { into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !ctx
        .registry
        .get(into)
        .is_some_and(|card| (gallantmon_or_growlmon)(&card))
    {
        return Ok(Outcome::Nothing);
    }
    let targets: Vec<Iid> = ctx
        .digivolving_digimon_sources()
        .iter()
        .filter(|&iid| {
            ctx.game
                .battle(ctx.controller)
                .any(|instance| instance.iid() == *iid)
        })
        .cloned()
        .collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets,
        source: "EX2-056".into(),
        effect_idx: 3,
        expires: Duration::ThisTurn,
    }]))
}

fn granted_blitz(ctx: &Ctx) -> RunResult {
    let Some(attacker) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker }]))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[3],
    number: "EX2-056",
    name: "松田啓人",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[3],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)",
                "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
                "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
                "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an opponent's Digimon is deleted, you may suspend this Tamer to gain 1 memory.",
                "【自分のターン】相手のデジモンが消滅したとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】對方的數碼寶貝消滅時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当对方的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon would digivolve into a Digimon with [Gallantmon] or [Growlmon] in its name, that Digimon gains \"[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)\" for the turn.",
                "【自分のターン】自分のデジモンが名称に「デュークモン」か「グラウモン」を含むデジモンに進化するとき、このターンの間、そのデジモンは「【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）」を得る。",
                "【我方回合】我方數碼寶貝進化成名稱包含「紅蓮騎士獸」或「古拉獸」的數碼寶貝時，在這個回合，該數碼寶貝獲得「【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）」。",
                "【我方的回合】当我方的数码宝贝将要进化成名称中包含“公爵兽”或“古拉兽”的数码宝贝时，本回合中，该数码宝贝获得“【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）”效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OPPONENT_DIGIMON_DELETED_STAGES,
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_digivolve_grant_blitz(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_blitz(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A red Lv.3 source that digivolves into Growlmon.
    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GROWLMON: CardDef = CardDef {
        number: "T-GROWL",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g
    }

    // box0 [Your Turn]: an opponent Digimon deleted → suspend Takato for +1 memory.
    #[test]
    fn opp_deletion_suspends_for_memory() {
        // A cheap effect that deletes the opponent's Digimon so box0 observes it.
        static ZAP: CardDef = CardDef {
            number: "T-ZAP",
            name: "Zapmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &ZAP]);
        let mut g = game();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX2-056"])); // Takato (Tamer)
        g.players[0].battle.push(inst(2, &["T-ZAP"])); // the deleter
        g.players[1].battle.push(inst(10, &["T-OPP"])); // opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend Takato
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Takato suspended"
        );
        assert_eq!(c.memory, 1, "+1 memory");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted"
        );
    }

    // Q3348: the Would grant installs a When Digivolving body for this turn.
    #[test]
    fn digivolve_into_growlmon_grants_when_digivolving_blitz() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON]);
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX2-056"])); // Takato (the broadcast observer)
        g.players[0].battle.push(inst(2, &["T-GUIL"])); // the digivolving Guilmon
        g.players[0].hand = vec!["T-GROWL".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(host.installed().len(), 1);
        assert_eq!(host.installed()[0].source, "EX2-056");
        assert_eq!(host.installed()[0].effect_idx, 3);
        assert!(crate::has_keyword(c, &reg, 2, Property::Blitz));
    }

    #[test]
    fn would_grant_produces_an_immediate_optional_blitz_after_evolution() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON, &OPP]);
        for choice in [0, 1] {
            let mut g = game();
            g.memory = 1;
            g.players[0].battle = vec![inst(1, &["T-GUIL"]), inst(2, &["EX2-056"])];
            g.players[0].hand = vec!["T-GROWL".into()];
            g.players[0].deck = vec!["T-GUIL".into(); 3];
            g.players[1].security = vec!["T-OPP".into(); 2];
            let mut e = Engine::new(g, &reg);
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(e.committed(), &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            assert_eq!(e.act(action), StepResult::AwaitDecision);
            let d = e.decision().unwrap();
            let DecisionKind::ChooseMode { labels, .. } = &d.kind else {
                panic!("expected immediate Blitz: {:?}", d.kind);
            };
            assert_eq!(
                labels.iter().map(|s| s.en.as_ref()).collect::<Vec<_>>(),
                ["decline", "player"]
            );
            let saved = e.snapshot();
            let mut e = Engine::restore(saved, &reg);
            assert_eq!(e.answer_choice(Answer::Number(choice)), StepResult::Idle);
            let g = e.committed();
            assert_eq!(
                g.players[0].battle[0].stack(),
                &["T-GUIL".to_string(), "T-GROWL".to_string()]
            );
            assert_eq!(g.players[0].deck.len(), 2);
            assert_eq!(g.players[0].hand.len(), 1);
            assert_eq!(g.players[1].security.len(), 2 - choice as usize);
            assert!(!crate::has_keyword(g, &reg, 1, Property::Blitz));
        }
    }

    #[test]
    fn failed_payment_keeps_the_would_granted_effect_on_the_original_source() {
        static DRAIN: CardDef = CardDef {
            number: "T-DRAIN",
            name: "Cost window",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            effects: &[
                Effect::new(
                    When::WouldDigivolve,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: -11,
                                },
                            ]))
                        },
                    },
                ),
                Effect::new(
                    When::Main,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            Ok(crate::OutcomeData::then_sequence(
                                vec![crate::OpData::EffectDigivolveFromHand {
                                    controller: 0,
                                    target: ctx.game.test_reference(1),
                                    hand_index: 0,
                                    payment: Payment::FULL,
                                    requirements: RequirementMode::test_respect(),
                                    lines: LineScope::StandardActionRoutes,
                                    line_cost_cap: None,
                                }],
                                |ctx, applied| {
                                    assert!(!applied.took_effect(0));
                                    // Observe the already-failed preparation before the turn can end.
                                    let _ = ctx.pick_yesno_prompt(&SUSPEND_GATE)?;
                                    Ok(crate::OutcomeData::Nothing)
                                },
                            ))
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON, &DRAIN]);
        let mut g = game();
        g.memory = 1;
        g.players[0].battle = vec![
            inst(1, &["T-GUIL"]),
            inst(2, &["EX2-056"]),
            inst(3, &["T-DRAIN"]),
        ];
        g.players[0].hand = vec!["T-GROWL".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        let mut engine = Engine::new(g, &reg);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 3 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        let g = engine.game();
        assert_eq!(g.memory, -10);
        assert_eq!(g.players[0].battle[0].stack(), &["T-GUIL".to_string()]);
        assert_eq!(g.players[0].hand, ["T-GROWL"]);
        assert_eq!(g.players[0].deck.len(), 3);
        let grants = g.players[0].battle[0].installed();
        assert_eq!(grants.len(), 1);
        assert_eq!(grants[0].source, "EX2-056");
        assert_eq!(
            CARD.effects[grants[0].effect_idx].when,
            When::WhenDigivolving
        );
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
    }

    // box2 [Security] (effect index 2): the checked Takato is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["EX2-056".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-056")),
            "the checked Tamer was played to the field"
        );
        assert_eq!(c.memory, 0, "…without paying its memory cost");
        assert!(c.players[0].security.is_empty(), "the security card left");
    }

    // box1: digivolving into a NON-[Gallantmon]/[Growlmon] Digimon grants nothing.
    #[test]
    fn digivolve_into_other_grants_no_blitz() {
        static OTHER4: CardDef = CardDef {
            number: "T-OTH4",
            name: "デビドラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GUILMON, &OTHER4]);
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX2-056"]));
        g.players[0].battle.push(inst(2, &["T-GUIL"]));
        g.players[0].hand = vec!["T-OTH4".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !crate::has_keyword(e.committed(), &reg, 2, Property::Blitz),
            "no ＜Blitz＞ for a non-matching digivolution"
        );
    }
}
