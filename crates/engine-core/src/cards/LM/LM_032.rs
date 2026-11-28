//! LM-032 Purple Scramble（ヴァイオレット・スクランブル） — Option / purple / use cost 2.
//! Level / DP / digivolution / traits: none.
//! Effect (JP): 【メイン】紫の自分のデジモン1体を手札の紫のデジモンカードに支払う進化コスト-3で進化できる。その後、このカードをバトルエリアに置く。【自分のターン開始時】相手のデジモンがいるなら、≪ディレイ≫。・自分のトラッシュから、紫のデジモンカード1枚をデッキの上に戻す。その後、自分のデジモンがいないなら、自分のトラッシュから、紫のDP2000以下のデジモンカード1枚をコストを支払わずに登場できる。
//! Inherited: none.
//! Security (JP): 【セキュリティ】自分のトラッシュから、紫のDP2000以下のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_032::*;

fn evolution_cards(ctx: &Ctx, target: &Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        target,
        CardZone::Hand,
        &crate::effect_evolution::catalog::lm_032::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && d.has_color(Color::Purple),
    )
}

fn evolution(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    let targets = ctx
        .all_digimons(Filter::your_digimon().color(Color::Purple))
        .into_iter()
        .filter(|iid| !evolution_cards(ctx, iid).is_empty())
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 0, 1, &EVOLVE_TARGET)?
        .into_iter()
        .next()
    else {
        return Ok(None);
    };
    let indexes = evolution_cards(ctx, &target);
    let cards = indexes
        .iter()
        .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
        .collect();
    let Some(pick) = ctx
        .pick_from_cards_prompt(cards, 1, 1, &EVOLVE_CARD)?
        .first()
        .copied()
    else {
        return Ok(None);
    };
    let Some(hand_index) = indexes.get(pick).copied() else {
        return Ok(None);
    };
    Ok(Some(Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target,
        hand_index,
        payment: Payment::PrintedCost { discount: 3 },
        requirements: crate::effect_evolution::catalog::lm_032::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }))
}

fn main_effect(ctx: &Ctx) -> RunResult {
    Ok(match evolution(ctx)? {
        Some(op) => Outcome::then_sequence(vec![op], |_, _| {
            Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
        }),
        None => Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]),
    })
}

fn small_digimon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card() && d.has_color(Color::Purple) && d.printed_dp().at_most(2000)
}

fn play_if_empty(ctx: &Ctx) -> RunResult {
    if !ctx.all_digimons(Filter::your_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_step(ctx, &[Zone::Trash], small_digimon)
}

fn delay_effect(ctx: &Ctx) -> RunResult {
    let candidates: Vec<_> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, card)| {
            ctx.registry
                .get(card)
                .is_some_and(|d| d.is_digimon_card() && d.has_color(Color::Purple))
        })
        .map(|(index, card)| (index, card.clone()))
        .collect();
    let cards = candidates.iter().map(|(_, card)| card.clone()).collect();
    let selected = ctx.pick_from_cards_prompt(cards, 1, 1, &RETURN_PICK)?;
    let Some(index) = selected
        .first()
        .and_then(|pick| candidates.get(*pick))
        .map(|(index, _)| *index)
    else {
        return play_if_empty(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Simultaneous(Simultaneous::ReturnTrashToDeck {
            order: PlacementOrder::Choose,
            selections: vec![(ctx.controller, vec![index])],
            bottom: false,
        })],
        |ctx, _| play_if_empty(ctx),
    ))
}

fn security_effect(ctx: &Ctx) -> RunResult {
    Ok(
        match pick_free_play_from_zones_step(ctx, &[Zone::Trash], small_digimon)? {
            Some(op) => Outcome::then_sequence(vec![op], |_, _| {
                Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
            }),
            None => Outcome::Sequence(vec![Op::ReturnThisSecurityCard]),
        },
    )
}

const DELAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY_GATE),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| delay_effect(ctx)),
});

