//! P-007 Garurumon（ガルルモン） — Blue Digimon, Lv.4, DP 4000, play cost 4.
//! Champion / Vaccine / 獣型.
//! Digivolve: Blue Lv.3, cost 2.
//! Effect: none
//! none
//! Inherited: [When Attacking] If this Digimon has [Garurumon] in its name, trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! 【アタック時】このデジモンが名称に「ガルルモン」を含むとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。
//! Security: none
//! none

use crate::card_query::catalog::p_007 as query;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-007",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If this Digimon has [Garurumon] in its name, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】このデジモンが名称に「ガルルモン」を含むとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】此數碼寶貝在名稱包含「加魯魯獸」時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】当此数码宝贝名称中包含“加鲁鲁兽”时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid
                    .as_ref()
                    .is_some_and(|iid| ctx.matches_name(iid, &query::GARURUMON))
            })),
            run: |ctx| {
                Ok(
                    if ctx
                        .self_iid
                        .as_ref()
                        .is_some_and(|iid| ctx.matches_name(iid, &query::GARURUMON))
                    {
                        Outcome::Sequence(vec![Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        }])
                    } else {
                        Outcome::Nothing
                    },
                )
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
    fn inherited_attack_checks_contains_live_carrier_name_and_draws() {
        let registry = crate::card_registry();
        for (top, draws) in [("ST2-08", true), ("BT9-024", true), ("ST5-10", false)] {
            let mut game = game();
            game.players[0].battle = vec![inst(1, &[CARD.number, top])];
            let mut engine = Engine::new(game, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                },
            );
            finish(&mut engine, &registry, step);
            assert_eq!(
                engine.committed().players[0].hand.len(),
                usize::from(draws),
                "carrier {top}"
            );
        }
    }
    #[test]
    fn top_garurumon_has_no_inherited_attack_draw() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number])];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: AttackTargetData::Player,
            },
        );
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[0].hand.is_empty());
    }
}
