//! EX3-070 Avalon's Gate（アヴァロンズゲート） — Green/Blue Option, play cost 3, rarity U.
//! Effect: [Main] Activate 1 of the effects below. If you have a Digimon with [Examon] in its name
//!         in play, activate all of the effects below instead.
//!         ・Suspend 1 of your opponent's Digimon, and 1 of your Digimon gains ＜Piercing＞ for the turn.
//!         ・Unsuspend 1 of your Digimon.
//! Inherited: (none — Options have no inherited box)
//! Security: [Security] Suspend 1 of your opponent's Digimon, and unsuspend 1 of your Digimon.
//! Q&A: Q3435 — the [Security] effect activates even if you/your opponent have no Digimon: do the
//!       applicable part (suspend an opponent Digimon if you have any, unsuspend one of yours if the
//!       opponent has none — i.e. each half fizzles independently on an empty side).
//!

use crate::card_query::catalog::ex3_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_070::MODE_PICK;
// Mode labels matching the card's bullet lines (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex3_070::MODE_SUSPEND_PIERCE;
use crate::decision::prompt::catalog::ex3_070::MODE_UNSUSPEND;
use crate::decision::prompt::catalog::ex3_070::PIERCING_PICK;
use crate::decision::prompt::catalog::ex3_070::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex3_070::UNSUSPEND_PICK;

fn effect_b(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)?
            .map(|iid| Op::Unsuspend { iid })
            .into_iter()
            .collect(),
    ))
}

fn grant_piercing(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PIERCING_PICK)?
            .map(|iid| Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::Piercing,
                duration: Duration::ThisTurn,
            })
            .into_iter()
            .collect(),
    ))
}

fn effect_a(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
        .map(|iid| Op::Suspend { iid })
        .into_iter()
        .collect::<Vec<_>>();
    if ops.is_empty() {
        grant_piercing(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| grant_piercing(ctx)))
    }
}

fn effect_a_then_b(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
        .map(|iid| Op::Suspend { iid })
        .into_iter()
        .collect::<Vec<_>>();
    if ops.is_empty() {
        return grant_piercing_then_b(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        grant_piercing_then_b(ctx)
    }))
}

fn grant_piercing_then_b(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::your_digimon(), false, &PIERCING_PICK)?
        .map(|iid| Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        })
        .into_iter()
        .collect::<Vec<_>>();
    if ops.is_empty() {
        effect_b(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| effect_b(ctx)))
    }
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let has_examon = !ctx
        .all_digimons(Filter::your_digimon().matches_name(&query::NAME_CONTAINS_EXAMON))
        .is_empty();
    let a_viable = !ctx.all_digimons(Filter::opponent_digimon()).is_empty()
        || !ctx.all_digimons(Filter::your_digimon()).is_empty();
    let b_viable = !ctx.all_digimons(Filter::your_digimon()).is_empty();
    if has_examon {
        effect_a_then_b(ctx)
    } else {
        // "Activate 1 of the effects below" — only viable modes are offered.
        let mode = match (a_viable, b_viable) {
            (true, true) => {
                ctx.pick_mode_prompt(&[&MODE_SUSPEND_PIERCE, &MODE_UNSUSPEND], &MODE_PICK)?
            }
            (true, false) => 0,
            (false, true) => 1,
            (false, false) => return Ok(Outcome::Nothing),
        };
        if mode == 0 {
            effect_a(ctx)
        } else {
            effect_b(ctx)
        }
    }
}

