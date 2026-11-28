//! LM-016 Gammamon（ガンマモン） — Digimon, purple, Lv.3, DP 1000, play 3.
//! Rookie / Virus / 角竜型.
//! Digivolve: purple Lv.2: Cost 0.
//! Effect: [特殊進化] 〔進化〕「グリモン」:コスト0
//! 【お互いのターン】［ターンに1回］他の自分のデジモンが効果で消滅したとき、このデジモンをトラッシュの「ガンマモン」の記述があるデジモンカードにコストを支払わずに進化できる。
//! Inherited: 【消滅時】自分の手札から、「天ノ河宙」1枚をコストを支払わずに登場できる。
//! Security: none

use crate::card_query::catalog::lm_016 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_016::*;

fn other_own_digimon_deleted_by_effect(ctx: &Ctx) -> bool {
    let Some(me) = ctx.self_iid.as_ref() else {
        return false;
    };
    ctx.event.deletions().iter().any(|deleted| {
        deleted.owner == ctx.controller
            && &deleted.iid != me
            && deleted.cause.is_effect()
            && deleted.facts.as_ref().is_some_and(|facts| facts.is_digimon)
    })
}

fn digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !other_own_digimon_deleted_by_effect(ctx) {
        return Ok(Outcome::Nothing);
    }
    let requirements = crate::effect_evolution::catalog::lm_016::RESPECT.mode();
    let candidates = ctx.effect_digivolve_candidates(
        &target,
        CardZone::Trash,
        &requirements,
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && query::GAMMAMON.matches(&d),
    );
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVOLVE, |ctx| {
        let cards = candidates
            .iter()
            .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
            .collect();
        let Some(index) = ctx
            .pick_from_cards_zoned_prompt(
                cards,
                vec![CardZone::Trash; candidates.len()],
                1,
                1,
                &EVOLVE,
            )?
            .first()
            .and_then(|&i| candidates.get(i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target,
            trash_index: index,
            payment: Payment::WithoutPaying,
            requirements,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|v| v.unwrap_or(Outcome::Nothing))
}
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| d.is_tamer_card() && query::HIRO.matches(&d),
        &PLAY,
    )
}

