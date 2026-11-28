//! EX13-071 Richard Sampson.
//! tamer; yellow; play cost 4; level none; DP none.
//! Traits: DATA SQUAD.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] [On Play] You may place your deck's top card face down under this Tamer. Then, if your opponent has a Digimon, gain 1 memory.[Main] [Once Per Turn] By trashing 3 bottom face-down cards from under any of your Tamers and placing 1 each of level 4 and level 5 [Holy Beast] trait yellow Digimon cards from your trash as 1 of your [Kudamon]'s bottom digivolution cards, it may digivolve into [Kentaurosmon] in the hand or trash, ignoring level and with the cost reduced by 1.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::card_query::catalog::ex13_071 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_071::{EVOLVE, HOST, LEVEL4, LEVEL5, PAY, STORE};
use crate::effect_evolution::catalog::ex13_071::IGNORE_LEVEL;

fn gain_memory(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
            Vec::new()
        } else {
            vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]
        },
    ))
}

fn store_then_gain(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.deck_len(ctx.controller) == 0 || !ctx.pick_yesno_prompt(&STORE)? {
        return gain_memory(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::PlaceFacedownAsDigivolution {
            player: ctx.controller,
            host,
            source: FacedownSource::DeckTop,
        }],
        |ctx, _| gain_memory(ctx),
    ))
}

fn holy_beast(card: LiveCard<'_>, level: u8) -> bool {
    card.is_digimon_card()
        && card.is_level(level)
        && card.has_color(Color::Yellow)
        && query::HOLY_BEAST.matches(&card)
}

static MAIN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY),
    payment: CostPlan::InOrder(IndependentCosts::new(
        CostStep::trash_tamer_stored(3),
        CostStep::place_trash_pair(
            CostTrashCard {
                accept: |card| holy_beast(card, 4),
                prompt: &LEVEL4,
                auto_single: false,
            },
            CostTrashCard {
                accept: |card| holy_beast(card, 5),
                prompt: &LEVEL5,
                auto_single: false,
            },
            CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon().matches_name(&query::KUDAMON))
                },
                prompt: &HOST,
                auto_single: false,
            },
        ),
    )),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_hosts().last()) else {
            return Ok(Outcome::Nothing);
        };
        let mut candidates = Vec::new();
        for zone in [CardZone::Hand, CardZone::Trash] {
            for index in ctx.effect_digivolve_candidates(
                &host,
                zone,
                &IGNORE_LEVEL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|card| card.is_digimon_card() && query::KENTAUROSMON.matches(&card),
            ) {
                candidates.push(match zone {
                    CardZone::Hand => SelectionSource::Hand(index),
                    _ => SelectionSource::Trash(index),
                });
            }
        }
        let chosen = ctx.choose_card_sources_prompt(&candidates, (0, 1), &EVOLVE)?;
        let ops = chosen
            .first()
            .and_then(|source| {
                Some(match *source {
                    SelectedSource::Hand(hand_index) => Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: host,
                        hand_index,
                        payment: Payment::PrintedCost { discount: 1 },
                        requirements: IGNORE_LEVEL.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                    SelectedSource::Trash(trash_index) => Op::EffectDigivolveFromTrash {
                        controller: ctx.controller,
                        target: host,
                        trash_index,
                        payment: Payment::PrintedCost { discount: 1 },
                        requirements: IGNORE_LEVEL.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                    _ => return None,
                })
            })
            .into_iter()
            .collect();
        Ok(ops_or_nothing(ops))
    }),
});

