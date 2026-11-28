//! P-032 Palmon（パルモン） — Green Digimon, Lv.3, DP 2000, play 3.
//! Rookie / Data / 植物型.
//! Digivolve: Green Lv.2, cost 0.
//! Inherited: [Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞, 1 of your Digimon gains ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon) for the turn.
//! 【自分のターン】このデジモンが発揮した≪デジバースト≫でこのカードが破棄されたとき、このターンの間、自分のデジモン1体は≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。
//! Effect: none. Security: none.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_032::*;

pub static CARD: CardDef = CardDef {
    number: "P-032",
    name: "パルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Rookie,
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::VEGETATION],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞, 1 of your Digimon gains ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon) for the turn.",
            "【自分のターン】このデジモンが発揮した≪デジバースト≫でこのカードが破棄されたとき、このターンの間、自分のデジモン1体は≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。",
            "【我方回合】這張卡片因此數碼寶貝發揮的《數碼爆裂》而被廢除時，在這個回合，我方1隻數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）。",
            "【我方的回合】当此卡牌因此数码宝贝发动的《数码爆裂》效果而被丢弃时，本回合中，我方的1只数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::TrashedAsDigiBurstCost,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PICK)?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                    targets: vec![iid],
                    keyword: Kw::Jamming,
                    duration: Duration::ThisTurn,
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
    fn former_card_burst_trash_grants_chosen_other_digimon_real_security_survival() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![
            inst(1, &[CARD.number, "ST4-04", "P-025"]),
            inst(2, &["ST1-03"]),
        ];
        game.players[1].security = vec!["ST1-10".into()];
        let mut engine = Engine::new(game, &registry);
        let mut step = act(&mut engine, &registry, Action::ActivateMain { iid: 1 });
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let own = decision.prompt.inherited_from.as_deref() == Some(CARD.number)
                || decision.prompt.source.as_deref() == Some(CARD.number);
            let raw = match decision.kind.selection_kind() {
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0, 1]),
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![if own { 2 } else { 1 }]),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected former-card trigger {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|c| c == CARD.number)
        );
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            2,
            Property::Jamming
        ));
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Jamming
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
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2)
        );
        assert!(engine.committed().players[1].security.is_empty());
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            2,
            Property::Jamming
        ));
    }
    #[test]
    fn ordinary_nonburst_effect_trash_and_whole_pile_disposal_do_not_trigger() {
        // Synthetic non-Burst Main isolates the event distinction on the controller's own turn.
        static NONBURST: CardDef = CardDef {
            number: "T-P32-NONBURST",
            name: "NonBurst control",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(match ctx.self_iid.clone() {
                            Some(iid) => Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                                iid,
                                count: Declared::Fixed(1),
                            }]),
                            None => Outcome::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.push(&NONBURST);
        let registry = Registry::new(cards);
        let mut ordinary = game();
        ordinary.players[0].battle = vec![
            inst(1, &[CARD.number, NONBURST.number]),
            inst(2, &["ST1-03"]),
        ];
        let mut engine = Engine::new(ordinary, &registry);
        let step = act(&mut engine, &registry, Action::ActivateMain { iid: 1 });
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[0].trash[0], CARD.number);
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            2,
            Property::Jamming
        ));
        let mut disposal = game();
        disposal.players[0].battle = vec![
            inst(1, &[CARD.number, "P-025"]),
            inst(2, &["ST1-03"]),
            inst(3, &["BT3-096"]),
        ];
        disposal.players[0].hand = vec!["BT7-107".into()];
        let mut engine = Engine::new(disposal, &registry);
        assert_eq!(
            act(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }
            ),
            StepResult::AwaitDecision
        );
        let step = answer(&mut engine, &registry, Answer::Iids(vec![1]));
        finish(&mut engine, &registry, step);
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            2,
            Property::Jamming
        ));
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|c| c == CARD.number)
        );
    }
}
