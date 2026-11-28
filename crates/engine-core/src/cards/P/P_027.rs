//! P-027 MetalGarurumon（メタルガルルモン） — Purple Digimon, Lv.6, DP 11000, play 11.
//! Mega / Virus / サイボーグ型.
//! Digivolve: Purple Lv.5, cost 3.
//! Effect: [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.) ・Use a purple Option card with a memory cost of 7 or less in your hand without paying its memory cost.
//! 【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・自分の手札から、紫の使用コスト7以下のオプションカード1枚をコストを支払わずに使用する。
//! Inherited: none. Security: none.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_027::*;

pub static CARD: CardDef = CardDef {
    number: "P-027",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Mega,
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[TypeTrait::CYBORG],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.) ・Use a purple Option card with a memory cost of 7 or less in your hand without paying its memory cost.",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・自分の手札から、紫の使用コスト7以下のオプションカード1枚をコストを支払わずに使用する。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・從我方手牌中，1張消耗值7以下的紫色行動卡不需耗費消耗值即可使用。",
            "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・从我方的手牌中，不支付费用使用1张费用不高于7的紫色选项卡牌。",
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
                    let cands = free_option_candidates(ctx, FreeOptionSources::Hand, |card| {
                        card.is_option_card()
                            && card.option_has_color(Color::Purple)
                            && ctx
                                .option_use_cost(ctx.controller, CardZone::Hand, &card)
                                .at_most(7)
                    });
                    if cands.is_empty() {
                        return Ok(Outcome::Nothing);
                    }
                    let sources = cands
                        .into_iter()
                        .map(|(source, _)| source)
                        .collect::<Vec<_>>();
                    let Some(SelectedSource::Hand(index)) = ctx
                        .choose_card_sources_prompt(&sources, (1, 1), &USE)?
                        .first()
                        .cloned()
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::UseOptionFree {
                        player: ctx.controller,
                        source: OptionUseSource::Hand(index),
                        payment: Payment::WithoutPaying,
                        used_to_security: false,
                        waive_color: false,
                    }]))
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
    fn seven_cost_option_is_actually_used_free_and_triggers_both_observers_q4136() {
        let registry = crate::card_registry();
        let mut game = game();
        game.memory = 8;
        game.players[0].battle = vec![
            inst(1, &["ST6-02", "ST6-04", CARD.number]),
            inst(2, &["BT3-096"]),
            inst(3, &["P-046", "BT3-085"]),
        ];
        game.players[0].hand = vec!["ST1-16".into(), "BT7-109".into(), "BT2-110".into()];
        game.players[1].battle = vec![inst(4, &["ST1-03"])];
        let mut engine = Engine::new(game, &registry);
        start_cost(&mut engine, &registry);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut step = answer(&mut engine, &registry, Answer::Indices(vec![0, 1]));
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, &["BT2-110"]);
                    Answer::Indices(vec![0])
                }
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![4]),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected free Option use {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(engine.committed().memory, 10);
        assert!(engine.committed().players[0].battle[1].suspended);
        assert_eq!(
            engine.committed().players[0].hand,
            vec!["ST1-16", "BT7-109"]
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "BT2-110")
        );
        assert!(engine.events().iter().any(|e|matches!(e,ClientEvent::EffectActivated {source,timing:Some(EffectTiming::Main),..} if source.card.as_deref()==Some("BT2-110"))));
    }
    #[test]
    fn full_burst_can_pay_without_a_usable_option_but_does_not_use_a_wrong_card() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &["ST6-02", "ST6-04", CARD.number])];
        game.players[0].hand = vec!["ST1-16".into(), "BT7-109".into()];
        let mut engine = Engine::new(game, &registry);
        start_cost(&mut engine, &registry);
        let step = answer(&mut engine, &registry, Answer::Indices(vec![0, 1]));
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec![CARD.number]
        );
        assert_eq!(
            engine.committed().players[0].hand,
            vec!["ST1-16", "BT7-109"]
        );
        assert_eq!(engine.committed().players[0].trash.len(), 2);
        assert_eq!(engine.committed().memory, 10);
    }
    #[test]
    fn security_and_delay_do_not_count_as_option_use() {
        let registry = crate::card_registry();
        let mut security = game();
        security.memory = 8;
        security.players[0].battle = vec![
            inst(1, &[CARD.number]),
            inst(2, &["BT3-096"]),
            inst(3, &["P-046", "BT3-085"]),
        ];
        security.players[1].security = vec!["BT4-111".into()];
        let mut engine = Engine::new(security, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: AttackTargetData::Player,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, 6);
        assert!(!engine.committed().players[0].battle[1].suspended);
        let mut delay = game();
        delay.memory = 5;
        delay.players[0].battle = vec![
            inst(1, &[CARD.number]),
            inst(2, &["BT3-096"]),
            inst(3, &["P-046", "BT3-085"]),
            // Trusted old placed-Option fixture; the action below is a real Delay activation.
            inst(4, &["BT6-107"])
                .with_effect_placement()
                .with_entered_turn(1),
        ];
        let mut engine = Engine::new(delay, &registry);
        let step = act(&mut engine, &registry, Action::ActivateMain { iid: 4 });
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().memory, 7);
        assert!(!engine.committed().players[0].battle[1].suspended);
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 4)
        );
    }
}
