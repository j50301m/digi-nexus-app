//! P-019 Myotismon（ヴァンデモン） — Purple Digimon, Lv.5, DP 7000, play cost 7.
//! Ultimate / Virus / アンデッド型.
//! Digivolve: Purple Lv.4, cost 3.
//! Effect: none
//! none
//! Inherited: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon it was battling.)
//! ≪道連れ≫（バトルでこのデジモンだけが消滅したとき、バトルした相手のデジモンを消滅させる）
//! Security: none
//! none

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-019",
    name: "ヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::UNDEAD],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Persistent(0)],
        id: "inherited-1",
        registrations: &[],
        section: EffectSection::Inherited,
        heading: None,
        text: PromptText::new(
            "＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon it was battling.)",
            "≪道連れ≫（バトルでこのデジモンだけが消滅したとき、バトルした相手のデジモンを消滅させる）",
            "《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）",
            "《同归于尽》（当在战斗中仅有此数码宝贝被消灭时，同时消灭参与战斗的数码宝贝）",
        ),
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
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
    fn inherited_retaliation_deletes_surviving_battle_opponent_on_real_loss() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number, "BT3-085"])];
        let mut target = inst(2, &["ST1-10"]);
        target.suspended = true;
        game.players[1].battle = vec![target];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: AttackTargetData::Digimon(2),
            },
        );
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[0].battle.is_empty());
        assert!(engine.committed().players[1].battle.is_empty());
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Deleted { card, cause: Cause::Effect, .. } if card.card.as_deref() == Some("ST1-10"))));
    }
    #[test]
    fn inherited_retaliation_does_not_delete_a_security_digimon_or_trigger_on_win() {
        let registry = crate::card_registry();
        for security in [true, false] {
            let mut game = game();
            game.players[0].battle = vec![inst(1, &[CARD.number, "BT3-085"])];
            let mut target = inst(2, &["ST1-03"]);
            target.suspended = true;
            game.players[1].battle = vec![target];
            if security {
                game.players[1].security = vec!["ST1-10".into()];
            }
            let mut engine = Engine::new(game, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: if security {
                        AttackTargetData::Player
                    } else {
                        AttackTargetData::Digimon(2)
                    },
                },
            );
            finish(&mut engine, &registry, step);
            assert_eq!(
                engine.committed().players[1].battle.len(),
                usize::from(security)
            );
            assert!(!engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::Deleted {
                    cause: Cause::Effect,
                    ..
                }
            )));
        }
    }
    #[test]
    fn double_ko_and_nonbattle_deletion_have_no_retaliation_target() {
        let registry = crate::card_registry();
        let mut equal = game();
        equal.players[0].battle = vec![inst(1, &[CARD.number, "BT3-085"])];
        let mut target = inst(2, &["ST5-07"]);
        target.suspended = true;
        equal.players[1].battle = vec![target];
        let mut engine = Engine::new(equal, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: AttackTargetData::Digimon(2),
            },
        );
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[0].battle.is_empty());
        assert!(engine.committed().players[1].battle.is_empty());
        assert!(!engine.events().iter().any(|event| matches!(
            event,
            ClientEvent::Deleted {
                cause: Cause::Effect,
                ..
            }
        )));
        let mut effect = game();
        effect.players[0].battle = vec![inst(1, &[CARD.number, "BT3-085"])];
        effect.players[0].hand = vec!["BT7-107".into()];
        effect.players[1].battle = vec![inst(2, &["ST1-03"])];
        let mut engine = Engine::new(effect, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[1].battle.len(), 1);
        assert_eq!(
            engine
                .events()
                .iter()
                .filter(|event| matches!(event, ClientEvent::Deleted { .. }))
                .count(),
            1,
            "only the option sacrifice deletes"
        );
    }
}
