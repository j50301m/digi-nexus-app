//! P-015 Infermon（インフェルモン） — Black Digimon, Lv.5, DP 7000, play cost 7.
//! Ultimate / Unknown / 種族不明.
//! Digivolve: Black Lv.4, cost 3.
//! Effect: [On Play] Trigger ＜De-Digivolve 1＞ on 1 of your opponent's Digimon. (Trash a card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)
//! 【登場時】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元が無くなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。
//! Inherited: none
//! none
//! Security: none
//! none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_015::*;

pub static CARD: CardDef = CardDef {
    number: "P-015",
    name: "インフェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Ultimate,
    attribute: Attribute::Unknown,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::UNIDENTIFIED],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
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
            "[On Play] Trigger ＜De-Digivolve 1＞ on 1 of your opponent's Digimon. (Trash a card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
            "【登場時】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元が無くなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。",
            "【登場時】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
            "【登场时】将对方1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）",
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
                Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]))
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
    fn on_play_peels_one_top_and_keeps_the_same_target_instance() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].hand = vec![CARD.number.into()];
        game.players[1].battle = vec![
            inst(2, &["ST5-02", "ST5-07", "ST5-10"]),
            inst(3, &["ST1-03"]),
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
        let step = answer(&mut engine, &registry, Answer::Iids(vec![2]));
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[1].battle[0].iid, 2);
        assert_eq!(
            engine.committed().players[1].battle[0].stack(),
            vec!["ST5-02", "ST5-07"]
        );
        let after = serde_json::to_value(engine.committed()).unwrap();
        assert_eq!(
            after["players"][1]["trash"][0]["identity"]["cid"]
                .as_u64()
                .unwrap(),
            before["players"][1]["battle"][0]["stack"][2]["card"]["identity"]["cid"]
                .as_u64()
                .unwrap()
        );
    }
    #[test]
    fn cannot_peel_a_level_three_or_unstacked_target() {
        let registry = crate::card_registry();
        for stack in [&["ST5-01", "ST5-02"][..], &["ST5-10"][..]] {
            let mut game = game();
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![inst(2, stack)];
            let mut engine = Engine::new(game, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            finish(&mut engine, &registry, step);
            assert_eq!(engine.committed().players[1].battle[0].stack(), stack);
            assert!(engine.committed().players[1].trash.is_empty());
        }
    }
}
