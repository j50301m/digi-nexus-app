//! LM-054 Treadmill Training（トレッドミル・トレーニング） — Option / yellow · black / use cost 2.
//! Level / DP / digivolution / traits: none.
//! Effect (JP): バトルエリアに自分の「トレッドミル・トレーニング」がない間、このカードは色条件を無視できる。【メイン】自分のデッキの上から2枚オープンする。その中の黄/黒のカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。【メイン】≪ディレイ≫・自分のデジモン1体を手札の黄/黒のデジモンカードに支払う進化コスト-2で進化できる。
//! Inherited: none.
//! Security (JP): 【セキュリティ】自分のデッキの上から2枚オープンする。その中の黄/黒のカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_054::*;

fn color_waiver(ctx: &PersistentCtx) -> bool {
    !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&crate::card_query::catalog::lm_054::SAME_NAME)
    })
}

fn reveal_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        2,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |d| d.has_color(Color::Yellow) || d.has_color(Color::Black),
                &REVEAL_PICK,
            )?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

fn evolution_cards(ctx: &Ctx, target: &Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        target,
        CardZone::Hand,
        &crate::effect_evolution::catalog::lm_054::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && (d.has_color(Color::Yellow) || d.has_color(Color::Black)),
    )
}

fn evolution(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    let targets = ctx
        .all_digimons(Filter::your_digimon())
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
        payment: Payment::PrintedCost { discount: 2 },
        requirements: crate::effect_evolution::catalog::lm_054::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }))
}

const DELAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY_GATE),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(evolution(ctx)?.into_iter().collect()))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "LM-054",
    name: "トレッドミル・トレーニング",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Black],
    play_cost: CardNumber::new(2),
    color_waiver: Some(color_waiver),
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
                "[Main] Reveal the top 2 cards of your deck. Add 1 yellow or black card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から2枚オープンする。その中の黄/黒のカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開2張卡片。將其中1張黃色/黑色卡片加入手牌。其餘卡片依任意順序放回卡組下面。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的2张卡牌。将其中1张黄色/黑色的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・1 of your Digimon may digivolve into a yellow or black Digimon card in the hand with the digivolution cost reduced by 2.",
                "【メイン】≪ディレイ≫・自分のデジモン1体を手札の黄/黒のデジモンカードに支払う進化コスト-2で進化できる。",
                "【主要】《延遲》・我方1隻數碼寶貝可以耗費進化消耗值-2進化成手牌中的黃色/黑色數碼寶貝卡。",
                "【主要】《延迟》\n·可以以需支付的进化费用-2，将我方1只数码宝贝进化成手牌中的黄色/黑色数码宝贝卡牌。",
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
                "[Security] Reveal the top 2 cards of your deck. Add 1 yellow or black card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【セキュリティ】自分のデッキの上から2枚オープンする。その中の黄/黒のカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方卡組最上面翻開2張卡片。將其中1張黃色/黑色卡片加入手牌。其餘卡片依任意順序放回卡組下面。之後，將此卡片放置在戰鬥區。",
                "【安防】翻开我方卡组最上方的2张卡牌。将其中1张黄色/黑色的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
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
                run: |ctx| reveal_then_place(ctx),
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
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALT: CardDef = CardDef {
        number: "T-ALT",
        name: "Alternate",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-OPTION",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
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
        colors: &[Color::Yellow],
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
    fn main_and_security_search_include_tamers_and_options_then_place() {
        let registry = registry();
        for picked in ["T-TAMER", "T-OPTION"] {
            for security in [false, true] {
                let mut game = base();
                game.players[0].deck = vec!["T-WHITE".into(), picked.into()];
                let action = if security {
                    game.turn = 1;
                    game.memory = -8;
                    game.players[1].battle.push(instance(1, "T-WHITE"));
                    game.players[0].security = vec![CARD.number.into()];
                    Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }
                } else {
                    game.players[0].hand = vec![CARD.number.into()];
                    Action::UseOption {
                        player: 0,
                        hand_idx: 0,
                    }
                };
                let mut engine = Engine::new(game, &registry);
                assert!(
                    legal_actions(engine.committed(), &registry)
                        .unwrap()
                        .contains(&action)
                );
                let result = engine.act(action);
                drive(&mut engine, &registry, result, true, picked);
                assert_eq!(engine.committed().players[0].hand, vec![picked]);
                assert_eq!(engine.committed().players[0].deck, vec!["T-WHITE"]);
                assert!(present(engine.committed(), CARD.number));
                assert_eq!(engine.committed().memory, if security { -8 } else { 6 });
            }
        }
    }
    #[test]
    fn both_reveal_paths_place_with_no_match_and_with_empty_deck() {
        let registry = registry();
        for empty in [false, true] {
            for security in [false, true] {
                let mut game = base();
                game.players[0].deck = if empty {
                    vec![]
                } else {
                    vec!["T-WHITE".into(); 2]
                };
                let action = if security {
                    game.turn = 1;
                    game.memory = -8;
                    game.players[1].battle.push(instance(1, "T-WHITE"));
                    game.players[0].security = vec![CARD.number.into()];
                    Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }
                } else {
                    game.players[0].hand = vec![CARD.number.into()];
                    Action::UseOption {
                        player: 0,
                        hand_idx: 0,
                    }
                };
                let mut engine = Engine::new(game, &registry);
                assert!(
                    legal_actions(engine.committed(), &registry)
                        .unwrap()
                        .contains(&action)
                );
                let result = engine.act(action);
                let offers = drive(&mut engine, &registry, result, true, "");
                assert!(offers.is_empty());
                assert!(present(engine.committed(), CARD.number));
                assert!(engine.committed().players[0].hand.is_empty());
                assert_eq!(
                    engine.committed().players[0].deck.len(),
                    if empty { 0 } else { 2 }
                );
            }
        }
    }
    #[test]
    fn waiver_checks_exact_name_only_in_own_battle_area() {
        let registry = registry();
        for (owner, zone, card, allowed) in [
            (0, 0, "T-SAME-NAME", false),
            (1, 0, "T-SAME-NAME", true),
            (0, 1, "T-SAME-NAME", true),
            (0, 2, "T-SAME-NAME", true),
            (0, 3, "T-SAME-NAME", true),
            (0, 0, "T-OPTION", true),
        ] {
            let mut game = base();
            game.players[0].hand = vec![CARD.number.into()];
            match zone {
                0 => game.players[owner]
                    .battle
                    .push(instance(1, card).with_effect_placement()),
                1 => game.players[owner].breeding = vec![instance(1, card)],
                2 => game.players[owner].trash.push(card.into()),
                _ => game.players[owner]
                    .battle
                    .push(Instance::new(1, vec![card.into(), "T-WHITE".into()])),
            }
            assert_eq!(usable(&game, &registry), allowed, "{owner}/{zone}/{card}");
        }
        let mut game = base();
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0]
            .battle
            .push(instance(1, "T-SAME-NAME").with_effect_placement());
        game.players[0].battle.push(instance(2, "T-SOURCE"));
        assert!(
            !usable(&game, &registry),
            "both printed colors must be met when waiver is off"
        );
        game.players[0].battle.push(instance(3, "T-ALT"));
        assert!(usable(&game, &registry));
    }
    #[test]
    fn delay_can_evolve_any_source_color_but_respects_target_color_and_requirements() {
        let registry = registry();
        let mut game = base();
        game.players[0]
            .battle
            .push(instance(1, CARD.number).with_effect_placement());
        game.players[0].battle.push(instance(2, "T-WHITE"));
        game.players[0].hand = vec!["T-INVALID".into(), "T-WHITE".into(), "T-TARGET".into()];
        let mut engine = Engine::new(game, &registry);
        let result = engine.act(Action::ActivateMain { iid: 1 });
        let offers = drive(&mut engine, &registry, result, true, "T-TARGET");
        assert!(
            offers
                .iter()
                .all(|cards| cards == &vec!["T-TARGET".to_string()])
        );
        assert!(present(engine.committed(), "T-TARGET"));
        assert!(!present(engine.committed(), CARD.number));
        assert_eq!(engine.committed().memory, 6);
        assert_eq!(
            engine.committed().players[0].hand.len(),
            3,
            "one card evolves, then draws one"
        );
    }
    #[test]
    fn delay_decline_keeps_option_but_no_evolution_still_pays_delay() {
        let registry = registry();
        for (accept, has_target) in [(false, true), (true, false)] {
            let mut game = base();
            game.players[0]
                .battle
                .push(instance(1, CARD.number).with_effect_placement());
            game.players[0].battle.push(instance(2, "T-SOURCE"));
            game.players[0].hand = vec![if has_target { "T-TARGET" } else { "T-INVALID" }.into()];
            let mut engine = Engine::new(game, &registry);
            let result = engine.act(Action::ActivateMain { iid: 1 });
            drive(&mut engine, &registry, result, accept, "");
            assert_eq!(present(engine.committed(), CARD.number), !accept);
            assert!(present(engine.committed(), "T-SOURCE"));
            assert_eq!(engine.committed().memory, 8);
        }
    }
    #[test]
    fn accepting_delay_then_declining_evolution_still_trashes_only_the_option() {
        let registry = registry();
        let mut game = base();
        game.players[0]
            .battle
            .push(instance(1, CARD.number).with_effect_placement());
        game.players[0].battle.push(instance(2, "T-SOURCE"));
        game.players[0].hand = vec!["T-TARGET".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let result = engine.answer_choice(Answer::Bool(true));
        assert_eq!(result, StepResult::AwaitDecision);
        drive(&mut engine, &registry, result, false, "");
        assert!(!present(engine.committed(), CARD.number));
        assert!(present(engine.committed(), "T-SOURCE"));
        assert_eq!(engine.committed().players[0].hand, vec!["T-TARGET"]);
        assert_eq!(engine.committed().players[0].trash, vec![CARD.number]);
        assert_eq!(engine.committed().memory, 8);
    }
}
