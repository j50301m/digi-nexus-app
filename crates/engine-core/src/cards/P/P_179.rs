//! P-179 Justimon: Critical Arm / ジャスティモン：クリティカルアーム — digimon; black; play cost 12.
//! Level: 6; DP: 12000; Form: Mega; Attribute: Vaccine; Traits: サイボーグ型.
//! Digivolve: [{"colors": ["black"], "cost": 4, "level": 5}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] [Justimon: Blitz Arm]/[Justimon: Accel Arm]: Cost 1
//! Effect (en): [When Digivolving] By placing 1 Option card with the [Device] trait from your hand or trash into the battle area, this Digimon gets +3000 DP until your opponent's turn ends.[When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 of your Option cards in the battle area, delete 1 of your opponent's Digimon with a play cost of 9 or less.
//! Effect (ja): [特殊進化] 〔進化〕「ジャスティモン：ブリッツアーム」/「ジャスティモン：アクセルアーム」:コスト1
//! Effect (ja): 【進化時】自分の手札/トラッシュから、特徴に「デヴァイス」を持つオプションカード1枚をバトルエリアに置くことで、相手のターン終了まで、このデジモンをDP+3000。【進化時】【アタック時】[ターンに1回]バトルエリアの自分のオプションカード1枚を破棄することで、登場コスト9以下の相手のデジモン1体を消滅させる。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_179 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_179::*;

static PLACE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOptionInBattle {
        sources: CostCardSources::HandOrTrash,
        accept: |d| d.is_option_card() && query::DEVICE.matches(&d),
        prompt: &DEVICE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: 3000,
                duration: until_their_turn_end(ctx),
            }])
        }))
    }),
});
static REMOVE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashBattleOptions {
        count: 1,
        candidates: |ctx| {
            ctx.game
                .battle(ctx.controller)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid())
                        .is_some_and(|d| d.is_option_card())
                        && ctx.game.is_battle_option(ctx.registry, &i.iid())
                })
                .map(|i| i.iid())
                .collect()
        },
        prompt: &OPTION_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_play_cost(9), false, &DELETE)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    }),
});
static REMOVAL: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    stages: &REMOVE,
};

