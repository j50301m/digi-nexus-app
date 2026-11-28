//! LM-009 Airdramon（エアドラモン） — Digimon, green, Lv.4, DP 4000, play 4.
//! Champion / Vaccine / 幻獣型.
//! Digivolve: green Lv.3: Cost 2.
//! Effect: 【自分のターン】「アンゴラモン」の記述があるカードが登場するときか、自分のデジモンが「アンゴラモン」の記述があるカードに進化するとき、このデジモンをレストさせることで、支払う登場/進化コスト-2。【自分のターン】このデジモンがレストしたとき、ターン終了まで、「アンゴラモン」の記述がある自分のデジモン1体は≪速攻≫を得る。
//! Inherited: none
//! Security: none

use crate::card_query::catalog::lm_009 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_009::*;

static PLAY_DISCOUNT: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBePlayed { members } = &ctx.event else {
            return false;
        };
        members.iter().any(|member| {
            ctx.registry
                .get(&member.card)
                .is_some_and(|d| query::DISCOUNT_ANGORAMON.matches(&d))
        })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DISCOUNT),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(2)),
    }),
};
static EVOLVE_DISCOUNT: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldDigivolve { into, .. } = &ctx.event else {
            return false;
        };
        ctx.registry
            .get(into)
            .is_some_and(|d| query::DISCOUNT_ANGORAMON.matches(&d))
            && ctx
                .digivolving_digimon_sources()
                .iter()
                .any(|iid| ctx.game.battle(ctx.controller).any(|i| i.iid() == *iid))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DISCOUNT),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(2)),
    }),
};
fn rush(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| ctx.self_iid.as_ref() == Some(&m.iid))
    {
        return Ok(Outcome::Nothing);
    }
    let targets = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| query::RUSH_ANGORAMON.matches_top(ctx.game, ctx.registry, iid))
        .collect();
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(targets, 1, 1, &RUSH)?
            .into_iter()
            .map(|iid| Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::Rush,
                duration: Duration::ThisTurn,
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "LM-009",
    name: "エアドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::MYTHICAL_BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],

    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When a card with [Angoramon] in its text would be played or one of your Digimon would digivolve into such a card, by suspending this Digimon, reduce the play or digivolution cost by 2.",
                "【自分のターン】「アンゴラモン」の記述があるカードが登場するときか、自分のデジモンが「アンゴラモン」の記述があるカードに進化するとき、このデジモンをレストさせることで、支払う登場/進化コスト-2。",
                "【我方回合】有記載「安哥拉獸」的卡片登場時，或我方的數碼寶貝進化成有記載「安哥拉獸」的卡片時，使此數碼寶貝休息，耗費登場/進化消耗值-2。",
                "【我方的回合】当记述有“安哥拉兽”的卡牌将要登场时，或我方数码宝贝将要进化成记述有“安哥拉兽”的卡牌时，可将此数码宝贝转换为休息状态，并使需支付的登场/进化费用-2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon becomes suspended, 1 of your Digimon with [Angoramon] in its text gains ＜Rush＞ for the turn.",
                "【自分のターン】このデジモンがレストしたとき、ターン終了まで、「アンゴラモン」の記述がある自分のデジモン1体は≪速攻≫を得る。",
                "【我方回合】此數碼寶貝休息時，在回合結束前，我方1隻有記載「安哥拉獸」的數碼寶貝獲得《速攻》。",
                "【我方的回合】当此数码宝贝转换为休息状态时，直到回合结束为止，我方1只记述有“安哥拉兽”的数码宝贝获得《速攻》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_DISCOUNT,
            },
        ),
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EVOLVE_DISCOUNT,
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| rush(ctx),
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
        step: StepResult,
        accept: bool,
    ) -> StepResult {
        finish_choosing(engine, registry, step, accept, None)
    }
    fn finish_choosing<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
        preferred_card: Option<&str>,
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
                    DecisionKind::ChooseDigimon { options, .. }
                        if accept && preferred_card.is_some() =>
                    {
                        let target = engine.game().players[0]
                            .battle
                            .iter()
                            .find(|instance| {
                                options.contains(&instance.iid)
                                    && instance.stack().last().map(String::as_str) == preferred_card
                            })
                            .expect("the requested Rush recipient is a legal candidate");
                        Answer::Iids(vec![target.iid])
                    }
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
    fn paid_play_discount_suspends_source_and_grants_rush_to_arrival() {
        let registry = registry();
        for accept in [false, true] {
            let mut g = game();
            g.players[0]
                .battle
                .push(Instance::new(1, vec![CARD.number.into()]));
            g.players[0].hand = vec![ANGO.number.into()];
            let mut engine = Engine::new(g, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            assert_eq!(
                finish_choosing(&mut engine, &registry, step, accept, Some(ANGO.number)),
                StepResult::Idle
            );
            let g = engine.committed();
            assert_eq!(g.memory, if accept { 9 } else { 7 });
            assert_eq!(g.players[0].battle[0].suspended, accept);
            let new = g.players[0]
                .battle
                .iter()
                .find(|i| i.stack().last().map(String::as_str) == Some(ANGO.number))
                .unwrap();
            assert_eq!(
                crate::has_keyword(g, &registry, new.iid, Property::Rush),
                accept
            );
            assert!(!crate::has_keyword(g, &registry, 1, Property::Rush));
            assert_eq!(
                crate::legal_actions(g, &registry)
                    .unwrap()
                    .contains(&Action::Attack {
                        attacker: new.iid,
                        target: crate::AttackTargetData::Player,
                    }),
                accept
            );
        }
    }
    #[test]
    fn self_evolution_reduces_cost_but_buried_source_cannot_grant_rush() {
        let registry = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        g.players[0].hand = vec![ANGO.number.into()];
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
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let g = engine.committed();
        assert_eq!(g.memory, 9);
        assert!(g.players[0].battle[0].suspended);
        assert!(!crate::has_keyword(g, &registry, 1, Property::Rush));
    }
    static OPPONENT_PLAY: CardDef = CardDef {
        number: "T-GHOST-OPPONENT-PLAY",
        name: "Play from opponent trash",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                    player: 1 - ctx.controller,
                    zone: Zone::Trash,
                    index: 0,
                    payment: Payment::FULL,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    #[test]
    fn the_play_clause_also_applies_to_opponent_plays_during_your_turn() {
        let registry = Registry::new(vec![&CARD, &FILLER, &ANGO, &OPPONENT_PLAY]);
        let mut g = game();
        g.memory = 3;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        g.players[0].hand = vec![OPPONENT_PLAY.number.into()];
        g.players[1].trash = vec![ANGO.number.into()];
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
        let g = engine.committed();
        assert!(g.players[0].battle[0].suspended);
        assert_eq!(
            g.players[1].battle[0].stack().last().map(String::as_str),
            Some(ANGO.number)
        );
        assert_eq!(g.memory, 4, "the opponent pays 1 after the discount");
    }
}