pub static CARD: CardDef = CardDef {
    number: "LM-032",
    name: "ヴァイオレット・スクランブル",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your purple Digimon may digivolve into a purple Digimon card in the hand with the digivolution cost reduced by 3. Then, place this card in the battle area.",
                "【メイン】紫の自分のデジモン1体を手札の紫のデジモンカードに支払う進化コスト-3で進化できる。その後、このカードをバトルエリアに置く。",
                "【主要】我方1隻紫色數碼寶貝可以耗費進化消耗值-3進化成手牌中紫色數碼寶貝卡。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以将我方1只紫色数码宝贝以需支付的进化费用-3进化成手牌中的紫色数码宝贝卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If your opponent has a Digimon, ＜Delay＞.・Return 1 purple Digimon card from your trash to the top of the deck. Then, if you don't have a Digimon, you may play 1 purple Digimon card with 2000 DP or less from your trash without paying the cost.",
                "【自分のターン開始時】相手のデジモンがいるなら、≪ディレイ≫。・自分のトラッシュから、紫のデジモンカード1枚をデッキの上に戻す。その後、自分のデジモンがいないなら、自分のトラッシュから、紫のDP2000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合開始時】若場上存在對方的數碼寶貝，《延遲》。・從我方廢卡區中，將1張紫色數碼寶貝卡放回卡組上面。之後，若場上不存在我方的數碼寶貝，從我方廢卡區中，1張紫色DP值2000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合开始时】若对方的场上存在数码宝贝，则《延迟》。\n·从我方的废弃区中，将1张紫色数码宝贝卡牌放回到卡组最上方。此后，若我方场上不存在数码宝贝，则可以从我方的废弃区中，不支付费用登场1张DP不高于2000的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 purple Digimon card with 2000 DP or less from your trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分のトラッシュから、紫のDP2000以下のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方廢卡區中，1張紫色DP值2000以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张DP不高于2000的紫色数码宝贝卡牌。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::staged(
            When::StartOf(Phase::Unsuspend),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    !ctx.all_digimons(Filter::opponent_digimon()).is_empty()
                })),
                stages: &DELAY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALT: CardDef = CardDef {
        number: "T-ALT",
        name: "Alternate",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WHITE: CardDef = CardDef {
        number: "T-WHITE",
        name: "White",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-OPTION",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static INVALID: CardDef = CardDef {
        number: "T-INVALID",
        name: "Invalid",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static MISSING_DP: CardDef = CardDef {
        number: "T-NO-DP",
        name: "Missing DP",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAME_NAME: CardDef = CardDef {
        number: "T-SAME-NAME",
        name: CARD.name,
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &SOURCE,
            &ALT,
            &WHITE,
            &TAMER,
            &OPTION,
            &TARGET,
            &INVALID,
            &MISSING_DP,
            &SAME_NAME,
        ])
    }
    fn instance(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.into()])
    }
    fn base() -> Game {
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 8;
        game.next_iid = 100;
        game.players[0].deck = vec!["T-WHITE".into(); 6];
        game.players[1].deck = vec!["T-WHITE".into(); 6];
        game
    }
    fn present(game: &Game, card: &str) -> bool {
        game.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|top| top == card))
    }
    fn usable(game: &Game, registry: &Registry) -> bool {
        legal_actions(game, registry)
            .unwrap()
            .contains(&Action::UseOption {
                player: 0,
                hand_idx: 0,
            })
    }
    fn drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut result: StepResult,
        accept: bool,
        preferred: &str,
    ) -> Vec<Vec<String>> {
        let mut offered = Vec::new();
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap().clone();
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(if !accept && *min == 0 {
                        vec![]
                    } else {
                        options.iter().take(1).copied().collect()
                    })
                }
                DecisionKind::ChooseCards { options, min, .. } => {
                    offered.push(options.clone());
                    Answer::Indices(if !accept && *min == 0 {
                        vec![]
                    } else {
                        vec![options.iter().position(|c| c == preferred).unwrap_or(0)]
                    })
                }
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => {
                    let reversed: Vec<_> = selected.iter().copied().rev().collect();
                    Answer::Indices(constraints.complete_order(selected, &reversed).unwrap())
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(accept),
                other => panic!("Unexpected decision: {other:?}"),
            };
            let snapshot =
                serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap();
            let restored = Engine::restore(snapshot, registry);
            assert_eq!(restored.decision(), engine.decision());
            *engine = restored;
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        offered
    }

    #[test]
    fn main_evolves_same_color_for_three_less_then_places() {
        let registry = registry();
        let mut game = base();
        game.players[0].battle.push(instance(1, "T-SOURCE"));
        game.players[0].battle.push(instance(2, "T-WHITE"));
        game.players[0].battle.push(instance(3, "T-TAMER"));
        game.players[0].hand = vec![
            CARD.number.into(),
            "T-TARGET".into(),
            "T-INVALID".into(),
            "T-WHITE".into(),
        ];
        assert!(usable(&game, &registry));
        let mut engine = Engine::new(game, &registry);
        let result = engine.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert!(matches!(engine.decision().map(|d| d.kind.selection_kind()),
            Some(DecisionKind::ChooseDigimon { options, .. }) if options == &vec![1]));
        let offers = drive(&mut engine, &registry, result, true, "T-TARGET");
        assert!(
            offers
                .iter()
                .all(|cards| cards == &vec!["T-TARGET".to_string()])
        );
        let evolved = engine.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap();
        assert_eq!(evolved.stack(), vec!["T-SOURCE", "T-TARGET"]);
        assert!(present(engine.committed(), CARD.number));
        assert_eq!(engine.committed().memory, 5);
    }
    #[test]
    fn main_decline_or_no_legal_evolution_still_places() {
        let registry = registry();
        for (accept, source, card) in [
            (false, "T-SOURCE", "T-TARGET"),
            (true, "T-SOURCE", "T-INVALID"),
            (true, "T-TAMER", "T-TARGET"),
        ] {
            let mut game = base();
            game.players[0].battle.push(instance(1, source));
            game.players[0].hand = vec![CARD.number.into(), card.into()];
            let mut engine = Engine::new(game, &registry);
            let result = engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            drive(&mut engine, &registry, result, accept, "");
            assert!(present(engine.committed(), CARD.number));
            assert!(present(engine.committed(), source));
            assert_eq!(engine.committed().memory, 6);
        }
    }
    #[test]
    fn delay_returns_mandatory_card_before_optional_play_and_draw() {
        let registry = registry();
        let mut game = base();
        game.turn = 1;
        game.memory = -8;
        game.players[0]
            .battle
            .push(instance(1, CARD.number).with_effect_placement());
        game.players[1].battle.push(instance(2, "T-WHITE"));
        game.players[0].trash = vec![
            "T-INVALID".into(),
            "T-SOURCE".into(),
            "T-NO-DP".into(),
            "T-WHITE".into(),
        ];
        let mut engine = Engine::new(game, &registry);
        let result = engine.act(Action::Pass);
        let offers = drive(&mut engine, &registry, result, true, "T-INVALID");
        assert!(offers.iter().any(|cards| cards
            == &vec![
                "T-INVALID".to_string(),
                "T-SOURCE".to_string(),
                "T-NO-DP".to_string()
            ]));
        assert!(
            offers
                .iter()
                .any(|cards| cards == &vec!["T-SOURCE".to_string()])
        );
        assert!(present(engine.committed(), "T-SOURCE"));
        assert!(!present(engine.committed(), CARD.number));
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card == "T-INVALID"),
            "the returned card is drawn this turn"
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == "T-NO-DP")
        );
    }
    #[test]
    fn delay_single_small_card_must_return_instead_of_playing() {
        let registry = registry();
        let mut game = base();
        game.turn = 1;
        game.memory = -8;
        game.players[0]
            .battle
            .push(instance(1, CARD.number).with_effect_placement());
        game.players[1].battle.push(instance(2, "T-WHITE"));
        game.players[0].trash = vec!["T-SOURCE".into()];
        let mut engine = Engine::new(game, &registry);
        let result = engine.act(Action::Pass);
        drive(&mut engine, &registry, result, true, "T-SOURCE");
        assert!(!present(engine.committed(), "T-SOURCE"));
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card == "T-SOURCE")
        );
    }
    #[test]
    fn delay_eligibility_decline_empty_trash_and_own_digimon() {
        let registry = registry();
        for (opponent, own, accept, trash) in [
            (false, false, true, true),
            (true, false, false, true),
            (true, false, true, false),
            (true, true, true, true),
        ] {
            let mut game = base();
            game.turn = 1;
            game.memory = -8;
            game.players[0]
                .battle
                .push(instance(1, CARD.number).with_effect_placement());
            if opponent {
                game.players[1].battle.push(instance(2, "T-WHITE"));
            }
            if own {
                game.players[0].battle.push(instance(3, "T-WHITE"));
            }
            if trash {
                game.players[0].trash = vec!["T-INVALID".into(), "T-SOURCE".into()];
            }
            let mut engine = Engine::new(game, &registry);
            let result = engine.act(Action::Pass);
            drive(&mut engine, &registry, result, accept, "T-INVALID");
            assert_eq!(
                present(engine.committed(), CARD.number),
                !(opponent && accept)
            );
            assert!(!present(engine.committed(), "T-SOURCE"));
            if own {
                assert!(
                    engine.committed().players[0]
                        .trash
                        .iter()
                        .any(|card| card == "T-SOURCE")
                );
            }
        }
    }
    #[test]
    fn security_optional_play_obeys_dp_and_color_then_always_adds_self() {
        let registry = registry();
        for accept in [false, true] {
            let mut game = base();
            game.turn = 1;
            game.memory = -8;
            game.players[1].battle.push(instance(1, "T-WHITE"));
            game.players[0].security = vec![CARD.number.into()];
            game.players[0].trash = vec![
                "T-NO-DP".into(),
                "T-WHITE".into(),
                "T-INVALID".into(),
                "T-SOURCE".into(),
            ];
            let mut engine = Engine::new(game, &registry);
            let action = Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            };
            assert!(
                legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&action)
            );
            let result = engine.act(action);
            let offers = drive(&mut engine, &registry, result, accept, "T-SOURCE");
            assert!(
                offers
                    .iter()
                    .all(|cards| cards == &vec!["T-SOURCE".to_string()])
            );
            assert_eq!(present(engine.committed(), "T-SOURCE"), accept);
            assert!(
                engine.committed().players[0]
                    .hand
                    .iter()
                    .any(|card| card == CARD.number)
            );
            assert!(
                !engine.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card == CARD.number)
            );
        }
    }
    #[test]
    fn security_with_no_eligible_trash_card_still_adds_self() {
        let registry = registry();
        let mut game = base();
        game.turn = 1;
        game.memory = -8;
        game.players[1].battle.push(instance(1, "T-WHITE"));
        game.players[0].security = vec![CARD.number.into()];
        game.players[0].trash = vec!["T-NO-DP".into(), "T-WHITE".into(), "T-INVALID".into()];
        let mut engine = Engine::new(game, &registry);
        let action = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&action)
        );
        let result = engine.act(action);
        assert!(drive(&mut engine, &registry, result, true, "").is_empty());
        assert_eq!(engine.committed().players[0].hand, vec![CARD.number]);
        assert!(engine.committed().players[0].battle.is_empty());
    }
}
