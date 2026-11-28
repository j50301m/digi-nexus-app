//! P-096 Prism Garrett（プリズムギャレット） — Option, purple, play cost 1.
//! Effect: 特徴に「ハンター」を持つ自分のテイマーがいる間、このカードは色条件を無視して使用できる。【メイン】自分のテイマーの下かトラッシュから、≪セーブ≫の記述があるデジモンカード2枚までを≪セーブ≫の記述がある自分のデジモン1体の進化元の下に置くことで、置いた1枚ごとに、このターンの間、そのデジモンをDP+1000。
//! Inherited: none.
//! Security: 【セキュリティ】このカードを手札に加える。
//! Q4183: cards may come from multiple Tamers, or from trash and under a Tamer.

use crate::card_query::catalog::p_096 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_096::*;

fn hunter_tamer_waiver(ctx: &PersistentCtx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |card| {
        card.is_tamer() && query::HUNTER.matches(&card)
    })
}

fn recipients(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| query::SAVE_TEXT.matches_top(ctx.game, ctx.registry, iid.clone()))
        .collect()
}

static MAIN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::TrashOrTamerUnder,
        accept: |card| card.is_digimon_card() && query::SAVE_TEXT.matches(&card),
        count: CostCardCount::UpTo(2),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::Field {
            candidates: recipients,
            prompt: &HOST_PICK,
            auto_single: false,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|_, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let Some(host) = paid.placement_host(0) else {
            return Ok(Outcome::Nothing);
        };
        let count = paid.applied().placed_cards(0, host.clone()).count();
        let delta = (count.min(i32::MAX as usize) as i32).saturating_mul(1000);
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: host,
            delta,
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-096",
    name: "プリズムギャレット",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(1),
    color_waiver: Some(hunter_tamer_waiver),
    // §4-23: the printed icon reference counts even without a Save effect of its own.
    prints_save: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "While you have a Tamer with the [Hunter] trait, you may use this card without meeting its color requirements.[Main] By placing up to 2 Digimon cards with ＜Save＞ in their text from under one of your Tamers or your trash as the bottom digivolution cards of 1 of your Digimon with ＜Save＞ in its text, for each card placed, that Digimon gets +1000 DP for the turn.",
                "特徴に「ハンター」を持つ自分のテイマーがいる間、このカードは色条件を無視して使用できる。【メイン】自分のテイマーの下かトラッシュから、≪セーブ≫の記述があるデジモンカード2枚までを≪セーブ≫の記述がある自分のデジモン1体の進化元の下に置くことで、置いた1枚ごとに、このターンの間、そのデジモンをDP+1000。",
                "場上存在我方擁有「狩獵者」特徵的馴獸師時，可無視顏色條件使用此張卡片。【主要】從我方馴獸師下面或廢卡區中，將至多2張有記載《儲存》的數碼寶貝卡放置在我方1隻有記載《儲存》的數碼寶貝的進化元下面，每放置1張，在這個回合，該數碼寶貝的DP值+1000。",
                "我方场上存在拥有“猎人”特征的驯兽师期间，可以无视颜色条件使用此卡牌。\n【主要】可从我方驯兽师的下方或废弃区中，将最多2张记述有《保存》的数码宝贝卡牌置于我方1只记述有《保存》的数码宝贝进化源最下方，每放置1张，本回合中，该数码宝贝的DP+1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to the hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // These cards isolate own-side protection and non-card information; formal cards drive normal play.
    static PROTECTED_TAMER: CardDef = CardDef {
        number: "T-P096-PROTECTED-TAMER",
        name: "Protected Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Unmarked,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OtherEffectsOfType(
                    CardType::Option,
                ))],
            },
        }],
        ..CardDef::EMPTY
    };
    static PROTECTED_HOST: CardDef = CardDef {
        number: "T-P096-PROTECTED-HOST",
        name: "Protected Host",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        prints_save: true,
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Unmarked,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OtherEffectsOfType(
                    CardType::Option,
                ))],
            },
        }],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&PROTECTED_TAMER, &PROTECTED_HOST]);
        Registry::new(cards)
    }
    fn inst(iid: u32, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|card| (*card).into()).collect())
    }
    fn board() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 5;
        game.next_iid = 100;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![inst(1, &["ST1-03", "BT12-074"])];
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 10];
            player.security = vec!["ST1-03".into(); 5];
        }
        game
    }
    fn assert_restore(engine: &Engine<'_>, registry: &Registry) {
        let bytes = serde_json::to_vec(&engine.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&bytes).unwrap(), registry);
        assert_eq!(engine.decision(), restored.decision());
        if engine.decision().is_some() {
            assert_eq!(
                serde_json::to_value(engine.events()).unwrap(),
                serde_json::to_value(restored.events()).unwrap()
            );
        } else {
            assert!(restored.events().is_empty());
        }
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(
                    crate::player_view(engine.committed(), seat, registry).unwrap()
                )
                .unwrap(),
                serde_json::to_value(
                    crate::player_view(restored.committed(), seat, registry).unwrap()
                )
                .unwrap(),
            );
        }
    }
    fn answer<'a>(engine: &mut Engine<'a>, registry: &'a Registry, raw: Answer) -> StepResult {
        assert_restore(engine, registry);
        let answer = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            engine.decision().unwrap().kind.selected_answer(raw)
        };
        let bytes = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&bytes).unwrap(), registry);
        let result = engine.resume(answer.clone());
        assert_eq!(restored.resume(answer), result);
        assert_eq!(
            serde_json::to_value(engine.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(engine.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        assert_restore(engine, registry);
        result
    }
    fn use_option(engine: &mut Engine<'_>, registry: &Registry) -> StepResult {
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action)
        );
        engine.act(action)
    }
    fn complete<'a>(engine: &mut Engine<'a>, registry: &'a Registry, mut result: StepResult) {
        for _ in 0..24 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap().clone();
            let raw = match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                other => panic!("unexpected decision: {other:?}"),
            };
            result = answer(engine, registry, raw);
        }
        assert_eq!(result, StepResult::Idle);
        assert_restore(engine, registry);
    }
    fn choose<'a>(
        engine: &mut Engine<'a>,
        registry: &'a Registry,
        locations: &[(Option<u32>, Option<usize>)],
    ) -> StepResult {
        let decision = engine.decision().unwrap();
        let DecisionKind::ChooseMaterials {
            locations: offered, ..
        } = decision.kind.selection_kind()
        else {
            panic!("expected one material decision: {decision:?}")
        };
        let indices = locations
            .iter()
            .map(|&(iid, position)| {
                offered
                    .iter()
                    .position(|location| match (location, iid) {
                        (None, None) => true,
                        (Some(location), Some(iid)) => {
                            location.iid == iid && location.position == position
                        }
                        _ => false,
                    })
                    .unwrap()
            })
            .collect();
        answer(engine, registry, Answer::Indices(indices))
    }
    fn stack(engine: &Engine<'_>, iid: u32) -> Vec<String> {
        engine
            .committed()
            .players
            .iter()
            .flat_map(|p| p.battle.iter())
            .find(|i| i.iid == iid)
            .unwrap()
            .stack()
            .to_vec()
    }
    fn identity_at(engine: &Engine<'_>, iid: u32, position: usize) -> serde_json::Value {
        let game = serde_json::to_value(engine.snapshot()).unwrap();
        // Game is part of the trusted continuation, including physical cards and their lifetime.
        let committed = &game["committed"];
        let players = committed["players"].as_array().unwrap();
        let card = players
            .iter()
            .flat_map(|p| p["battle"].as_array().unwrap())
            .find(|i| i["iid"] == iid)
            .unwrap();
        card["stack"][position]["card"]["identity"]["cid"].clone()
    }

    #[test]
    fn mixed_under_payment_moves_two_different_tamer_piles_with_real_receipts() {
        let registry = registry();
        for reverse in [false, true] {
            let mut game = board();
            game.players[0].battle.extend([
                inst(2, &["BT12-075", "BT12-087"]),
                inst(3, &["BT12-076", "BT12-088"]),
            ]);
            let mut engine = Engine::new(game, &registry);
            let initial = crate::effective_dp(engine.committed(), &registry, 1);
            let mut next_turn_baseline = engine.committed().clone();
            next_turn_baseline.turn = 1;
            let next_turn_dp = crate::effective_dp(&next_turn_baseline, &registry, 1);
            assert_eq!(
                use_option(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            let picks = if reverse {
                vec![(Some(3), Some(0)), (Some(2), Some(0)), (Some(1), None)]
            } else {
                vec![(Some(2), Some(0)), (Some(3), Some(0)), (Some(1), None)]
            };
            let result = choose(&mut engine, &registry, &picks);
            complete(&mut engine, &registry, result);
            // Selected placement is top-to-bottom; stack storage is bottom-to-top.
            let expected = if reverse {
                vec!["BT12-075", "BT12-076", "ST1-03", "BT12-074"]
            } else {
                vec!["BT12-076", "BT12-075", "ST1-03", "BT12-074"]
            };
            assert_eq!(stack(&engine, 1), expected);
            assert_eq!(stack(&engine, 2), ["BT12-087"]);
            assert_eq!(stack(&engine, 3), ["BT12-088"]);
            assert_eq!(
                crate::effective_dp(engine.committed(), &registry, 1),
                initial + 2000
            );
            assert_eq!(engine.committed().memory, 4);
            assert_eq!(engine.events().iter().filter(|event| matches!(event, ClientEvent::DigivolutionAdded { host, from: Some(from), .. } if host.iid == Some(1) && [Some(2), Some(3)].contains(&from.iid))).count(), 2);
            assert!(
                !engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::Digivolved { .. }))
            );
            assert!(
                crate::legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&Action::Pass)
            );
            let result = engine.act(Action::Pass);
            complete(&mut engine, &registry, result);
            assert_eq!(engine.committed().turn, 1);
            assert_eq!(
                crate::effective_dp(engine.committed(), &registry, 1),
                next_turn_dp
            );
        }
    }

    #[test]
    fn mixed_under_payment_combines_trash_and_under_without_renumbering_physical_copies() {
        let registry = registry();
        let mut game = board();
        game.players[0].trash = vec!["BT12-075".into()];
        game.players[0]
            .battle
            .push(inst(2, &["BT12-076", "BT12-087"]));
        let mut engine = Engine::new(game, &registry);
        let initial = crate::effective_dp(engine.committed(), &registry, 1);
        let copy = identity_at(&engine, 2, 0);
        assert!(!copy.is_null());
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        let result = choose(
            &mut engine,
            &registry,
            &[(None, None), (Some(2), Some(0)), (Some(1), None)],
        );
        complete(&mut engine, &registry, result);
        assert_eq!(
            stack(&engine, 1),
            ["BT12-076", "BT12-075", "ST1-03", "BT12-074"]
        );
        assert_eq!(identity_at(&engine, 1, 0), copy);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .all(|card| card.number() != "BT12-075")
        );
        assert_eq!(
            crate::effective_dp(engine.committed(), &registry, 1),
            initial + 2000
        );
    }

    #[test]
    fn mixed_under_payment_same_tamer_indices_and_same_number_copies_stay_distinct() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(inst(2, &["BT12-075", "BT12-076", "BT12-075", "BT12-087"]));
        let mut engine = Engine::new(game, &registry);
        let initial = crate::effective_dp(engine.committed(), &registry, 1);
        let a = identity_at(&engine, 2, 0);
        let b = identity_at(&engine, 2, 2);
        assert_ne!(a, b);
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        let offered = engine.decision().unwrap().clone();
        let DecisionKind::ChooseMaterials { locations, .. } = offered.kind.selection_kind() else {
            panic!("material decision")
        };
        let index = locations
            .iter()
            .position(|l| {
                l.as_ref()
                    .is_some_and(|l| l.iid == 2 && l.position == Some(0))
            })
            .unwrap();
        let host = locations
            .iter()
            .position(|l| {
                l.as_ref()
                    .is_some_and(|l| l.iid == 1 && l.position.is_none())
            })
            .unwrap();
        assert_eq!(
            answer(
                &mut engine,
                &registry,
                Answer::Indices(vec![index, index, host])
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision().unwrap(), &offered);
        let result = choose(
            &mut engine,
            &registry,
            &[(Some(2), Some(2)), (Some(2), Some(0)), (Some(1), None)],
        );
        complete(&mut engine, &registry, result);
        assert_eq!(stack(&engine, 2), ["BT12-076", "BT12-087"]);
        assert_eq!(identity_at(&engine, 1, 0), a);
        assert_eq!(identity_at(&engine, 1, 1), b);
        assert_eq!(
            crate::effective_dp(engine.committed(), &registry, 1),
            initial + 2000
        );
    }

    #[test]
    fn mixed_under_payment_zero_decline_one_and_two_have_one_shared_budget() {
        let registry = registry();
        for (count, decline) in [(0, true), (0, false), (1, false), (2, false)] {
            let mut game = board();
            game.players[0]
                .battle
                .push(inst(2, &["BT12-075", "BT12-076", "BT12-077", "BT12-087"]));
            let mut engine = Engine::new(game, &registry);
            let initial = crate::effective_dp(engine.committed(), &registry, 1);
            assert_eq!(
                use_option(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            let result = if decline {
                answer(&mut engine, &registry, Answer::Optional(None))
            } else if count == 0 {
                answer(&mut engine, &registry, Answer::Indices(Vec::new()))
            } else {
                let mut picks = (0..count).map(|p| (Some(2), Some(p))).collect::<Vec<_>>();
                picks.push((Some(1), None));
                choose(&mut engine, &registry, &picks)
            };
            complete(&mut engine, &registry, result);
            assert_eq!(stack(&engine, 1).len(), 2 + count);
            assert_eq!(stack(&engine, 2).len(), 4 - count);
            assert_eq!(
                crate::effective_dp(engine.committed(), &registry, 1),
                initial + 1000 * count as i32
            );
            assert_eq!(engine.committed().memory, 4);
        }
        let mut game = board();
        game.players[0]
            .battle
            .push(inst(2, &["BT12-075", "BT12-076", "BT12-077", "BT12-087"]));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        let original = engine.decision().unwrap().clone();
        let DecisionKind::ChooseMaterials { locations, .. } = original.kind.selection_kind() else {
            panic!("material decision")
        };
        let picks: Vec<_> = locations
            .iter()
            .enumerate()
            .filter_map(|(i, l)| {
                l.as_ref()
                    .is_some_and(|l| l.iid == 2 || l.iid == 1)
                    .then_some(i)
            })
            .collect();
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(picks)),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision().unwrap(), &original);
        let result = answer(&mut engine, &registry, Answer::Optional(None));
        complete(&mut engine, &registry, result);
    }

    #[test]
    fn mixed_under_payment_excludes_hidden_wrong_owner_non_tamer_top_and_wrong_text() {
        let registry = registry();
        let mut game = board();
        let mut tamer = inst(2, &["BT12-075", "BT12-076", "ST1-03", "BT12-087"]);
        tamer.stack_mut()[0].face_down = true;
        game.players[0]
            .battle
            .extend([tamer, inst(3, &["BT12-075", "BT12-014"])]);
        game.players[1]
            .battle
            .push(inst(4, &["BT12-075", "BT12-087"]));
        game.players[0].trash = vec!["ST1-03".into(), "BT12-087".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMaterials {
            options,
            zones,
            locations,
            ..
        } = engine.decision().unwrap().kind.selection_kind()
        else {
            panic!("material decision")
        };
        let candidates: Vec<_> = options
            .iter()
            .zip(zones)
            .zip(locations)
            .filter(|((_, zone), _)| **zone != CardZone::Battle)
            .collect();
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].0.0, "BT12-076");
        assert_eq!(*candidates[0].0.1, CardZone::UnderTamer);
        assert_eq!(
            candidates[0].1.as_ref().map(|l| (l.iid, l.position)),
            Some((2, Some(1)))
        );
        let result = choose(
            &mut engine,
            &registry,
            &[(Some(2), Some(1)), (Some(1), None)],
        );
        complete(&mut engine, &registry, result);
        assert_eq!(stack(&engine, 2), ["BT12-075", "ST1-03", "BT12-087"]);
        assert_eq!(stack(&engine, 3), ["BT12-075", "BT12-014"]);
        assert_eq!(stack(&engine, 4), ["BT12-075", "BT12-087"]);
    }

    #[test]
    fn mixed_under_payment_without_save_recipient_or_available_material_does_nothing() {
        let registry = registry();
        for with_recipient in [true, false] {
            let mut game = board();
            if !with_recipient {
                game.players[0].battle = vec![inst(1, &["ST6-03"])];
                game.players[0].trash = vec!["BT12-075".into()];
            }
            let mut engine = Engine::new(game, &registry);
            let result = use_option(&mut engine, &registry);
            complete(&mut engine, &registry, result);
            assert_eq!(stack(&engine, 1).len(), if with_recipient { 2 } else { 1 });
            assert!(
                !engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::DigivolutionAdded { .. }))
            );
        }
    }

    #[test]
    fn mixed_under_payment_known_protected_source_is_not_a_payable_option() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle.extend([
            inst(2, &["BT12-075", "BT12-087"]),
            inst(3, &["BT12-076", PROTECTED_TAMER.number]),
        ]);
        let mut engine = Engine::new(game, &registry);
        let initial = crate::effective_dp(engine.committed(), &registry, 1);
        assert_eq!(
            use_option(&mut engine, &registry),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMaterials { locations, .. } =
            engine.decision().unwrap().kind.selection_kind()
        else {
            panic!("materials")
        };
        assert!(!locations.iter().flatten().any(|location| location.iid == 3));
        let result = choose(
            &mut engine,
            &registry,
            &[(Some(2), Some(0)), (Some(1), None)],
        );
        complete(&mut engine, &registry, result);
        assert_eq!(stack(&engine, 1), ["BT12-075", "ST1-03", "BT12-074"]);
        assert_eq!(stack(&engine, 2), ["BT12-087"]);
        assert_eq!(stack(&engine, 3), ["BT12-076", PROTECTED_TAMER.number]);
        assert_eq!(
            crate::effective_dp(engine.committed(), &registry, 1),
            initial + 1000
        );
    }

    #[test]
    fn mixed_under_payment_protected_receiver_keeps_both_sources_and_no_benefit() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle = vec![
            inst(1, &[PROTECTED_HOST.number]),
            inst(2, &["BT12-075", "BT12-087"]),
        ];
        game.players[0].trash = vec!["BT12-076".into()];
        let mut engine = Engine::new(game, &registry);
        let result = use_option(&mut engine, &registry);
        assert_eq!(result, StepResult::Idle);
        complete(&mut engine, &registry, result);
        assert_eq!(stack(&engine, 1), [PROTECTED_HOST.number]);
        assert_eq!(stack(&engine, 2), ["BT12-075", "BT12-087"]);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "BT12-076")
        );
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 5000);
        assert!(!engine.events().iter().any(|event| matches!(
            event,
            ClientEvent::DigivolutionAdded { .. } | ClientEvent::DpChanged { .. }
        )));
    }

    #[test]
    fn hunter_color_waiver_requires_own_live_tamer_trait() {
        let registry = registry();
        for (own, tamer, allowed) in [
            (true, "BT12-087", true),
            (false, "BT12-087", false),
            (true, "BT12-088", false),
            (true, "BT12-014", false),
        ] {
            let mut game = board();
            game.players[0].battle = vec![inst(1, &["BT12-035"])];
            game.players[usize::from(!own)]
                .battle
                .push(inst(2, &[tamer]));
            let engine = Engine::new(game, &registry);
            assert_eq!(
                crate::legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&Action::UseOption {
                        player: 0,
                        hand_idx: 0
                    }),
                allowed
            );
        }
    }

    #[test]
    fn security_adds_this_option_to_the_owners_hand() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -5;
        game.players[0].hand.clear();
        game.players[0].battle.clear();
        game.players[0].security = vec![CARD.number.into()];
        game.players[1].battle = vec![inst(9, &["ST1-07"])];
        let mut engine = Engine::new(game, &registry);
        let action = Action::Attack {
            attacker: 9,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&action)
        );
        let result = engine.act(action);
        complete(&mut engine, &registry, result);
        assert!(engine.committed().players[0].security.is_empty());
        assert_eq!(engine.committed().players[0].hand, [CARD.number.to_owned()]);
    }
}
