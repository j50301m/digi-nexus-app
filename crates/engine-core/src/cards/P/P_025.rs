//! P-025 GranKuwagamon（グランクワガーモン） — Green Digimon, Lv.6, DP 11000, play 11.
//! Mega / Free / 昆虫型.
//! Digivolve: Green Lv.5, cost 3.
//! Effect: [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.) ・1 of your Digimon gains ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.
//! 【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・このターンの間、自分のデジモン1体は≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。
//! Inherited: none. Security: none.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_025::*;

pub static CARD: CardDef = CardDef {
    number: "P-025",
    name: "グランクワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Mega,
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[TypeTrait::INSECTOID],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.) ・1 of your Digimon gains ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・このターンの間、自分のデジモン1体は≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・此回合內，我方1隻數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
            "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・本回合中，我方的1只数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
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
                    let Some(iid) =
                        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PICK)?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                        targets: vec![iid],
                        keyword: Kw::SecurityAttack(1),
                        duration: Duration::ThisTurn,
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
    fn full_burst_grants_the_chosen_other_digimon_a_real_extra_check() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![
            inst(1, &["ST4-04", "ST4-07", CARD.number]),
            inst(2, &["ST1-10"]),
        ];
        let mut engine = Engine::new(game, &registry);
        start_cost(&mut engine, &registry);
        let mut step = answer(&mut engine, &registry, Answer::Indices(vec![0, 1]));
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![2]),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected benefit {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec![CARD.number]
        );
        assert_eq!(engine.committed().players[0].trash.len(), 2);
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::SecurityAttack(1)
        ));
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 2,
                target: AttackTargetData::Player,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[1].security.len(), 3);
        assert_eq!(
            engine
                .events()
                .iter()
                .filter(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
                .count(),
            2
        );
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            2,
            Property::SecurityAttack(1)
        ));
    }
    #[test]
    fn partial_and_protected_cost_answers_cannot_buy_the_benefit() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &["BT9-109", "ST4-04", "ST4-07", CARD.number])];
        let mut engine = Engine::new(game, &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
        start_cost(&mut engine, &registry);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
        let step = answer(&mut engine, &registry, Answer::Indices(vec![1, 2]));
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["BT9-109", CARD.number]
        );
        assert_eq!(engine.committed().players[0].trash.len(), 2);
    }
    #[test]
    fn one_trashable_source_cannot_declare_burst() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &["BT9-109", "ST4-04", CARD.number])];
        let mut engine = Engine::new(game, &registry);
        assert!(
            !crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["BT9-109", "ST4-04", CARD.number]
        );
    }
}
