//! LM-013 Diarbbitmon ACE（ディルビットモンACE） — Digimon, green, Lv.6, DP 11000, play 6.
//! Mega / Vaccine / 獣騎士型.
//! Digivolve: green Lv.5: Cost 3.
//! Effect: ［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【登場時】【進化時】相手のデジモン1体をレストさせる。その後、アクティブ状態の相手のデジモンがいないなら、メモリー+2。【アタック時】自分の手札から、「アンゴラモン」の記述があるデジモンカード1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを手札に戻す。
//! [特別ルール] ≪オーバーフロー《-4》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! Inherited: none
//! Security: none

use crate::card_query::catalog::lm_013 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_013::*;

fn blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-013");
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index,
        payment: Payment::WithoutPaying,
    }]))
}
fn gain_if_all_suspended(ctx: &Ctx) -> RunResult {
    Ok(
        if ctx
            .all_digimons(Filter::opponent_digimon().suspended(false))
            .is_empty()
        {
            Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }])
        } else {
            Outcome::Nothing
        },
    )
}
fn suspend_then(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND)? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| gain_if_all_suspended(ctx),
        )),
        None => gain_if_all_suspended(ctx),
    }
}
fn attack_play(ctx: &ActivationCtx) -> RunResult {
    let pool: Vec<_> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.is_digimon_card() && query::ANGORAMON.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY, |ctx| {
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_zoned_prompt(
                pool.iter().map(|(_, c)| c.clone()).collect(),
                vec![CardZone::Hand; pool.len()],
                1,
                1,
                &PLAY,
            ),
        )?;
        let Some(index) = picks.first().and_then(|&i| pool.get(i)).map(|(i, _)| *i) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Hand,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }],
            move |ctx, applied| {
                Ok(ops_or_nothing(
                    applied
                        .played()
                        .into_iter()
                        .map(|iid| Op::ScheduleFutureLeave {
                            repeat: false,
                            iid,
                            when_turn_count: ctx.game.turn_count(),
                            kind: FutureLeaveKind::ReturnTopToHand,
                            at: FutureLeaveAt::OpponentTurnEnd,
                        })
                        .collect(),
                ))
            },
        ))
    })
    .map(|v| v.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "LM-013",
    name: "ディルビットモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    traits: &[TypeTrait::BEAST_KNIGHT],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    also_named: &["ディルビットモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if they have no unsuspended Digimon, gain 2 memory.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、アクティブ状態の相手のデジモンがいないなら、メモリー+2。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，若場上不存在對方活動狀態的數碼寶貝，記憶體+2。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，若对方场上不存在处于活跃状态的数码宝贝，则内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 Digimon card with [Angoramon] in its text from your hand without paying the cost. At the next end of your opponent’s turn, return that Digimon to the hand.",
                "【アタック時】自分の手札から、「アンゴラモン」の記述があるデジモンカード1枚をコストを支払わずに登場できる。次の相手のターン終了時、そのデジモンを手札に戻す。",
                "【攻擊時】從我方手牌中，1張有記載「安哥拉獸」的數碼寶貝卡不需耗費消耗值即可登場。在下一個對方回合結束時，將該數碼寶貝放回手牌。",
                "【攻击时】可以从我方的手牌中，不支付费用登场1张记述有“安哥拉兽”的数码宝贝卡牌。当下个对方的回合结束时，将该数码宝贝放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| attack_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static FILLER: CardDef = CardDef {
        number: "T-GHOST-FILLER",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-GHOST-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Blue,
            Color::Red,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(8),
        traits: &[TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static GAMMA: CardDef = CardDef {
        number: "T-GHOST-GAMMA",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static JELLY: CardDef = CardDef {
        number: "T-GHOST-JELLY",
        name: "ジェリーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ANGO: CardDef = CardDef {
        number: "T-GHOST-ANGO",
        name: "アンゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static GIN: CardDef = CardDef {
        number: "T-GHOST-GIN",
        name: "ギンリュウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-GHOST-TAMER",
        name: "東御手洗清司郎",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HIRO: CardDef = CardDef {
        number: "T-GHOST-HIRO",
        name: "天ノ河宙",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-GHOST-BLOCKER",
        name: "Blocker",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(30000),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static LOCKED: CardDef = CardDef {
        number: "T-GHOST-LOCKED",
        name: "Cannot suspend",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Suspend)],
            },
        }],
        ..CardDef::EMPTY
    };
    static KILL: CardDef = CardDef {
        number: "T-GHOST-KILL",
        name: "Delete level four",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(
                    Simultaneous::Delete {
                        targets: ctx.all_digimons(Filter::any_digimon().min_level(4).max_level(4)),
                    }
                    .into_ops(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILLER, &HOST, &GAMMA, &JELLY, &ANGO, &GIN, &TAMER, &HIRO, &BLOCKER, &LOCKED,
            &KILL,
        ])
    }
    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.ensure_next_iid(100);
        for player in &mut game.players {
            player.deck = vec![FILLER.number.into(); 20];
            player.security = vec![FILLER.number.into(); 5];
        }
        game
    }
    fn act(engine: &mut Engine<'_>, registry: &Registry, action: Action) -> StepResult {
        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action),
            "Illegal fixture action: {action:?}"
        );
        engine.act(action)
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) -> StepResult {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                return step;
            }
            let decision = engine.decision().unwrap();

            let answer = if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                let raw = match decision.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(accept),
                    DecisionKind::ChooseDigimon {
                        options,
                        min,
                        max,
                        allow_none,
                    } => Answer::Iids(
                        options
                            .iter()
                            .take(if accept {
                                usize::from((*min).max(1).min(*max))
                            } else if *allow_none {
                                0
                            } else {
                                usize::from(*min)
                            })
                            .copied()
                            .collect(),
                    ),
                    DecisionKind::ChooseCards {
                        options,
                        min,
                        max,
                        allow_none,
                        ..
                    } => Answer::Indices(
                        (0..if accept {
                            usize::from(*max).min(options.len())
                        } else if *allow_none {
                            0
                        } else {
                            usize::from(*min)
                        })
                            .collect(),
                    ),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(
                        constraints
                            .complete_order(selected, &[])
                            .expect("legal reveal order"),
                    ),
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    other => panic!("Unexpected decision: {other:?}"),
                };
                decision.kind.selected_answer(raw)
            };
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            *engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
            step = engine.resume(answer);
        }
        panic!("Decision loop did not finish")
    }
    #[test]
    fn blast_counter_is_free_and_can_be_declined() {
        let registry = registry();
        for accept in [true, false] {
            let mut g = game();
            g.turn = 1;
            g.memory = -3;
            g.players[0]
                .battle
                .push(Instance::new(1, vec![HOST.number.into()]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[1]
                .battle
                .push(Instance::new(2, vec![HOST.number.into()]));
            let mut engine = Engine::new(g, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Player,
                },
            );
            assert_eq!(
                finish(&mut engine, &registry, step, accept),
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[0].battle[0]
                    .stack()
                    .last()
                    .map(String::as_str),
                Some(if accept { CARD.number } else { HOST.number })
            );
        }
    }
    #[test]
    fn leaving_battle_applies_ace_overflow() {
        let registry = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        g.players[1].security = vec![HOST.number.into()];
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        assert_eq!(
            finish(&mut engine, &registry, step, false),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].battle.is_empty());
        assert_eq!(engine.committed().memory, 1);
    }
    #[test]
    fn play_gains_memory_on_empty_board_but_not_against_unsuspendable_target() {
        let registry = registry();
        for locked in [false, true] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            if locked {
                g.players[1]
                    .battle
                    .push(Instance::new(2, vec![LOCKED.number.into()]));
            }
            let mut engine = Engine::new(g, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
            assert_eq!(engine.committed().memory, if locked { 4 } else { 6 });
        }
    }
    #[test]
    fn attack_play_returns_the_actual_arrival_at_opponents_next_end() {
        let registry = registry();
        for accept in [true, false] {
            let mut g = game();
            g.players[0]
                .battle
                .push(Instance::new(1, vec![CARD.number.into()]));
            g.players[0].hand = vec![ANGO.number.into()];
            let mut engine = Engine::new(g, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            assert_eq!(
                finish(&mut engine, &registry, step, accept),
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[0].battle.len(),
                if accept { 2 } else { 1 }
            );
            let step = act(&mut engine, &registry, Action::Pass);
            assert_eq!(
                finish(&mut engine, &registry, step, false),
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[0].battle.len(),
                if accept { 2 } else { 1 }
            );
            let step = act(&mut engine, &registry, Action::Pass);
            assert_eq!(
                finish(&mut engine, &registry, step, false),
                StepResult::Idle
            );
            assert_eq!(engine.committed().players[0].battle.len(), 1);
            assert!(
                engine.committed().players[0]
                    .hand
                    .iter()
                    .any(|card| card == ANGO.number)
            );
        }
    }
    #[test]
    fn suspension_can_choose_a_rested_target_and_leave_the_active_opponent_untouched() {
        let registry = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![
            Instance::new(10, vec![FILLER.number.into()]).with_suspended(true),
            Instance::new(11, vec![FILLER.number.into()]),
        ];
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        assert_eq!(
            step,
            StepResult::AwaitDecision,
            "both orientations must remain selectable"
        );
        let decision = engine.decision().unwrap();
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("Expected the suspension target selection");
        };
        assert!(
            options.contains(&10),
            "an already rested opponent is still eligible"
        );
        assert!(
            options.contains(&11),
            "the active opponent is also eligible"
        );
        let answer = decision.kind.selected_answer(Answer::Iids(vec![10]));
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        let step = engine.resume(answer);
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let g = engine.committed();
        assert!(
            g.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert!(
            !g.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
        assert_eq!(
            g.memory, 4,
            "the remaining active opponent prevents the memory benefit"
        );
    }
}