pub static CARD: CardDef = CardDef {
    number: "P-179",
    name: "ジャスティモン：クリティカルアーム",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::CYBORG],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            cost: 4,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ジャスティモン：ブリッツアーム"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ジャスティモン：アクセルアーム"),
            cost: 1,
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
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By placing 1 Option card with the [Device] trait from your hand or trash into the battle area, this Digimon gets +3000 DP until your opponent's turn ends.",
                "【進化時】自分の手札/トラッシュから、特徴に「デヴァイス」を持つオプションカード1枚をバトルエリアに置くことで、相手のターン終了まで、このデジモンをDP+3000。",
                "【進化時】從我方手牌/廢卡區中，將1張擁有「裝置」特徵的行動卡放置在戰鬥區，在對方回合結束前，此數碼寶貝的DP值+3000。",
                "【进化时】可从我方的手牌/废弃区中，将1张拥有“装置”特征的选项卡牌置于战斗区中，直到对方的回合结束为止，此数码宝贝的DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 of your Option cards in the battle area, delete 1 of your opponent's Digimon with a play cost of 9 or less.",
                "【進化時】【アタック時】[ターンに1回]バトルエリアの自分のオプションカード1枚を破棄することで、登場コスト9以下の相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】［每回合1次］廢除我方1張戰鬥區的行動卡，消滅對方1隻登場消耗值9以下的數碼寶貝。",
                "【进化时】【攻击时】[每回合1次]可丢弃我方战斗区中的1张选项卡牌，并消灭对方1只登场费用不高于9的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE,
            },
        ),
        REMOVAL.at(When::WhenDigivolving),
        REMOVAL.at(When::WhenAttacking),
    ],

    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T536-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK_DRAGON,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T536-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::THREE_MUSKETEERS,
        ],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T536-EVOLUTION",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(9),
        traits: &[
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::EARTH_DRAGON,
        ],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T536-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &EVOLUTION, &DRIVER]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec!["BT1-010".into()])];
        for p in &mut game.players {
            p.deck = vec!["BT1-010".into(); 12];
            p.security = vec![SecCard::down("BT1-010".into()); 3];
        }
        (game, registry)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                let sets = roles
                    .iter()
                    .map(|role| {
                        role.groups
                            .iter()
                            .flat_map(|group| {
                                let picks = group
                                    .eligible
                                    .iter()
                                    .filter(|i| !used.contains(*i))
                                    .take(usize::from(group.min))
                                    .copied()
                                    .collect::<Vec<_>>();
                                used.extend(picks.iter().copied());
                                picks
                            })
                            .collect()
                    })
                    .collect();
                Answer::RoleIndices(sets)
            }
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped { groups, combos, .. } => {
                Answer::Indices(if let Some(first) = combos.first() {
                    first.clone()
                } else {
                    groups
                        .iter()
                        .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                        .copied()
                        .collect()
                })
            }
            other => panic!("unexpected actual pause: {other:?}"),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..40 {
            let Some(decision) = engine.decision().cloned() else {
                return;
            };
            let a = pick(&decision.kind, decline);
            let result = answer(engine, registry, a);
            assert!(!matches!(result, StepResult::Failed(_)));
        }
        panic!("did not finish actual choices");
    }

    fn evolve<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        input(
            engine,
            registry,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        );
        finish(engine, registry, false);
    }
    #[test]
    fn real_evolution_places_device_from_trash_and_actual_option_fee_deletes() {
        let (mut g, r) = setup();
        g.players[0].trash = vec!["BT19-095".into()];
        let mut e = Engine::new(g, &r);
        evolve(&mut e, &r);
        assert_eq!(crate::effective_dp(e.game(), &r, 1), 19000);
        assert!(e.game().players[1].battle.is_empty());
        assert!(e.game().players[0].trash.iter().any(|c| c == "BT19-095"));
    }
    #[test]
    fn no_device_never_grants_dp_and_declined_fee_does_not_delete() {
        let (g, r) = setup();
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        );
        finish(&mut e, &r, true);
        assert_eq!(crate::effective_dp(e.game(), &r, 1), 12000);
        assert_eq!(e.game().players[1].battle.len(), 1);
    }
    #[test]
    fn shared_evolution_attack_box_cannot_pay_twice_in_same_turn() {
        let (mut g, r) = setup();
        g.players[0].trash = vec!["BT19-095".into()];
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["BT19-095".into()]).with_effect_placement());
        let mut e = Engine::new(g, &r);
        evolve(&mut e, &r);
        let options = e.game().players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().unwrap() == "BT19-095")
            .count();
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(&mut e, &r, true);
        assert_eq!(
            e.game().players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().unwrap() == "BT19-095")
                .count(),
            options
        );
    }
    #[test]
    fn exact_accel_arm_special_line_pays_one_without_level_five() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![Instance::new(1, vec!["BT11-073".into()])];
        let mut e = Engine::new(g, &r);
        evolve(&mut e, &r);
        assert_eq!(e.game().memory, 9);
    }
    #[test]
    fn a_real_attack_pays_an_unused_shared_option_box_and_deletes_its_target() {
        let (mut game, registry) = setup();
        game.ensure_next_iid(100);
        game.players[0].hand.clear();
        game.players[0].battle = vec![
            Instance::new(1, vec!["P-179".into()]),
            Instance::new(2, vec!["P-161".into()]).with_effect_placement(),
        ];
        game.players[1].battle = vec![
            Instance::new(10, vec!["ST1-03".into()]),
            Instance::new(11, vec!["ST1-11".into()]),
        ];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTarget::Player
                })
            ),
            StepResult::AwaitDecision
        );
        for _ in 0..8 {
            if engine.game().players[0].trash.iter().any(|c| c == "P-161") {
                break;
            }
            let decision = engine
                .decision()
                .cloned()
                .expect("the actual battle Option fee is offered");
            assert_eq!(decision.chooser, 0);
            assert_eq!(decision.prompt.source.as_deref(), Some("P-179"));
            assert_eq!(decision.prompt.timing, Some(EffectTiming::WhenAttacking));
            let response = match decision.kind.selection_kind() {
                DecisionKind::YesNo => Answer::Bool(true),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, &vec![2]);
                    Answer::Iids(vec![2])
                }
                other => panic!("unexpected actual Option fee: {other:?}"),
            };
            answer(&mut engine, &registry, response);
        }
        assert!(engine.game().players[0].trash.iter().any(|c| c == "P-161"));
        let decision = engine.decision().unwrap();
        assert_eq!(decision.chooser, 0);
        assert!(
            decision
                .prompt
                .effect_ref
                .as_ref()
                .is_some_and(|r| r.card == "P-179" && r.id == "main-2")
        );
        assert!(
            matches!(decision.kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options==&vec![10])
        );
        answer(&mut engine, &registry, Answer::Iids(vec![10]));
        finish(&mut engine, &registry, true);
        assert!(!engine.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(engine.game().players[1].battle.iter().any(|i| i.iid == 11));
        assert_eq!(engine.game().memory, 10);
    }
}
