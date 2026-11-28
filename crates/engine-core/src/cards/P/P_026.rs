//! P-026 BlackWarGreymon（ブラックウォーグレイモン） — Black Digimon, Lv.6, DP 11000, play 11.
//! Mega / Virus / 竜人型.
//! Digivolve: Black Lv.5, cost 3.
//! Effect: [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.) ・Unsuspend this Digimon.
//! 【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・このデジモンをアクティブにする。
//! Inherited: none. Security: none.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_026::*;

pub static CARD: CardDef = CardDef {
    number: "P-026",
    name: "ブラックウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Mega,
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[TypeTrait::DRAGONKIN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Property(0)],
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
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.) ・Unsuspend this Digimon.",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・このデジモンをアクティブにする。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・此數碼寶貝置為活動狀態。",
            "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・将此数码宝贝转换为活跃状态。",
        ),
    }],
    properties: &[Property::DigiBurst(2)],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid
                    .clone()
                    .is_some_and(|iid| trashable_digivolution_card_count(ctx, iid) >= 2)
            })),
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::DigiBurst,
                offer: CostOffer::Optional(&GATE),
                payment: CostPlan::One(CostPart::DigiBurst {
                    count: 2,
                    may_decline: false,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    Ok(match ctx.self_iid.clone() {
                        Some(iid) => Outcome::Sequence(vec![Op::Unsuspend { iid }]),
                        None => Outcome::Nothing,
                    })
                }),
            }),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 10;
        game.ensure_next_iid(100);
        for side in &mut game.players {
            side.deck = vec!["ST1-03".into(); 12];
            side.security = vec!["ST1-03".into(); 5];
        }
        game
    }
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|card| (*card).into()).collect())
    }
    fn compare(left: &Engine<'_>, right: &Engine<'_>, registry: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.committed(), seat, registry).unwrap())
                    .unwrap(),
                serde_json::to_value(
                    crate::player_view(right.committed(), seat, registry).unwrap()
                )
                .unwrap()
            );
        }
    }
    fn act<'a>(engine: &mut Engine<'a>, registry: &'a Registry, action: Action) -> StepResult {
        assert!(
            crate::legal_actions(engine.committed(), registry)
                .unwrap()
                .contains(&action),
            "action must be legal: {action:?}"
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        let result = engine.act(action.clone());
        assert_eq!(restored.act(action), result);
        compare(engine, &restored, registry);
        *engine = restored;
        result
    }
    fn answer<'a>(engine: &mut Engine<'a>, registry: &'a Registry, raw: Answer) -> StepResult {
        let answer = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            engine.decision().unwrap().kind.selected_answer(raw)
        };
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), registry);
        let result = engine.resume(answer.clone());
        assert_eq!(restored.resume(answer), result);
        compare(engine, &restored, registry);
        *engine = restored;
        result
    }
    fn finish<'a>(engine: &mut Engine<'a>, registry: &'a Registry, mut step: StepResult) {
        for _ in 0..32 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                }
                DecisionKind::ChooseCards { min, .. } => {
                    Answer::Indices((0..usize::from(*min)).collect())
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            step = answer(engine, registry, raw);
        }
        panic!("decision sequence did not finish");
    }

    fn start_cost<'a>(engine: &mut Engine<'a>, registry: &'a Registry) {
        let mut step = act(engine, registry, Action::ActivateMain { iid: 1 });
        for _ in 0..12 {
            assert_eq!(step, StepResult::AwaitDecision);
            match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards { min: 2, max: 2, .. } => return,
                DecisionKind::ChoosePendingEffect { .. } => {
                    step = answer(engine, registry, Answer::Number(0))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    step = answer(engine, registry, Answer::Bool(true))
                }
                other => panic!("unexpected cost decision: {other:?}"),
            }
        }
        panic!("no Digi-Burst cost selector");
    }

    #[test]
    fn suspended_carrier_pays_two_distinct_physical_sources_then_can_attack() {
        let registry = crate::card_registry();
        let mut game = game();
        let mut host = inst(1, &["ST5-02", "ST5-02", CARD.number]);
        host.suspended = true;
        game.players[0].battle = vec![host];
        let mut engine = Engine::new(game, &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
        start_cost(&mut engine, &registry);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let step = answer(&mut engine, &registry, Answer::Indices(vec![0, 1]));
        finish(&mut engine, &registry, step);
        assert!(!engine.committed().players[0].battle[0].suspended);
        assert_eq!(engine.committed().players[0].trash.len(), 2);
        let after = serde_json::to_value(engine.committed()).unwrap();
        let mut before_ids = (0..2)
            .map(|i| {
                before["players"][0]["battle"][0]["stack"][i]["card"]["identity"]["cid"]
                    .as_u64()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        before_ids.sort();
        let mut after_ids = (0..2)
            .map(|i| {
                after["players"][0]["trash"][i]["identity"]["cid"]
                    .as_u64()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        after_ids.sort();
        assert_eq!(before_ids, after_ids);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: AttackTargetData::Player,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[1].security.len(), 4);
    }
    #[test]
    fn already_active_carrier_can_pay_but_one_protected_source_prevents_declaration() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &["ST5-02", "ST5-02", CARD.number])];
        let mut engine = Engine::new(game, &registry);
        start_cost(&mut engine, &registry);
        let step = answer(&mut engine, &registry, Answer::Indices(vec![0, 1]));
        finish(&mut engine, &registry, step);
        assert!(!engine.committed().players[0].battle[0].suspended);
        assert_eq!(engine.committed().players[0].trash.len(), 2);
        let mut blocked = super::tests::game();
        blocked.players[0].battle = vec![inst(1, &["BT9-109", "ST5-02", CARD.number])];
        let mut host = blocked.players[0].battle.remove(0);
        host.suspended = true;
        blocked.players[0].battle.push(host);
        let mut engine = Engine::new(blocked, &registry);
        assert!(
            !crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[0].battle[0].stack().len(), 3);
    }
    #[test]
    fn passing_memory_on_digivolution_does_not_offer_a_late_main_burst_q4135() {
        let registry = crate::card_registry();
        let mut game = game();
        game.memory = 1;
        let mut host = inst(1, &["ST5-02", "ST5-10"]);
        host.suspended = true;
        game.players[0].battle = vec![host];
        game.players[0].hand = vec![CARD.number.into()];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().turn, 1);
        assert!(engine.committed().players[0].battle[0].suspended);
        assert!(
            !crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&Action::ActivateMain { iid: 1 })
        );
        assert!(engine.committed().players[0].trash.is_empty());
    }
}