pub static CARD: CardDef = CardDef {
    number: "LM-016",
    name: "ガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::CERATOPSIAN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("グリモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],

    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an effect deletes one of your other Digimon, this Digimon may digivolve into a Digimon card with [Gammamon] in its text in your trash without paying the cost.",
                "【お互いのターン】［ターンに1回］他の自分のデジモンが効果で消滅したとき、このデジモンをトラッシュの「ガンマモン」の記述があるデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】［每回合1次］我方其他的數碼寶貝因效果而消滅時，此數碼寶貝不需耗費消耗值即可進化成廢卡區中有記載「伽馬獸」的數碼寶貝卡。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝因效果而被消灭时，可以不支付费用将此数码宝贝进化成废弃区中记述有“伽马兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Hiro Amanokawa] from your hand without paying the cost.",
                "【消滅時】自分の手札から、「天ノ河宙」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張「天之河宙」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张“天河宙”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    other_own_digimon_deleted_by_effect,
                )),
                run: |ctx| digivolve(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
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
    fn effect_deletion_evolves_from_trash_and_inherited_deletion_plays_hiro() {
        let registry = registry();
        let mut g = game();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![GAMMA.number.into()]),
        ];
        g.players[0].hand = vec![KILL.number.into(), KILL.number.into(), HIRO.number.into()];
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
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(GAMMA.number)
        );
        let step = act(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert!(
            engine.committed().players[0].battle.iter().any(|i| i
                .stack()
                .last()
                .map(String::as_str)
                == Some(HIRO.number))
        );
    }
    #[test]
    fn battle_deletion_does_not_offer_trash_evolution() {
        let registry = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![GAMMA.number.into()]).with_suspended(true),
        ];
        g.players[1]
            .battle
            .push(Instance::new(3, vec![HOST.number.into()]));
        let mut engine = Engine::new(g, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 3,
                target: crate::AttackTargetData::Digimon(2),
            },
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some(CARD.number)
        );
    }
    fn real_card_registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &FILLER,
            &crate::cards::card_st1_03::CARD,
            &crate::cards::card_st1_07::CARD,
            &crate::cards::card_st1_16::CARD,
            &crate::cards::card_bt9_065::CARD,
            &crate::cards::card_bt10_078::CARD,
            &crate::cards::card_bt17_087::CARD,
            &crate::cards::card_bt22_089::CARD,
        ])
    }

    fn choose_deleted_target<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        target: crate::Iid,
    ) -> StepResult {
        let decision = engine.decision().unwrap();
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("Expected the deletion target choice");
        };
        assert!(options.contains(&target));
        let answer = decision.kind.selected_answer(Answer::Iids(vec![target]));
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        *engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        engine.resume(answer)
    }

    fn megadramon_deletion(victim: &str, should_evolve: bool) {
        let registry = real_card_registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![victim.into()]),
        ];
        g.players[0].trash = vec!["BT10-078".into()];
        g.players[1]
            .battle
            .push(Instance::new(3, vec!["ST1-07".into()]));
        g.players[1].hand = vec!["BT9-065".into()];
        let action = Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 3,
        };
        assert!(
            crate::legal_actions(&g, &registry)
                .unwrap()
                .contains(&action)
        );
        let mut engine = Engine::new(g, &registry);
        assert_eq!(
            act(&mut engine, &registry, action),
            StepResult::AwaitDecision
        );
        let step = choose_deleted_target(&mut engine, &registry, 2);
        assert_eq!(
            step,
            if should_evolve {
                StepResult::AwaitDecision
            } else {
                StepResult::Idle
            },
            "only a deleted Digimon offers Gammamon's free evolution"
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let g = engine.committed();
        assert!(g.players[0].trash.iter().any(|card| card == victim));
        assert!(!g.players[0].battle.iter().any(|instance| instance.iid == 2));
        assert_eq!(
            g.players[0]
                .battle
                .iter()
                .find(|instance| instance.iid == 1)
                .unwrap()
                .stack()
                .last()
                .map(String::as_str),
            Some(if should_evolve {
                "BT10-078"
            } else {
                CARD.number
            })
        );
        assert_eq!(
            g.players[0].trash.iter().any(|card| card == "BT10-078"),
            !should_evolve
        );
        assert_eq!(
            g.players[1].battle[0].stack().last().map(String::as_str),
            Some("BT9-065")
        );
    }

    #[test]
    fn megadramon_deleting_mirei_does_not_trigger_gammamon() {
        megadramon_deletion("BT22-089", false);
    }

    #[test]
    fn megadramon_deleting_another_digimon_still_triggers_gammamon() {
        megadramon_deletion("ST1-03", true);
    }

    #[test]
    fn a_real_tamer_treated_as_a_digimon_qualifies_at_deletion() {
        let registry = real_card_registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        g.players[0].hand = vec!["BT17-087".into()];
        g.players[0].trash = vec!["BT10-078".into()];
        g.players[1]
            .battle
            .push(Instance::new(3, vec!["ST1-07".into()]));
        g.players[1].hand = vec!["ST1-16".into()];
        let play = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(crate::legal_actions(&g, &registry).unwrap().contains(&play));
        let mut engine = Engine::new(g, &registry);
        let step = act(&mut engine, &registry, play);
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let marcus = engine.committed().players[0]
            .battle
            .iter()
            .find(|instance| instance.stack().last().map(String::as_str) == Some("BT17-087"))
            .unwrap()
            .iid;
        assert_eq!(
            crate::effective_dp(engine.committed(), &registry, marcus),
            3000
        );
        assert!(
            crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&Action::Pass)
        );
        let step = act(&mut engine, &registry, Action::Pass);
        assert_eq!(
            finish(&mut engine, &registry, step, false),
            StepResult::Idle
        );
        let use_option = Action::UseOption {
            player: 1,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&use_option)
        );
        assert_eq!(
            act(&mut engine, &registry, use_option),
            StepResult::AwaitDecision
        );
        let step = choose_deleted_target(&mut engine, &registry, marcus);
        assert_eq!(
            step,
            StepResult::AwaitDecision,
            "the departed Tamer was also a Digimon"
        );
        assert_eq!(finish(&mut engine, &registry, step, true), StepResult::Idle);
        let g = engine.committed();
        assert!(g.players[0].trash.iter().any(|card| card == "BT17-087"));
        assert_eq!(
            g.players[0]
                .battle
                .iter()
                .find(|instance| instance.iid == 1)
                .unwrap()
                .stack()
                .last()
                .map(String::as_str),
            Some("BT10-078")
        );
    }
}