const STORE_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| store_then_gain(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-071",
    name: "薩摩廉太郎",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::DATA_SQUAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] You may place your deck's top card face down under this Tamer. Then, if your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】【登場時】自分のデッキの上から1枚をこのテイマーの下に裏向きで置ける。その後、相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】【登場時】可以從我方卡組上面將1張卡片背面朝上放置在此馴獸師下面。之後，若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】【登场时】可以将我方卡组最上方的1张卡牌正面朝下置于此驯兽师最下方。此后，若对方的场上存在数码宝贝，则内存值+1。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] By trashing 3 bottom face-down cards from under any of your Tamers and placing 1 each of level 4 and level 5 [Holy Beast] trait yellow Digimon cards from your trash as 1 of your [Kudamon]'s bottom digivolution cards, it may digivolve into [Kentaurosmon] in the hand or trash, ignoring level and with the cost reduced by 1.",
                "【メイン】[ターン1回]自分のテイマーの下にある裏向きのカードを下から3枚破棄し、自分のトラッシュから、特徴「聖獣型」を持つ黄の、Lv.4とLv.5のデジモンカード1枚ずつを自分の「クダモン」1体の進化元の下に置くことで、そのデジモンを手札/トラッシュの「スレイプモン」にLv.を無視して支払うコスト-1で進化できる。",
                "【主要】［每回合1次］從最下面廢除3張我方馴獸師下面背面朝上的卡片，從我方廢卡區中，將擁有「聖獸型」特徵黃色、Lv.4和Lv.5的數碼寶貝卡各1張放置在我方1隻「管狐獸」的進化元下面，該數碼寶貝可以無視Lv.耗費消耗值-1進化成手牌/廢卡區中的「八腳馬獸」。",
                "【主要】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的3张，然后从我方的废弃区中，将1张拥有“圣兽型”特征的Lv.4黄色数码宝贝卡牌和1张拥有“圣兽型”特征的Lv.5黄色数码宝贝卡牌置于我方1只“管狐兽”的进化源最下方，并可以将该数码宝贝无视Lv.数值且以需支付的费用-1进化成手牌/废弃区中的“斯雷普兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(When::OnPlay, STORE_BOX),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                run: |ctx| {
                    if ctx.game.turn() == ctx.controller {
                        store_then_gain(ctx)
                    } else {
                        Ok(Outcome::Nothing)
                    }
                },
                ..STORE_BOX
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &MAIN,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    const LV4: &str = "BT1-051";
    const LV5: &str = "BT1-058";
    const KUDAMON: &str = "BT1-046";
    const KENTAUROSMON: &str = "BT3-043";
    fn setup(stored: Vec<CardId>) -> (Game, Registry) {
        let mut players = [Player::default(), Player::default()];
        for player in &mut players {
            player.deck = vec![KUDAMON.into(); 8];
            player.security = vec![SecCard::down(KUDAMON.into()); 3];
        }
        players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]).with_stored_facedown(stored));
        players[0]
            .battle
            .push(Instance::new(2, vec![KUDAMON.into()]));
        players[0].trash = vec![LV4.into(), LV5.into()];
        let mut game = Game::from_players(players);
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 5;
        game.ensure_next_iid(100);
        (game, Registry::new(crate::cards::all_cards()))
    }
    fn saved<'r>(engine: &Engine<'r>, registry: &'r Registry) -> Engine<'r> {
        Engine::restore(
            serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap(),
            registry,
        )
    }
    #[test]
    fn main_requires_all_original_parts_before_any_payment() {
        for missing in 0..4 {
            let (mut game, registry) = setup(vec![LV4.into(), LV5.into(), KUDAMON.into()]);
            match missing {
                0 => {
                    game.players[0].battle[0] = Instance::new(1, vec![CARD.number.into()])
                        .with_stored_facedown(vec![LV4.into(), LV5.into()]);
                }
                1 => game.players[0].trash = vec![LV4.into()],
                2 => game.players[0].trash = vec![LV5.into()],
                _ => {
                    game.players[0].battle.pop();
                }
            }
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::Idle
            );
            assert!(engine.decision().is_none());
            assert_eq!(engine.game().memory, 5);
        }
    }
    #[test]
    fn main_fresh_trash_sources_evolve_from_hand_or_trash_and_restore_every_question() {
        for (from_trash, locked) in [(false, false), (true, false), (false, true), (true, true)] {
            let (mut game, registry) = setup(vec![LV4.into(), LV5.into(), KUDAMON.into()]);
            if from_trash {
                game.players[0].trash.push(KENTAUROSMON.into())
            } else {
                game.players[0].hand.push(KENTAUROSMON.into())
            }
            if locked {
                game.players[1]
                    .battle
                    .push(Instance::new(20, vec!["ST20-07".into()]));
            }
            let original = game.clone();
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            engine = saved(&engine, &registry);
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![1, 1, 1])),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.game().players[0].battle[0].face_down_ids().len(), 0);
            let DecisionKind::ChooseMaterials {
                options,
                constraints,
                ..
            } = &engine.decision().unwrap().kind
            else {
                panic!("fresh pair")
            };
            let a = constraints
                .eligible
                .iter()
                .rposition(|roles| roles.contains(&0))
                .unwrap();
            let b = constraints
                .eligible
                .iter()
                .rposition(|roles| roles.contains(&1))
                .unwrap();
            let host = constraints
                .eligible
                .iter()
                .position(|roles| roles.contains(&2))
                .unwrap();
            assert_eq!(options[a], LV4);
            assert_eq!(options[b], LV5);
            assert_eq!(
                engine.decision().unwrap().prompt.selection_order,
                constraints
                    .eligible
                    .iter()
                    .enumerate()
                    .filter_map(|(index, roles)| (roles.contains(&0) || roles.contains(&1))
                        .then_some(index))
                    .collect::<Vec<_>>()
            );
            assert!(
                !engine
                    .decision()
                    .unwrap()
                    .prompt
                    .selection_order
                    .contains(&host)
            );
            engine = saved(&engine, &registry);
            assert_eq!(
                engine.resume(Answer::Indices(vec![a, b, host])),
                StepResult::AwaitDecision
            );
            let DecisionKind::ChooseCards { options, zones, .. } = &engine.decision().unwrap().kind
            else {
                panic!("hand/trash evolution")
            };
            assert_eq!(options, &[KENTAUROSMON]);
            assert_eq!(
                zones,
                &[if from_trash {
                    CardZone::Trash
                } else {
                    CardZone::Hand
                }]
            );
            engine = saved(&engine, &registry);
            let result = engine.resume(Answer::Indices(vec![0]));
            if locked {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(engine.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
            } else {
                assert_eq!(result, StepResult::Idle);
            }

            assert_eq!(
                engine.game().players[0].battle[1].stack_top().unwrap(),
                KENTAUROSMON
            );
            assert_eq!(engine.game().memory, if locked { 2 } else { 3 });
            assert_eq!(
                engine.game().players[0]
                    .trash
                    .iter()
                    .filter(|s| s.as_str() == LV4)
                    .count(),
                1
            );
            assert_eq!(
                engine.game().players[0]
                    .trash
                    .iter()
                    .filter(|s| s.as_str() == LV5)
                    .count(),
                1
            );
            let mut replay = Engine::new(original, &registry);
            replay.act(Action::ActivateMain { iid: 1 });
            for answer in [
                Answer::Iids(vec![1, 1, 1]),
                Answer::Indices(vec![a, b, host]),
                Answer::Indices(vec![0]),
            ] {
                replay.answer_choice(answer);
            }
            if locked {
                replay.answer_choice(Answer::Iids(vec![]));
            }
            assert_eq!(
                serde_json::to_value(engine.game()).unwrap(),
                serde_json::to_value(replay.game()).unwrap()
            );
        }
    }
    #[test]
    fn declining_payment_preserves_sources_and_declining_evolution_keeps_paid_sources() {
        let (game, registry) = setup(vec![LV4.into(), LV5.into(), KUDAMON.into()]);
        let mut declined = Engine::new(game.clone(), &registry);
        declined.act(Action::ActivateMain { iid: 1 });
        assert_eq!(
            declined.answer_choice(Answer::Bool(false)),
            StepResult::Idle
        );
        assert_eq!(
            declined.game().players[0].battle[0].face_down_ids().len(),
            3
        );
        let mut paid = Engine::new(game, &registry);
        paid.act(Action::ActivateMain { iid: 1 });
        paid.answer_choice(Answer::Iids(vec![1, 1, 1]));
        let DecisionKind::ChooseMaterials {
            constraints, min, ..
        } = &paid.decision().unwrap().kind
        else {
            panic!("pair")
        };
        let answer = constraints.complete_selection(&[], *min).unwrap();
        assert_eq!(paid.resume(Answer::Indices(answer)), StepResult::Idle);
        assert_eq!(paid.game().players[0].battle[0].face_down_ids().len(), 0);
        assert_eq!(paid.game().players[0].battle[1].stack().len(), 3);
    }
    #[test]
    fn on_play_optional_store_and_memory_are_independent() {
        for opponent in [false, true] {
            for store in [false, true] {
                let (mut game, registry) = setup(vec![]);
                game.players[0].battle.remove(0);
                game.players[0].hand = vec![CARD.number.into()];
                if opponent {
                    game.players[1]
                        .battle
                        .push(Instance::new(20, vec![KUDAMON.into()]));
                }
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
                    StepResult::AwaitDecision
                );
                assert_eq!(engine.resume(Answer::Bool(store)), StepResult::Idle);
                assert_eq!(engine.game().memory, 1 + i32::from(opponent));
                let tamer = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().is_some_and(|s| s == CARD.number))
                    .unwrap();
                assert_eq!(tamer.face_down_ids().len(), usize::from(store));
            }
        }
    }

    #[test]
    fn start_of_main_stores_only_on_its_owners_turn() {
        for opponent_turn in [false, true] {
            let (mut game, registry) = setup(vec![]);
            game.phase = Phase::Breeding;
            game.turn = usize::from(opponent_turn);
            game.memory = if opponent_turn { -5 } else { 5 };
            game.players[1]
                .battle
                .push(Instance::new(20, vec![KUDAMON.into()]));
            let mut engine = Engine::new(game, &registry);
            let result = engine.act(Action::AdvancePhase);
            if opponent_turn {
                assert_eq!(result, StepResult::Idle);
                assert_eq!(engine.game().players[0].battle[0].face_down_ids().len(), 0);
            } else {
                assert_eq!(result, StepResult::AwaitDecision);
                engine.answer_choice(Answer::Bool(true));
                assert_eq!(engine.game().players[0].battle[0].face_down_ids().len(), 1);
                assert_eq!(engine.game().memory, 6);
            }
        }
    }
    #[test]
    fn security_plays_this_card_and_resolves_its_on_play_box() {
        let (mut game, registry) = setup(vec![]);
        game.players[0].battle.remove(0);
        game.players[0].security = vec![SecCard::down(CARD.number.into())];
        game.players[1]
            .battle
            .push(Instance::new(20, vec![KUDAMON.into()]));
        game.turn = 1;
        game.memory = -5;
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        engine = saved(&engine, &registry);
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let tamer = engine.game().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|s| s == CARD.number))
            .unwrap();
        assert_eq!(tamer.face_down_ids().len(), 1);
        assert_eq!(engine.game().memory, -4);
        assert!(engine.game().players[0].security.is_empty());
    }
}
