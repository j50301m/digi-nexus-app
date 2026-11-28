//! EX2-038 Justimon Blitz Arm（ジャスティモン：ブリッツアーム） — Digimon / Black / Lv.6 / DP 11000 / play 12 / Mega / Vaccine /
//!   [Cyborg].
//! Digivolve: Black Lv.5: Cost 3.
//! [Effect] [When Digivolving] Activate 1 of the effects below.
//!            ・This Digimon gets +2000 DP for the turn.
//!            ・Unsuspend this Digimon.
//!            ・Delete 1 of your opponent's Digimon with a play cost of 5 or less.
//!          [When Attacking][Once Per Turn] For each Tamer you have in play, activate this Digimon's
//!            [When Digivolving] effect.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3331 — the [When Attacking] effect does NOT activate at all if you have no Tamers in play.
//!   Q3332 — you may pick the SAME [When Digivolving] mode multiple times (once per Tamer).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_038::MODE_PROMPT;
// Mode labels matching the card's three bullet lines (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex2_038::DELETE_PICK;
use crate::decision::prompt::catalog::ex2_038::MODE_DELETE;
use crate::decision::prompt::catalog::ex2_038::MODE_DP_PLUS;
use crate::decision::prompt::catalog::ex2_038::MODE_UNSUSPEND;

/// The number of the controller's battle-area Tamers (top = a Tamer).
fn tamers_in_play<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> usize {
    let registry = registry.read_registry();

    game.battle(player)
        .filter(|i| top_card_def(game, registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// Choose one mode for the acting Digimon.
fn activate_one_mode(ctx: &Ctx, me: Iid, ops: &mut Vec<Op>) -> Result<(), NeedDecision> {
    let choice = ctx.pick_mode_prompt(
        &[&MODE_DP_PLUS, &MODE_UNSUSPEND, &MODE_DELETE],
        &MODE_PROMPT,
    )?;
    match choice {
        0 => ops.push(Op::ModifyDp {
            iid: me,
            delta: 2000,
            duration: Duration::ThisTurn,
        }),
        1 => ops.push(Op::Unsuspend { iid: me }),
        _ => {
            if let Some(t) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(5),
                false,
                &DELETE_PICK,
            )? {
                ops.push(Op::Delete { iid: t });
            }
        }
    }
    Ok(())
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    activate_one_mode(ctx, me, &mut ops)?;
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q3331: no Tamers in play ⇒ the whole effect does not activate.
    let n = tamers_in_play(ctx.game, ctx.registry, ctx.controller);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    repeat_modes(ctx, me, n)
}

fn repeat_modes(ctx: &Ctx, me: Iid, times: usize) -> RunResult {
    for remaining in (0..times).rev() {
        let mut ops = Vec::new();
        activate_one_mode(ctx, me.clone(), &mut ops)?;
        if ops.is_empty() {
            continue;
        }
        if remaining == 0 {
            return Ok(Outcome::Sequence(ops));
        }
        return Ok(Outcome::then_sequence(ops, move |ctx, _| {
            repeat_modes(ctx, me, remaining)
        }));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX2-038",
    name: "ジャスティモン：ブリッツアーム",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Activate 1 of the effects below. ・This Digimon gets +2000 DP for the turn. ・Unsuspend this Digimon. ・Delete 1 of your opponent's Digimon with a play cost of 5 or less.",
                "【進化時】以下の効果から1つを選んで発揮する。・このターンの間、このデジモンをDP+2000。・このデジモンをアクティブにする。・登場コスト5以下の相手のデジモン1体を消滅させる。",
                "【進化時】選擇並發揮以下其中1項效果。・此回合內，此數碼寶貝的DP值+2000。・此數碼寶貝置為活動狀態。・消滅對方1隻登場消耗值5以下的數碼寶貝。",
                "【进化时】选择以下的1个效果发动。\n・本回合中，此数码宝贝的DP+2000。\n・将此数码宝贝转换为活跃状态。\n・消灭对方1只登场费用不高于5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] For each Tamer you have in play, activate this Digimon's [When Digivolving] effect.",
                "【アタック時】［ターンに1回］自分のテイマー1体ごとに、このデジモンの【進化時】効果を発揮する。",
                "【攻擊時】［每回合1次］每有1隻我方馴獸師，發揮此數碼寶貝的【進化時】效果。",
                "【攻击时】[每回合1次]我方的场上每存在1张驯兽师，发动1次此数码宝贝的【进化时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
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
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A cost-5 opponent Digimon (deletable) and a cost-6 one (not).
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] delete mode removes a cost-5 opponent Digimon.
    #[test]
    fn when_digivolving_delete_mode() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX2-038".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(2)), // delete mode
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-5 opponent Digimon was deleted"
        );
    }

    // [When Attacking] (effect index 1) end-to-end: two Tamers in play run the chooser twice
    // (Q3332 — the same mode may be picked again), so the +2000 DP mode stacks to +4000.
    #[test]
    fn when_attacking_runs_the_chooser_once_per_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP5, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-038"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].battle.push(inst(3, &["T-TAM"]));
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut modes = 0;
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 11000 + modes * 2000);
                    modes += 1;
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_ne!(result, StepResult::AwaitDecision);
        assert_eq!(modes, 2);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            11000 + 4000,
            "one +2000 DP activation per Tamer in play"
        );
    }

    #[test]
    fn repeated_delete_chooses_from_the_updated_board() {
        let reg = Registry::new(vec![&CARD, &OPP5, &TAMER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 6;
        game.memory = 3;
        game.next_iid = 50;
        game.players[0].battle = vec![
            inst(1, &[CARD.number]),
            inst(2, &[TAMER.number]),
            inst(3, &[TAMER.number]),
        ];
        game.players[1].battle = vec![
            inst(10, &[OPP5.number]),
            inst(11, &[OPP5.number]),
            inst(12, &[OPP5.number]),
        ];
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut picks = 0;
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match engine.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => engine.answer_choice(Answer::Number(2)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        if picks == 0 {
                            vec![10, 11, 12]
                        } else {
                            vec![11, 12]
                        }
                    );
                    assert_eq!(engine.game().players[1].trash.len(), picks);
                    let target = if picks == 0 { 10 } else { 11 };
                    picks += 1;
                    engine.answer_choice(Answer::Iids(vec![target]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    engine.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_ne!(result, StepResult::AwaitDecision);
        assert_eq!(picks, 2);
        assert_eq!(engine.committed().players[1].battle.len(), 1);
        assert_eq!(engine.committed().players[1].battle[0].iid, 12);
        assert_eq!(engine.committed().players[1].trash.len(), 2);
    }

    // Q3331: with no Tamers in play the [When Attacking] box does not activate at all — no mode
    // question is asked (an unspent script answer would fail the run).
    #[test]
    fn when_attacking_without_tamers_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP5, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-038"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            11000,
            "no Tamers ⇒ the whole effect is skipped"
        );
    }

    // The [When Attacking] gate counts Tamers.
    #[test]
    fn tamers_gate_count() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SRC]);
        let mut g = Game::new();
        g.next_iid = 50;
        assert_eq!(
            tamers_in_play(crate::CardBoard::test_full(&g, 0), &reg, 0),
            0,
            "no Tamers"
        );
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].battle.push(inst(3, &["T-SRC"])); // a Digimon, not a Tamer
        assert_eq!(
            tamers_in_play(crate::CardBoard::test_full(&g, 0), &reg, 0),
            2,
            "two Tamers (the Digimon is not counted)"
        );
    }
}
