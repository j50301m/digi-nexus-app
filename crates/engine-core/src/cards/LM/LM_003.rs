//! LM-003 TeslaJellymon（テスラジェリーモン） — Digimon, blue, Lv.4, DP 4000, play 4.
//! Champion / Data / 軟体型.
//! Digivolve: blue Lv.3: Cost 2.
//! Effect: 【アタック時】自分の手札から、青のカード1枚を破棄することで、ターン終了まで、このデジモンはバトルで消滅しない。
//! Inherited: 【アタック時】自分の手札が7枚以下なら、≪1ドロー≫。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_003::*;

static ATTACK: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| d.has_color(Color::Blue),
        count: CostCardCount::OptionalExact(1),
        auto_single: false,
        prompt: &TRASH,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(match ctx.self_iid.clone() {
            Some(iid) => Outcome::Sequence(vec![Op::GrantImmunity {
                targets: vec![iid],
                immunity: Immunity::DeletionInBattle,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        })
    }),
});
fn draw_if_small(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.hand_len(ctx.controller) <= 7 {
        Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "LM-003",
    name: "テスラジェリーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Champion,
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::MOLLUSK],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],

    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing 1 blue card in your hand, this Digimon can't be deleted in battle for the turn.",
                "【アタック時】自分の手札から、青のカード1枚を破棄することで、ターン終了まで、このデジモンはバトルで消滅しない。",
                "【攻擊時】從我方手牌中，廢除1張藍色卡片，在回合結束前，此數碼寶貝在對戰中不會消滅。",
                "【攻击时】可从我方的手牌中丢弃1张蓝色卡牌，直到回合结束为止，此数码宝贝不会因战斗而被消灭。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【アタック時】自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】若我方手牌有7張卡片以下，《1抽》。",
                "【攻击时】若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.game.hand_len(ctx.controller) <= 7
                })),
                run: |ctx| draw_if_small(ctx),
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
    fn paying_blue_protects_in_battle_and_declining_does_not() {
        let registry = registry();
        for accept in [true, false] {
            let mut g = game();
            g.players[0]
                .battle
                .push(Instance::new(1, vec![CARD.number.into()]));
            g.players[0].hand = vec![FILLER.number.into()];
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
                finish(&mut engine, &registry, step, accept),
                StepResult::Idle
            );
            assert_eq!(!engine.committed().players[0].battle.is_empty(), accept);
            assert_eq!(
                engine.committed().players[0].hand.len(),
                usize::from(!accept)
            );
        }
    }
    #[test]
    fn inherited_draw_stops_at_eight() {
        let registry = registry();
        let mut g = game();
        g.players[0].battle.push(Instance::new(
            1,
            vec![CARD.number.into(), CARD.number.into(), HOST.number.into()],
        ));
        g.players[0].hand = vec![FILLER.number.into(); 7];
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert_eq!(engine.committed().players[0].hand.len(), 8);
    }
}
