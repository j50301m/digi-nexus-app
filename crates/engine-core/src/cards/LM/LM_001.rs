//! LM-001 Siriusmon ACE（シリウスモンACE） — Digimon, red, Lv.6, DP 12000, play 7.
//! Mega / Vaccine / 光竜型.
//! Digivolve: red Lv.5: Cost 4.
//! Effect: [特殊進化] 〔進化〕「ガンマモン」の記述があるLv.5:コスト4
//! ［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【登場時】【進化時】自分の手札から、「ガンマモン」の記述があるカード1枚をこのデジモンの進化元の下に置ける。その後、DP8000以下の相手のデジモン1体を消滅させる。このデジモンの進化元の色1色ごとに、このDP消滅効果の上限+1000。【お互いのターン】［ターンに1回］他のデジモンが消滅したとき、メモリー+1。
//! [特別ルール] ≪オーバーフロー《-4》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! Inherited: none
//! Security: none

use crate::card_query::catalog::lm_001 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_001::*;

fn blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-001");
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
fn delete(ctx: &Ctx) -> RunResult {
    let colors = ctx
        .self_iid
        .as_ref()
        .and_then(|iid| ctx.game.instance(iid))
        .map(|i| {
            let mut colors = Vec::new();
            for (_, d) in i.under_cards(ctx.registry) {
                for color in d.printed_colors() {
                    if !colors.contains(color) {
                        colors.push(*color);
                    }
                }
            }
            colors.len() as i32
        })
        .unwrap_or(0);
    let cap = CardNumber::new(8000_i32)
        .plus(CardNumber::new(colors).times(1000))
        .plus(ctx.dp_deletion_cap_bonus());
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}
fn place_then_delete(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return delete(ctx);
    };
    let pool: Vec<_> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::GAMMAMON.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let picks = ctx.pick_from_cards_zoned_prompt(
        pool.iter().map(|(_, c)| c.clone()).collect(),
        vec![CardZone::Hand; pool.len()],
        0,
        1,
        &PLACE,
    )?;
    match picks.first().and_then(|&i| pool.get(i)).map(|(i, _)| *i) {
        Some(hand_index) => Ok(Outcome::then_sequence(
            vec![Op::PlaceHandCardUnderAsDigivolution {
                host,
                hand_index,
                bottom: true,
            }],
            |ctx, _| delete(ctx),
        )),
        None => delete(ctx),
    }
}
fn memory(ctx: &Ctx) -> RunResult {
    Ok(
        if ctx.event.deletions().iter().any(|d| {
            ctx.self_iid.as_ref() != Some(&d.iid) && d.facts.as_ref().is_some_and(|f| f.is_digimon)
        }) {
            Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }])
        } else {
            Outcome::Nothing
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "LM-001",
    name: "シリウスモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::LIGHT_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            in_text: Some(TextToken::Gammamon),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    also_named: &["シリウスモン"],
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
                "[On Play] [When Digivolving] You may place 1 card with [Gammamon] in its text from your hand as this Digimon's bottom digivolution card. Then, delete 1 of your opponent's Digimon with 8000 DP or less. For each color in this Digimon's digivolution cards, add 1000 to this DP deletion effect's maximum.",
                "【登場時】【進化時】自分の手札から、「ガンマモン」の記述があるカード1枚をこのデジモンの進化元の下に置ける。その後、DP8000以下の相手のデジモン1体を消滅させる。このデジモンの進化元の色1色ごとに、このDP消滅効果の上限+1000。",
                "【登場時】【進化時】從我方手牌中，可將1張有記載「伽馬獸」的卡片放置在此數碼寶貝的進化元下面。之後，消滅對方1隻DP值8000以下的數碼寶貝。此數碼寶貝的進化元每有1種顏色，此DP消滅效果的上限+1000。",
                "【登场时】【进化时】可以从我方的手牌中，将1张记述有“伽马兽”的卡牌置于此数码宝贝的进化源最下方。此后，消灭对方1只DP不高于8000的数码宝贝。此数码宝贝的进化源中每有1种颜色，此DP消灭效果的上限+1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When another Digimon is deleted, gain 1 memory.",
                "【お互いのターン】［ターンに1回］他のデジモンが消滅したとき、メモリー+1。",
                "【雙方回合】［每回合1次］其他數碼寶貝消滅時，記憶體+1。",
                "【双方的回合】[每回合1次]当其它的数码宝贝被消灭时，内存值+1。",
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
                run: |ctx| place_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_then_delete(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event.deletions().iter().any(|d| {
                        ctx.self_iid.as_ref() != Some(&d.iid)
                            && d.facts.as_ref().is_some_and(|f| f.is_digimon)
                    })
                })),
                run: |ctx| memory(ctx),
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
    static BOUNDARY: CardDef = CardDef {
        number: "T-GHOST-BOUNDARY",
        name: "11000 DP",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };
    #[test]
    fn placed_colors_raise_deletion_cap_and_actual_deletion_gains_memory() {
        let mut cards = vec![&CARD, &FILLER, &GAMMA, &BOUNDARY];
        let registry = Registry::new(std::mem::take(&mut cards));
        for accept in [true, false] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into(), GAMMA.number.into()];
            g.players[1]
                .battle
                .push(Instance::new(2, vec![BOUNDARY.number.into()]));
            let mut engine = Engine::new(g, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            assert_eq!(
                finish(&mut engine, &registry, step, accept),
                StepResult::Idle
            );
            let g = engine.committed();
            assert_eq!(g.players[1].battle.is_empty(), accept);
            assert_eq!(g.memory, if accept { 4 } else { 3 });
            assert_eq!(
                g.players[0].battle[0].stack().len(),
                if accept { 2 } else { 1 }
            );
        }
    }
    #[test]
    fn memory_box_counts_a_simultaneous_deletion_batch_once() {
        let registry = registry();
        let mut g = game();
        g.memory = 4;
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![GAMMA.number.into()]),
            Instance::new(3, vec![GAMMA.number.into()]),
        ];
        g.players[0].hand = vec![KILL.number.into()];
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert_eq!(engine.committed().memory, 5);
    }
    static WARD: CardDef = CardDef {
        number: "T-GHOST-WARD",
        name: "Prevented deletion",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::WouldBeDeleted,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Event::WouldBeDeleted { iid, .. } = &ctx.event else {
                        return Ok(Outcome::Nothing);
                    };
                    if ctx.self_iid.as_ref() != Some(iid) {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(Outcome::replace(Replace::PreventLeave))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn prevented_deletion_does_not_trigger_memory() {
        let registry = Registry::new(vec![&CARD, &FILLER, &WARD]);
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1]
            .battle
            .push(Instance::new(2, vec![WARD.number.into()]));
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert_eq!(engine.committed().memory, 3);
        assert_eq!(engine.committed().players[1].battle.len(), 1);
    }
    #[test]
    fn paid_digivolution_places_under_then_uses_the_post_placement_deletion_limit() {
        let registry = Registry::new(vec![
            &CARD,
            &FILLER,
            &GAMMA,
            &BOUNDARY,
            &crate::cards::card_st1_09::CARD,
        ]);
        for place in [true, false] {
            let mut g = game();
            g.players[0]
                .battle
                .push(Instance::new(1, vec!["ST1-09".into()]));
            g.players[0].hand = vec![CARD.number.into(), GAMMA.number.into()];
            g.players[1]
                .battle
                .push(Instance::new(2, vec![BOUNDARY.number.into()]));
            let mut engine = Engine::new(g, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            assert_eq!(
                finish(&mut engine, &registry, step, place),
                StepResult::Idle
            );
            let g = engine.committed();
            assert_eq!(
                g.memory,
                if place { 7 } else { 6 },
                "pay four, then gain one only for an actual deletion"
            );
            assert_eq!(g.players[0].deck.len(), 19, "normal evolution draws one");
            assert_eq!(g.players[0].battle.len(), 1);
            let cards = g.players[0].battle[0].stack();
            let stack: Vec<_> = cards.iter().map(String::as_str).collect();
            assert_eq!(
                stack,
                if place {
                    vec![GAMMA.number, "ST1-09", CARD.number]
                } else {
                    vec!["ST1-09", CARD.number]
                }
            );
            assert_eq!(g.players[0].hand.iter().any(|c| c == GAMMA.number), !place);
            assert_eq!(
                g.players[1].battle.is_empty(),
                place,
                "three distinct under-colors raise 9000 to 11000"
            );
            assert_eq!(
                g.players[1].trash.iter().any(|c| c == BOUNDARY.number),
                place
            );
        }
    }
}