/// `[Security]`: suspend 1 opponent Digimon + unsuspend 1 of your Digimon (each half independent).
fn security_effect(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
        .map(|iid| Op::Suspend { iid })
        .into_iter()
        .collect::<Vec<_>>();
    if ops.is_empty() {
        effect_b(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| effect_b(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX3-070",
    name: "アヴァロンズゲート",
    card_type: CardType::Option,
    colors: &[Color::Green, Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Activate 1 of the effects below. If you have a Digimon with [Examon] in its name in play, activate all of the effects below instead.・Suspend 1 of your opponent's Digimon, and 1 of your Digimon gains ＜Piercing＞ for the turn.・Unsuspend 1 of your Digimon.",
                "【メイン】以下の効果から1つを発揮する。名称に「エグザモン」を含む自分のデジモンがいるなら、代わりに以下の効果全てを発揮する。・相手のデジモン1体をレストさせ、このターンの間、自分のデジモン1体は≪貫通≫を得る。・自分のデジモン1体をアクティブにする。",
                "【主要】發揮以下其中1種効果。若場上存在我方名稱包含「艾克薩獸」的數碼寶貝，則發揮以下所有效果。・使對方1隻數碼寶貝休息，在這個回合，我方1隻數碼寶貝獲得《貫通》。・將我方1隻數碼寶貝置為活動狀態。",
                "【主要】选择以下的1个效果发动。若我方场上存在名称中包含“艾可萨兽”的数码宝贝，则改为发动以下的所有效果。\n·将对方的1只数码宝贝转换为休息状态，本回合中，我方的1只数码宝贝获得《贯通》效果。\n·将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 1 of your opponent's Digimon, and unsuspend 1 of your Digimon.",
                "【セキュリティ】相手のデジモン1体をレストさせ、自分のデジモン1体をアクティブにする。",
                "【安全區】使對方1隻數碼寶貝休息，將我方1隻數碼寶貝置為活動狀態。",
                "【安防】将对方的1只数码宝贝转换为休息状态，将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Greensrc",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EXAMON: CardDef = CardDef {
        number: "T-EX",
        name: "エグザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A blue Digimon so the Green/Blue Option meets its §4-22 colour requirement on the [Main] tests.
    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, susp: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(susp)
    }

    fn has_piercing(g: &Game, iid: crate::Iid) -> bool {
        g.players
            .iter()
            .flat_map(|p| p.battle.iter())
            .find(|i| i.iid == iid)
            .is_some_and(|i| {
                i.buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Keyword(Kw::Piercing))
            })
    }

    // [Main] without an [Examon]: pick mode 0 (A) → suspend an opponent Digimon + give one of yours
    // ＜Piercing＞. Effect B does NOT happen.
    #[test]
    fn main_no_examon_picks_one_effect() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-SRC", false)); // your Digimon (Piercing recipient)
        g.players[0].battle.push(inst(2, "T-SRC", true)); // a suspended ally (would be B's target)
        g.players[0].battle.push(inst(3, "T-BLUE", false)); // §4-22 blue colour anchor
        g.players[0].hand = vec!["EX3-070".into()];
        g.players[1].battle.push(inst(9, "T-FOE", false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // effect A
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&9) {
                        e.answer_choice(Answer::Iids(vec![9])) // suspend the opponent
                    } else if options.contains(&1) {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 9)
                                .is_some_and(|i| i.suspended),
                            "the opponent is suspended before choosing ＜Piercing＞"
                        );
                        e.answer_choice(Answer::Iids(vec![1])) // Piercing to your unsuspended Digimon
                    } else {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    }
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
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "opponent suspended (A)"
        );
        assert!(has_piercing(c, 1), "your Digimon gained ＜Piercing＞ (A)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the suspended ally stays suspended (B not chosen)"
        );
    }

    // [Main] WITH an [Examon] in play: do BOTH effects — suspend an opponent, grant ＜Piercing＞, AND
    // unsuspend a suspended ally (no mode choice).
    #[test]
    fn main_with_examon_does_both() {
        let reg = Registry::new(vec![&CARD, &SRC, &EXAMON, &FOE, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-EX", false)); // [Examon]
        g.players[0].battle.push(inst(2, "T-SRC", true)); // a suspended ally (B target / Piercing target)
        g.players[0].battle.push(inst(3, "T-BLUE", false)); // §4-22 blue colour anchor
        g.players[0].hand = vec!["EX3-070".into()];
        g.players[1].battle.push(inst(9, "T-FOE", false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_mode = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => {
                    saw_mode = true;
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&9) {
                        e.answer_choice(Answer::Iids(vec![9])) // suspend opponent (A)
                    } else if options.contains(&2) {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 9)
                                .is_some_and(|i| i.suspended),
                            "effect A resolves before its ＜Piercing＞ choice"
                        );
                        e.answer_choice(Answer::Iids(vec![2])) // Piercing / unsuspend the ally
                    } else {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !saw_mode,
            "with an [Examon] both effects run — no mode choice"
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "opponent suspended (A)"
        );
        assert!(has_piercing(c, 2), "your Digimon gained ＜Piercing＞ (A)");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the ally was unsuspended (B)"
        );
    }

    // [Security]: suspend an opponent Digimon and unsuspend one of yours.
    #[test]
    fn security_suspends_opponent_and_unsuspends_yours() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn attacking p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FOE", false)); // p1 attacker
        g.players[0].battle.push(inst(2, "T-SRC", true)); // p0's suspended ally (unsuspend target)
        g.players[0].security = vec!["EX3-070".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&2) {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .is_some_and(|i| i.suspended),
                            "the security suspend resolves before the unsuspend choice"
                        );
                    }
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.suspended)
                .unwrap_or(true),
            "p1's attacker suspended by the [Security]"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "p0's ally unsuspended by the [Security]"
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    #[test]
    fn selection_b_unsuspend_mode_and_security_keep_active_targets() {
        let blue = &crate::cards::card_bt1_035::CARD;
        let plain = &crate::cards::card_st1_03::CARD;
        // SRC is an explicit green color anchor, with no invented effect.
        let registry = Registry::new(vec![&CARD, &SRC, blue, plain]);
        for (rested, chosen) in [(false, 1), (true, 3)] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[SRC.number], false),
                selection_b_instance(2, &[blue.number], false),
                selection_b_instance(3, &[plain.number], rested),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            let mut engine = Engine::new(game, &registry);
            let (mut mode, mut target) = (false, false);
            selection_b_drive(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(MODE_PICK.text()) {
                        mode = true;
                        let DecisionKind::ChooseMode { labels, .. } = d.kind.selection_kind()
                        else {
                            panic!("mode selection")
                        };
                        assert_eq!(
                            *labels,
                            vec![
                                MODE_SUSPEND_PIERCE.text().clone(),
                                MODE_UNSUSPEND.text().clone()
                            ]
                        );
                        Answer::Number(1)
                    } else if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        target = true;
                        selection_b_options(d, &[1, 2, 3]);
                        Answer::Iids(vec![chosen])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(
                mode && target,
                "unsuspend is a legal mode with only active own Digimon"
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (rested && chosen != 3))
            );
        }
        for chosen in [1, 3] {
            let mut game = selection_b_game();
            game.turn = 1;
            game.memory = -10;
            game.players[0].battle = vec![
                selection_b_instance(1, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[0].security = vec![SecCard::down(CARD.number.into())];
            game.players[1].battle = vec![selection_b_instance(10, &[plain.number], false)];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Player,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[1, 3]);
                        Answer::Iids(vec![chosen])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != 3))
            );
        }
    }
}
