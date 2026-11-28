//! LM-005 Amphimon ACE（アンフィモンACE） — Digimon, blue, Lv.6, DP 11000, play 6.
//! Mega / Data / サイボーグ型.
//! Digivolve: blue Lv.5: Cost 3.
//! Effect: ［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【登場時】【進化時】自分の手札の青のカードを4枚まで破棄できる。破棄した1枚ごとに、相手のデジモン/テイマーの下から選んで1枚破棄する。その後、下にカードが無い相手のデジモン/テイマー1体を手札に戻す。【アタック時】自分のトラッシュから、「ジェリーモン」の記述があるカード3枚をデッキの下に戻すことで、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。
//! [特別ルール] ≪オーバーフロー《-4》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! Inherited: none
//! Security: none

use crate::card_query::catalog::lm_005 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_005::*;

fn blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-005");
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
fn bounce_empty(ctx: &Ctx) -> RunResult {
    let targets = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| {
            i.digivolution_len() == 0
                && ctx
                    .game
                    .live_top(ctx.registry, &i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    Ok(
        match ctx
            .pick_from_iids_prompt(targets, 1, 1, &RETURN)?
            .first()
            .cloned()
        {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}
fn remove_under(ctx: &Ctx, count: usize) -> RunResult {
    let hosts: Vec<_> = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| {
            ctx.game
                .live_top(ctx.registry, &i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    let ops = trash_chosen_under_slots(ctx, &hosts, count, &UNDER)?;
    if ops.is_empty() {
        return bounce_empty(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| bounce_empty(ctx)))
}
fn trash_then_remove(ctx: &Ctx) -> RunResult {
    let indices = ctx.pick_zone_cards_prompt(
        ctx.controller,
        CardZone::Hand,
        CardFilter::any().color(Color::Blue),
        0,
        4,
        &TRASH,
    )?;
    if indices.is_empty() {
        return bounce_empty(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: ctx.controller,
            indices,
        }],
        |ctx, applied| remove_under(ctx, applied.trashed_hand_cards().count()),
    ))
}
static ATTACK: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |d| query::JELLYMON.matches(&d),
        count: CostCardCount::OptionalExact(3),
        prompt: &RECYCLE,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(match ctx.self_iid.clone() {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        })
    }),
});

pub static CARD: CardDef = CardDef {
    number: "LM-005",
    name: "アンフィモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Mega,
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    traits: &[TypeTrait::CYBORG],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    also_named: &["アンフィモン"],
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
                "[On Play] [When Digivolving] You may trash up to 4 blue cards in your hand. For each one, trash any 1 card under your opponent's Digimon or Tamers. Then, return 1 of their Digimon or Tamers without cards under it to the hand.",
                "【登場時】【進化時】自分の手札の青のカードを4枚まで破棄できる。破棄した1枚ごとに、相手のデジモン/テイマーの下から選んで1枚破棄する。その後、下にカードが無い相手のデジモン/テイマー1体を手札に戻す。",
                "【登場時】【進化時】可以廢除我方手牌中至多4張藍色卡片。每廢除1張卡片，選擇並廢除對方數碼寶貝/馴獸師下面的卡片1張。之後，將對方1隻下面沒有卡片的數碼寶貝/馴獸師放回手牌。",
                "【登场时】【进化时】可以丢弃我方手牌中的最多4张蓝色卡牌。每丢弃1张，选择对方数码宝贝/驯兽师下方的1张卡牌丢弃。此后，将对方1只下方没有卡牌的数码宝贝/驯兽师放回到其手牌中。",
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
                "[When Attacking] By returning 3 cards with [Jellymon] in their texts from your trash to the bottom of the deck, this Digimon gains ＜Security A. +1＞ for the turn.",
                "【アタック時】自分のトラッシュから、「ジェリーモン」の記述があるカード3枚をデッキの下に戻すことで、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。",
                "【攻擊時】從我方廢卡區中，將3張有記載「海蜇獸」的卡片放回卡組下面，在回合結束前，此數碼寶貝獲得《S攻擊+1》。",
                "【攻击时】可从我方的废弃区中，将3张记述有“洁莉兽”的卡牌放回到卡组最下方，直到回合结束为止，此数码宝贝获得≪安防攻击+1≫效果。",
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
                run: |ctx| trash_then_remove(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_then_remove(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ATTACK,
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
    fn trash_count_removes_under_cards_from_digimon_and_tamer_before_bounce() {
        let registry = registry();
        let mut g = game();
        g.players[0].hand = vec![
            CARD.number.into(),
            FILLER.number.into(),
            FILLER.number.into(),
        ];
        g.players[1].battle = vec![
            Instance::new(2, vec![FILLER.number.into(), HOST.number.into()]),
            Instance::new(3, vec![FILLER.number.into(), TAMER.number.into()]),
        ];
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let g = engine.committed();
        assert_eq!(g.players[0].trash.len(), 2);
        assert_eq!(g.players[1].trash.len(), 2);
        assert_eq!(g.players[1].hand, vec![HOST.number.to_string()]);
        assert_eq!(
            g.players[1].battle[0].stack(),
            vec![TAMER.number.to_string()]
        );
    }
    #[test]
    fn declining_discards_still_returns_an_empty_opponent() {
        let registry = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into(), FILLER.number.into()];
        g.players[1]
            .battle
            .push(Instance::new(2, vec![FILLER.number.into()]));
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        assert_eq!(
            finish(&mut engine, &registry, step, false),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].trash.is_empty());
        assert!(engine.committed().players[1].battle.is_empty());
    }
    #[test]
    fn attack_recycle_cost_requires_three_and_can_be_declined() {
        let registry = registry();
        for (count, accept) in [(2, true), (3, false), (3, true)] {
            let mut g = game();
            g.players[0]
                .battle
                .push(Instance::new(1, vec![CARD.number.into()]));
            g.players[0].trash = vec![JELLY.number.into(); count];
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
            let paid = count == 3 && accept;
            assert_eq!(
                engine.committed().players[1].security.len(),
                if paid { 3 } else { 4 }
            );
            assert_eq!(
                engine.committed().players[0].trash.len(),
                if paid { 0 } else { count }
            );
        }
    }
}
