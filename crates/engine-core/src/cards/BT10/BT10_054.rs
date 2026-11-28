//! BT10-054 Lamortmon（ラモールモン） — Green Digimon, Lv.5, DP 9000, play cost 8, Ultimate, [Beast], Vaccine.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [When Digivolving] Suspend 1 of your opponent's Digimon.
//!         [Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!           unsuspend this Digimon.
//!         [When Attacking] If you don't have a Tamer in play, lose 2 memory.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_054::SUSPEND_PICK;

fn when_digivolving_suspend_opp(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon to suspend
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

fn on_winning_battle_unsuspend_self(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

fn when_attacking_no_tamer_lose_memory(ctx: &Ctx) -> RunResult {
    // "If you don't have a Tamer in play" — scan the controller's battle area for a Tamer top.
    let has_tamer = ctx
        .game
        .battle(ctx.controller)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()));
    if has_tamer {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-054",
    name: "ラモールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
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
                "[When Digivolving] Suspend 1 of your opponent's Digimon.",
                "【進化時】相手のデジモン1体をレストさせる。",
                "【進化時】使對方1隻數碼寶貝休息。",
                "【进化时】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, unsuspend this Digimon.",
                "【自分のターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、このデジモンをアクティブにする。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，將此數碼寶貝置為活動狀態。",
                "【我方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you don't have a Tamer in play, lose 2 memory.",
                "【アタック時】自分のテイマーがいないとき、メモリー-2。",
                "【攻擊時】場上不存在我方馴獸師時，記憶體-2。",
                "【攻击时】当我方的场上不存在驯兽师时，内存值-2。",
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
                run: |ctx| when_digivolving_suspend_opp(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_winning_battle_unsuspend_self(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_no_tamer_lose_memory(ctx),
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
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolving into Lamortmon suspends a chosen opponent Digimon.
    #[test]
    fn when_digivolving_suspends_opp() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"], false));
        g.players[0].hand = vec!["BT10-054".into()];
        g.players[0].deck = vec!["T-FOE".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }

    static WEAK: CardDef = CardDef {
        number: "T-WEAK54",
        name: "Weakmon54",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER54: CardDef = CardDef {
        number: "T-TAM54",
        name: "Tamermon54",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [Your Turn][OPT] `When::WhenWinningBattle`: Lamortmon attacks and wins a battle (declaring
    // the attack suspends it as a COST, not an effect) → unsuspends itself afterward. A Tamer keeps
    // the [When Attacking] memory drawback from firing so the win is isolated.
    #[test]
    fn winning_battle_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &WEAK, &TAMER54]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-054"], false));
        g.players[0].battle.push(inst(2, &["T-TAM54"], false));
        // §11-2-7-1: an attack-target Digimon must be SUSPENDED to be a legal declared target.
        g.players[1].battle.push(inst(10, &["T-WEAK54"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the weaker opponent Digimon was deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended itself after winning the battle"
        );
    }

    // [When Attacking] no Tamer → lose 2 memory; with a Tamer → no loss.
    #[test]
    fn when_attacking_loses_memory_without_tamer() {
        // Without a Tamer.
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-054"], false));
        g.players[1].security = vec![];
        g.players[1].deck = vec!["T-FOE".into(); 2];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            -2,
            "lost 2 memory (no Tamer)"
        );

        // With a Tamer in play.
        let reg2 = Registry::new(vec![&CARD, &FOE, &TAMER]);
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 3;
        g2.memory = 5;
        g2.next_iid = 20;
        g2.players[0].battle.push(inst(1, &["BT10-054"], false));
        g2.players[0].battle.push(inst(2, &["T-TAM"], false));
        g2.players[1].security = vec![];
        g2.players[1].deck = vec!["T-FOE".into(); 2];
        let before2 = crate::memory_from(&g2, 0);
        let mut e2 = Engine::new(g2, &reg2);
        let mut r2 = e2.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard2 = 0;
        while r2 == StepResult::AwaitDecision && guard2 < 20 {
            guard2 += 1;
            r2 = e2.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r2, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e2.committed(), 0) - before2,
            0,
            "no loss with a Tamer in play"
        );
    }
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
    fn state_selection_keeps_rested_opponents_after_legal_evolution()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for rested in [false, true] {
            // Trusted snapshot: Togemon is a green Lv.4; Agumon is a Digimon.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].battle = vec![inst(1, &["ST4-06"], false)];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].battle = vec![
                inst(10, &["ST1-03"], rested),
                inst(11, &["ST1-03"], false),
                inst(12, &["ST1-03"], true),
            ];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(&game, &registry)
                    .map_err(|fault| format!("{fault:?}"))?
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                crate::state_selection_test_support::input(&mut engine, &registry, Ok(action)),
                StepResult::AwaitDecision
            );
            let decision = engine.decision().ok_or("suspend choice")?;
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = decision.kind.selection_kind()
            else {
                return Err("expected mandatory opponent selection".into());
            };
            assert_eq!(options, &vec![10, 11, 12]);
            assert_eq!((*min, *max), (1, 1));
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Iids(vec![10]))?,
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, 7);
            for (iid, suspended) in [(10, true), (11, false), (12, true)] {
                assert_eq!(
                    engine.committed().players[1]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(suspended)
                );
            }
        }
        Ok(())
    }
}
