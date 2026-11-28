//! LM-017 Regulusmon ACE（レグルスモンACE） — Digimon, purple, Lv.5, DP 10000, play 5.
//! Ultimate / Virus / 邪竜型.
//! Digivolve: purple Lv.4: Cost 4.
//! Effect: [特殊進化] 〔進化〕名称に「ガンマモン」を含むLv.4:コスト3
//! ［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【登場時】【進化時】自分の手札を1枚破棄する。その後、自分のトラッシュから、「ガンマモン」の記述があるカード1枚をこのデジモンの進化元の下に置ける。【お互いのターン】［ターンに1回］このデジモンの進化元が効果で増えたとき、Lv.4以下のデジモン1体を消滅させることで、自分のトラッシュから、Lv.4以下のデジモンカード1枚をコストを支払わずに登場できる。
//! [特別ルール] ≪オーバーフロー《-3》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-3）
//! Inherited: none
//! Security: none

use crate::card_query::catalog::lm_017 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_017::*;

fn blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-017");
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
fn place_under(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let pool: Vec<_> = ctx
        .game
        .trash(ctx.controller)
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
        vec![CardZone::Trash; pool.len()],
        0,
        1,
        &PLACE,
    )?;
    let Some(index) = picks.first().and_then(|&i| pool.get(i)).map(|(i, _)| *i) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Selected,
        player: ctx.controller,
        host,
        indices: vec![index],
        below_top: false,
    }]))
}
fn trash_then_place(ctx: &Ctx) -> RunResult {
    let indices = ctx.pick_cards_prompt(ctx.controller, CardZone::Hand, 1, 1, &TRASH)?;
    if indices.is_empty() {
        return place_under(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: ctx.controller,
            indices,
        }],
        |ctx, _| place_under(ctx),
    ))
}
static ADDED: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: true,
        read: None,
        candidates: |ctx| ctx.all_digimons(Filter::any_digimon().max_level(4)),
        prompt: &DELETE,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        play_one_card_from_zones_step(ctx, &[Zone::Trash], |d| {
            d.is_digimon_card() && d.printed_level().at_most(4)
        })
    }),
});

pub static CARD: CardDef = CardDef {
    number: "LM-017",
    name: "レグルスモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::EVIL_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            name: Some("ガンマモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    also_named: &["レグルスモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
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
                "[On Play] [When Digivolving] Trash 1 card in your hand. Then, you may place 1 card with [Gammamon] in its text from your trash as this Digimon's bottom digivolution card.",
                "【登場時】【進化時】自分の手札を1枚破棄する。その後、自分のトラッシュから、「ガンマモン」の記述があるカード1枚をこのデジモンの進化元の下に置ける。",
                "【登場時】【進化時】廢除我方手牌1張。之後，從我方廢卡區中，可將1張有記載「伽馬獸」的卡片放置在此數碼寶貝的進化元下面。",
                "【登场时】【进化时】丢弃我方的1张手牌。此后，可以从我方的废弃区中，将1张记述有“伽马兽”的卡牌置于此数码宝贝的进化源最下方。",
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
                "[All Turns] [Once Per Turn] When an effect adds digivolution cards to this Digimon, by deleting 1 level 4 or lower Digimon, you may play 1 level 4 or lower Digimon card from your trash without paying the cost.",
                "【お互いのターン】［ターンに1回］このデジモンの進化元が効果で増えたとき、Lv.4以下のデジモン1体を消滅させることで、自分のトラッシュから、Lv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶的進化元因效果而增加時，消滅1隻Lv.4以下的數碼寶貝，並從我方廢卡區中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，可消灭1只等级不高于Lv.4的数码宝贝，并可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌。",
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
                run: |ctx| trash_then_place(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_then_place(ctx),
            },
        ),
        Effect::staged(
            When::WhenUnderPlaced,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &ADDED,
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
                .push(Instance::new(1, vec![GAMMA.number.into()]));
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
                Some(if accept { CARD.number } else { GAMMA.number })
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
        assert_eq!(engine.committed().memory, 2);
    }
    #[test]
    fn placing_the_just_discarded_card_pays_deletion_then_plays_the_actual_trash() {
        let registry = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into(), GAMMA.number.into()];
        g.players[0]
            .battle
            .push(Instance::new(2, vec![GAMMA.number.into()]));
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let g = engine.committed();
        assert!(!g.players[0].battle.iter().any(|i| i.iid == 2));
        assert_eq!(g.players[0].battle.len(), 2);
        let me = g.players[0]
            .battle
            .iter()
            .find(|i| i.stack().last().map(String::as_str) == Some(CARD.number))
            .unwrap();
        assert_eq!(
            me.stack(),
            vec![GAMMA.number.to_string(), CARD.number.to_string()]
        );
        assert!(
            g.players[0]
                .battle
                .iter()
                .any(|i| i.stack().last().map(String::as_str) == Some(GAMMA.number))
        );
        assert!(g.players[0].trash.is_empty());
    }
    #[test]
    fn declining_placement_keeps_mandatory_discard_and_does_not_delete() {
        let registry = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into(), GAMMA.number.into()];
        g.players[0]
            .battle
            .push(Instance::new(2, vec![GAMMA.number.into()]));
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
        let g = engine.committed();
        assert!(g.players[0].battle.iter().any(|i| i.iid == 2));
        assert_eq!(g.players[0].trash, vec![GAMMA.number.to_string()]);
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
    fn a_prevented_cost_deletion_does_not_play_from_trash() {
        let registry = Registry::new(vec![&CARD, &FILLER, &GAMMA, &WARD]);
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into(), GAMMA.number.into()];
        g.players[0].trash = vec![FILLER.number.into()];
        g.players[0]
            .battle
            .push(Instance::new(2, vec![WARD.number.into()]));
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let g = engine.committed();
        assert_eq!(g.players[0].battle.len(), 2);
        assert!(g.players[0].battle.iter().any(|i| i.iid == 2));
        assert_eq!(g.players[0].trash, vec![FILLER.number.to_string()]);
    }
}
