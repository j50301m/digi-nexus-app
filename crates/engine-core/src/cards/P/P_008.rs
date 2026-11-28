//! P-008 WereGarurumon（ワーガルルモン） — Blue Digimon, Lv.5, DP 6000, play cost 7.
//! Ultimate / Vaccine / 獣人型.
//! Digivolve: Blue Lv.4, cost 3.
//! Effect: [When Attacking][Once Per Turn] If this Digimon has a [Garurumon] digivolution card, unsuspend this card.
//! 【アタック時】[ターンに1回]このデジモンの進化元に「ガルルモン」があるなら、このデジモンをアクティブにする。
//! Inherited: [Your Turn] While you have 8 or more cards in your hand, this Digimon gains ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! 【自分のターン】自分の手札が8枚以上の間、このデジモンは≪Sアタック+1≫を得る。
//! Security: none
//! none

use crate::card_query::catalog::p_008 as query;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-008",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::BEASTKIN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has a [Garurumon] digivolution card, unsuspend this card.",
                "【アタック時】[ターンに1回]このデジモンの進化元に「ガルルモン」があるなら、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］此數碼寶貝的進化元中有「加魯魯獸」時，此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]当此数码宝贝的进化源中存在“加鲁鲁兽”时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] While you have 8 or more cards in your hand, this Digimon gains ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)",
                "【自分のターン】自分の手札が8枚以上の間、このデジモンは≪Sアタック+1≫を得る。",
                "【我方回合】我方手牌8張以上時，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）",
                "【我方的回合】我方持有8张或更多手牌的期间，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid.clone().is_some_and(|iid| {
                    any_under_card(ctx, iid, |card| query::GARURUMON.matches(&card))
                })
            })),
            run: |ctx| {
                let Some(iid) = ctx.self_iid.clone() else {
                    return Ok(Outcome::Nothing);
                };
                Ok(
                    if any_under_card(ctx, iid.clone(), |card| query::GARURUMON.matches(&card)) {
                        Outcome::Sequence(vec![Op::Unsuspend { iid }])
                    } else {
                        Outcome::Nothing
                    },
                )
            },
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |ctx| ctx.game.hand_len(ctx.controller) >= 8,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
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
    fn exact_garurumon_source_unsuspends_once_but_x_antibody_does_not_q4114() {
        let registry = crate::card_registry();
        for (source, unsuspends) in [("P-007", true), ("BT9-024", false)] {
            let mut game = game();
            game.players[0].battle = vec![inst(1, &[source, CARD.number])];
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
                engine.committed().players[0].battle[0].suspended,
                !unsuspends
            );
            if unsuspends {
                let step = act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 1,
                        target: AttackTargetData::Player,
                    },
                );
                finish(&mut engine, &registry, step);
                assert!(
                    engine.committed().players[0].battle[0].suspended,
                    "same box cannot unsuspend twice this turn"
                );
            }
        }
    }
    #[test]
    fn inherited_eight_hand_threshold_changes_the_real_security_checks() {
        let registry = crate::card_registry();
        for (hand, source, checks) in [(7, false, 1), (8, false, 2), (7, true, 2)] {
            let mut game = game();
            game.players[0].hand = vec!["ST1-03".into(); hand];
            let stack = if source {
                vec!["P-007", CARD.number, "ST2-11"]
            } else {
                vec![CARD.number, "ST2-11"]
            };
            game.players[0].battle = vec![inst(1, &stack)];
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
            assert_eq!(engine.committed().players[1].security.len(), 5 - checks);
            assert_eq!(
                engine
                    .events()
                    .iter()
                    .filter(|event| matches!(event, ClientEvent::SecurityChecked { .. }))
                    .count(),
                checks
            );
        }
    }
}
