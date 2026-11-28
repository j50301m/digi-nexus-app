//! P-003 Gabumon（ガブモン） — Blue Digimon, Lv.3, DP 3000, play cost 4.
//! Rookie / Data / 爬虫類型.
//! Digivolve: Blue Lv.2, cost 0.
//! Effect: [On Play] Trash the bottom digivolution card on 1 of your opponent's Digimon.
//! 【登場時】相手のデジモン1体の進化元を、下から1枚破棄する。
//! Inherited: none
//! none
//! Security: none
//! none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_003::*;

pub static CARD: CardDef = CardDef {
    number: "P-003",
    name: "ガブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Rookie,
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::REPTILE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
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
            "[On Play] Trash the bottom digivolution card on 1 of your opponent's Digimon.",
            "【登場時】相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【登場時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【登场时】丢弃对方1只数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(iid) =
                    ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &PICK)?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                    iid,
                    count: Declared::Fixed(1),
                }]))
            },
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

    #[test]
    fn controller_chooses_opposing_pile_and_trashes_its_physical_bottom_only() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].hand = vec![CARD.number.into()];
        game.players[1].battle = vec![
            inst(2, &["ST2-02", "ST2-04", "ST2-08"]),
            inst(3, &["ST2-02", "ST2-04", "ST2-08"]),
        ];
        let mut engine = Engine::new(game, &registry);
        let before = serde_json::to_value(engine.committed()).unwrap();
        assert_eq!(
            act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 }
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision().unwrap().chooser, 0);
        let step = answer(&mut engine, &registry, Answer::Iids(vec![3]));
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[1].battle[0].stack(),
            vec!["ST2-02", "ST2-04", "ST2-08"]
        );
        assert_eq!(
            engine.committed().players[1].battle[1].stack(),
            vec!["ST2-04", "ST2-08"]
        );
        let after = serde_json::to_value(engine.committed()).unwrap();
        assert_eq!(
            after["players"][1]["trash"][0]["identity"]["cid"]
                .as_u64()
                .unwrap(),
            before["players"][1]["battle"][1]["stack"][0]["card"]["identity"]["cid"]
                .as_u64()
                .unwrap()
        );
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::StackTrashed { card, cards, .. } if card.iid == Some(3) && cards == &["ST2-02"])));
    }
    #[test]
    fn source_less_pile_is_not_deleted_or_changed() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].hand = vec![CARD.number.into()];
        game.players[1].battle = vec![inst(2, &["ST2-02"])];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[1].battle[0].stack(),
            vec!["ST2-02"]
        );
        assert!(engine.committed().players[1].trash.is_empty());
    }
}
