//! BT26-103 ユピテルモン：ラースモード — Digimon / Yellow・Red・Black / Lv.7 / DP16000 / play16.
//! Form: 究極体. Attribute: ワクチン種. Traits: 神人型／オリンポス十二神／イリアス／TS.
//! Digivolve: Yellow・Red・Black Lv.6: cost6.
//! [特殊進化] 〔進化〕特徴「オリンポス十二神」を持つLv.6:コスト5
//! [効果]
//! ≪貫通≫≪再起動≫≪ブロッカー≫≪継承《「ユピテルモン」》≫（このデジモンの進化元の指定のカードのうち最も上にある1枚の≪継承≫以外の効果全てを得る）
//! 〖進化時〗〖カウンター〗[ターン1回]自分のセキュリティを上から1枚破棄し、≪リカバリー+2≫。
//! 〖お互いのターン〗[ターン1回]セキュリティが減ったとき、相手のターン終了まで、相手のデジモン1体をDP-15000。
//! Inherited: none. Security: none.
//! Q7187: one Counter per attack. Q7188: recovery still applies with zero security.
//! Q7189: security's immediate processing precedes pending security-loss observers.

use crate::card_query::catalog::bt26_103::JUPITERMON;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_103::DP_PICK;

static RECOVERY: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| {
        Ok(Outcome::Sequence(vec![
            Op::TrashSecurityTop {
                player: ctx.controller,
                n: 1,
            },
            Op::ToSecurityFromDeck {
                player: ctx.controller,
                n: 2,
            },
        ]))
    },
};

pub static CARD: CardDef = CardDef {
    number: "BT26-103",
    name: "ユピテルモン：ラースモード",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["オリンポス十二神"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Piercing,
        Property::Reboot,
        Property::Blocker,
        Property::Succession {
            name: &JUPITERMON,
            level: None,
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-recovery",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [Counter] [Once Per Turn]",
                "【進化時】【カウンター】[ターン1回]",
                "【進化時】【反擊】［每回合1次］",
                "【进化时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [Counter] [Once Per Turn] Trash your top security card and ＜Recovery +2＞.",
                "【進化時】【カウンター】[ターン1回]自分のセキュリティを上から1枚破棄し、≪リカバリー+2≫。",
                "【進化時】【反擊】［每回合1次］從我方安全區最上面廢除1張卡片、《復活+2》。",
                "【进化时】【反击】[每回合1次]丢弃我方安防区最上方的1张卡牌，并《恢复+2》。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-security-loss",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When security stacks are removed from, 1 of your opponent's Digimon gets -15000 DP until their turn ends.",
                "【お互いのターン】[ターン1回]セキュリティが減ったとき、相手のターン終了まで、相手のデジモン1体をDP-15000。",
                "【雙方回合】［每回合1次］安全區卡片減少時，在對方回合結束前，對方1隻數碼寶貝的DP值-15000。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，直到对方的回合结束为止，对方1只数码宝贝的DP-15000。",
            ),
        },
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "upper-review2",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Piercing＞ ＜Reboot＞ ＜Blocker＞",
                "≪貫通≫≪再起動≫≪ブロッカー≫",
                "《貫通》《再起動》《格擋》",
                "《贯通》《重启》《阻挡者》",
            ),
        },
    ],
    effects: &[
        RECOVERY.at(When::WhenDigivolving),
        RECOVERY.at(When::Counter),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    let Some(target) =
                        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::ModifyDp {
                        iid: target,
                        delta: -15000,
                        duration: until_their_turn_end(ctx),
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn game(security: usize) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 10;
        game.players[0].battle = vec![Instance::new(1, vec!["ST1-11".into()])];
        game.players[0].hand = vec!["BT26-103".into()];
        game.players[1].battle = vec![Instance::new(2, vec!["ST1-06".into()])];
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 12];
            player.security = vec![SecCard::down("ST1-03".into()); security];
        }
        game
    }

    fn recover(engine: &mut Engine<'_>, result: StepResult) -> StepResult {
        if result == StepResult::AwaitDecision
            && let DecisionKind::OrderCards { selected, .. } =
                engine.decision().unwrap().kind.selection_kind()
        {
            return engine.resume(Answer::Indices(selected.clone()));
        }
        result
    }

    #[test]
    fn zero_security_digivolving_still_recovers_two() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut engine = Engine::new(game(0), &registry);
        let result = engine.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(recover(&mut engine, result), StepResult::Idle);
        assert_eq!(
            engine.committed().players[0].security.len(),
            2,
            "Q7188: trashing is not a cost"
        );
        assert_eq!(
            engine.committed().players[0].deck.len(),
            9,
            "one evolution draw and two recovery"
        );
        assert_eq!(engine.committed().memory, 4);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("BT26-103")
        );
    }

    #[test]
    fn security_loss_targets_an_opponent_and_restores_the_same_pause() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut engine = Engine::new(game(1), &registry);
        assert_eq!(
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            recover(&mut engine, StepResult::AwaitDecision),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine
                .decision()
                .unwrap()
                .prompt
                .effect_ref
                .as_ref()
                .unwrap()
                .id,
            "main-security-loss"
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        assert_eq!(restored.decision(), engine.decision());
        assert_eq!(restored.resume(Answer::Iids(vec![2])), StepResult::Idle);
        assert_eq!(restored.committed().players[0].security.len(), 2);
        assert!(
            restored.committed().players[1].battle.is_empty(),
            "-15000 DP deletes the selected 5000 DP Digimon"
        );
        assert!(restored.events().iter().any(|event| matches!(event, ClientEvent::EffectActivated { source, effect_ref: Some(reference), .. } if source.card.as_deref() == Some("BT26-103") && reference.id == "main-security-loss")));
    }

    #[test]
    fn digivolving_spends_the_shared_counter_box() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut engine = Engine::new(game(0), &registry);
        let result = engine.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(recover(&mut engine, result), StepResult::Idle);
        let mut state = engine.committed().clone();
        state.turn = 1;
        state.memory = 0;
        let mut engine = Engine::new(state, &registry);
        let _ = engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        assert!(
            !engine
                .decision()
                .is_some_and(|decision| decision.prompt.counter_window),
            "same physical recovery box was already used this turn"
        );
    }

    #[test]
    fn counter_can_recover_with_no_security_and_is_once_per_attack() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut state = game(0);
        state.players[0].hand.clear();
        state.players[0].battle[0] = Instance::new(1, vec!["BT26-103".into()]);
        state.turn = 1;
        state.memory = 0;
        let mut engine = Engine::new(state, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(engine.decision().unwrap().prompt.counter_window);
        let mut result = engine.resume(Answer::Indices(vec![0]));
        for _ in 0..8 {
            if result == StepResult::Idle {
                break;
            }
            let decision = engine.decision().unwrap();
            assert!(
                !(decision.prompt.counter_window
                    && matches!(
                        decision.kind.selection_kind(),
                        DecisionKind::ChooseCards { .. }
                    )),
                "Q7187: no second Counter declaration"
            );
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } => Answer::Iids(vec![options[0]]),
                DecisionKind::ChooseMode { .. } => Answer::Number(0),
                DecisionKind::YesNo => Answer::Bool(true),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                other => panic!("unexpected decision {other:?}"),
            };
            result = engine.resume(answer);
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(engine.committed().players[0].security.len(), 2);
        assert_eq!(engine.events().iter().filter(|event| matches!(event, ClientEvent::EffectActivated { effect_ref: Some(reference), .. } if reference.id == "main-recovery")).count(), 1);
    }
}
