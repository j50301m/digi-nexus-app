//! P-142 Falcomon / ファルコモン — digimon; colors: purple, green.
//! Lv: 3; DP: 2000; play/use: 3; form: Rookie; attribute: Vaccine.
//! Traits: 鳥型.
//! 進化条件1: 紫緑 Lv.2から1.
//! [特殊進化] 〔進化〕「ピナモン」:コスト0
//! [効果] 【登場時】Lv.6以下の相手のデジモン1体をレストさせる。その後、このデジモンを名称に「レイヴモン」を含む自分のデジモン1体の進化元の下に置くことで、そのデジモンで相手のデジモンにアタックできる。
//! [進化元効果] 【消滅時】バトル以外で消滅していたなら、相手は相手の手札を1枚破棄する。
//! Q&A: Q4249.

use crate::card_query::catalog::p_142 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_142::*;

static PLAY: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(
                Filter::opponent_digimon().max_level(6),
                false,
                &SUSPEND_PROMPT,
            )?
            .into_iter()
            .map(|iid| Op::Suspend { iid })
            .collect())
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_PROMPT),
        payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
            accept: |d| d.matches_name(&query::RAVEN),
            prompt: &HOST_PROMPT,
        }),
        benefit: &EffectStage::Process(|_, input| {
            Ok(match input.paid().and_then(|paid| paid.placement_host(0)) {
                Some(attacker) => Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                    attacker,
                    scope: OptionalAttackScope::Digimon,
                    end_of_turn: false,
                }]),
                None => Outcome::Nothing,
            })
        }),
    }),
};
fn discarded(ctx: &Ctx) -> RunResult {
    let Some(deletion) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    if deletion.cause == Cause::Battle {
        return Ok(Outcome::Nothing);
    }
    let opponent = 1 - ctx.controller;
    let indices =
        ctx.pick_cards_for_prompt(opponent, opponent, CardZone::Hand, 1, 1, &TRASH_PROMPT)?;
    Ok(ops_or_nothing(if indices.is_empty() {
        vec![]
    } else {
        vec![Op::TrashFromHand {
            player: opponent,
            indices,
        }]
    }))
}
pub static CARD: CardDef = CardDef {
    number: "P-142",
    name: "ファルコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::AVIAN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ピナモン"),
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Suspend 1 of your opponent's level 6 or lower Digimon. Then, by placing this Digimon as the bottom digivolution card of 1 of your Digimon with [Ravemon] in its name, that Digimon may attack an opponent's Digimon.",
                "【登場時】Lv.6以下の相手のデジモン1体をレストさせる。その後、このデジモンを名称に「レイヴモン」を含む自分のデジモン1体の進化元の下に置くことで、そのデジモンで相手のデジモンにアタックできる。",
                "【登場時】使對方1隻Lv.6以下的數碼寶貝休息。之後，將此數碼寶貝放置在我方1隻名稱包含「鴉神獸」的數碼寶貝的進化元下面，並可使用該數碼寶貝攻擊對方的數碼寶貝。",
                "【登场时】将对方1只等级不高于Lv.6的数码宝贝转换为休息状态。此后，可将此数码宝贝置于我方1只名称中包含“渡鸦兽”的数码宝贝进化源最下方，并可以用该数码宝贝攻击对方数码宝贝。",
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
                "[On Deletion] If deleted outside of a battle, your opponent trashes 1 card in their hand.",
                "【消滅時】バトル以外で消滅していたなら、相手は相手の手札を1枚破棄する。",
                "【消滅時】若因對戰之外的原因消滅時，對方廢除對方手牌1張。",
                "【消灭时】若被战斗以外的方式消灭，则对方丢弃其1张手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| discarded(ctx),
            },
        ),
    ],

    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input, instance};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 20];
            player.security = vec![SecCard::down("ST1-03".into()); 6];
        }
        game
    }
    fn scripted<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        action: Action,
        answers: &[Answer],
    ) {
        let mut step = input(engine, registry, Ok(action));
        let mut cursor = 0;
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine
                .decision()
                .expect("real public pause")
                .kind
                .selection_kind()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => {
                    let result = answers
                        .get(cursor)
                        .unwrap_or_else(|| {
                            panic!("missing scenario answer at {:?}", engine.decision())
                        })
                        .clone();
                    cursor += 1;
                    result
                }
            };
            step = answer(engine, registry, raw);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            cursor,
            answers.len(),
            "every declared answer reached a public pause"
        );
    }
    #[test]
    fn on_play_suspends_then_places_under_ravemon_and_only_an_active_host_can_attack() {
        let registry = registry();
        for rested in [false, true] {
            let mut game = board();
            game.players[0]
                .battle
                .push(instance(1, &["BT13-089"], rested));
            game.players[1]
                .battle
                .push(instance(10, &["ST1-03"], false));
            game.players[0].hand = vec!["P-142".into()];
            let mut engine = Engine::new(game, &registry);
            let answers = if rested {
                vec![Answer::Iids(vec![10]), Answer::Iids(vec![1])]
            } else {
                vec![
                    Answer::Iids(vec![10]),
                    Answer::Iids(vec![1]),
                    Answer::Iids(vec![10]),
                ]
            };
            scripted(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
                &answers,
            );
            let host = engine.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap();
            assert_eq!(host.stack(), vec!["P-142", "BT13-089"]);
            assert_eq!(engine.committed().memory, 7);
            assert_eq!(
                engine.committed().players[1].battle.len(),
                usize::from(rested)
            );
            assert_eq!(
                engine
                    .events()
                    .iter()
                    .filter(|e| matches!(e, ClientEvent::AttackDeclared { .. }))
                    .count(),
                usize::from(!rested)
            );
        }
    }
    #[test]
    fn decline_preserves_falcomon_and_a_level_seven_is_not_a_suspend_target() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT13-089"], false));
        game.players[1]
            .battle
            .push(instance(10, &["BT5-111"], false));
        game.players[0].hand = vec!["P-142".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(None)],
        );
        assert_eq!(engine.committed().players[0].battle.len(), 2);
        assert!(!engine.committed().players[1].battle[0].suspended);
    }
    #[test]
    fn inherited_non_battle_deletion_lets_the_opponent_choose_its_own_discard() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0]
            .battle
            .push(instance(1, &["P-142", "ST1-03"], false));
        game.players[1]
            .battle
            .push(instance(10, &["ST1-11"], false));
        game.players[1].hand = vec!["ST1-16".into(), "ST2-03".into(), "ST1-03".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::UseOption {
                    player: 1,
                    hand_idx: 0
                })
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap();
        assert_eq!(decision.chooser, 1);
        assert!(
            matches!(decision.kind.selection_kind(),DecisionKind::ChooseCards {options,..} if options.len()==2)
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![1])),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[1].hand, vec!["ST2-03"]);
        assert!(
            engine.committed().players[1]
                .trash
                .iter()
                .any(|card| card.number() == "ST1-03")
        );
    }
    #[test]
    fn inherited_battle_deletion_does_not_discard() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["P-142", "ST1-03"], false));
        game.players[1].battle.push(instance(10, &["ST1-11"], true));
        game.players[1].hand = vec!["ST2-03".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        assert_eq!(engine.committed().players[1].hand, vec!["ST2-03"]);
    }
    #[test]
    fn the_independent_suspend_runs_when_no_ravemon_host_exists() {
        let registry = registry();
        let mut game = board();
        game.players[0].hand = vec!["P-142".into()];
        game.players[1]
            .battle
            .push(instance(10, &["ST1-03"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        assert!(engine.committed().players[1].battle[0].suspended);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["P-142"]
        );
    }
}
