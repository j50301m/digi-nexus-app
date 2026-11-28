//! P-031 Gatomon（テイルモン） — Yellow Digimon, Lv.4, DP 5000, play 6.
//! Champion / Vaccine / 聖獣型.
//! Digivolve: Yellow Lv.3, cost 2.
//! Effect: [Opponent's Turn] While you have a purple Digimon in play, this Digimon gains ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)[On Play] If you have 3 or fewer security cards, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)
//! 【相手のターン】紫の自分のデジモンがいる間、このデジモンは≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）を得る。【登場時】自分のセキュリティが3枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。
//! Inherited: none. Security: none.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-031",
    name: "テイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    traits: &[TypeTrait::HOLY_BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-blocker",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] While you have a purple Digimon in play, this Digimon gains ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "【相手のターン】紫の自分のデジモンがいる間、このデジモンは≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）を得る。",
                "【對方回合】場上存在我方紫色的數碼寶貝時，此數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）。",
                "【对方的回合】我方场上存在紫色数码宝贝的期间，此数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-play",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If you have 3 or fewer security cards, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【登場時】自分のセキュリティが3枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【登場時】我方安全區有3張卡片以下時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【登场时】当我方持有的安防卡牌不多于3张时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(if ctx.game.security_len(ctx.controller) <= 3 {
                    Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }])
                } else {
                    Outcome::Nothing
                })
            },
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                ctx.game.battle(ctx.controller).any(|instance| {
                    ctx.game
                        .live_field_top(ctx.registry, &instance.iid())
                        .is_some_and(|card| card.is_digimon() && card.has_color(Color::Purple))
                })
            },
            grants: &[Modifier::Keyword(Property::Blocker)],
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
    fn recovery_three_security_boundary_but_not_four() {
        let registry = crate::card_registry();
        for security in [3, 4] {
            let mut game = game();
            game.players[0].security = vec!["ST1-03".into(); security];
            game.players[0].hand = vec![CARD.number.into()];
            let mut engine = Engine::new(game, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            finish(&mut engine, &registry, step);
            assert_eq!(engine.committed().players[0].security.len(), 4);
            assert_eq!(
                engine.committed().players[0].deck.len(),
                if security == 3 { 11 } else { 12 }
            );
        }
    }
    #[test]
    fn real_block_requires_own_purple_digimon_and_opponent_turn() {
        let registry = crate::card_registry();
        let mut game = game();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &["ST6-02"])];
        game.players[1].battle = vec![inst(3, &["ST1-03"])];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 3,
                    target: AttackTargetData::Player
                }
            ),
            StepResult::AwaitDecision
        );
        let step = answer(&mut engine, &registry, Answer::Iids(vec![1]));
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[0].battle[0].suspended);
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(engine.committed().players[0].security.len(), 5);
        assert!(
            engine
                .events()
                .iter()
                .any(|e| matches!(e, ClientEvent::Blocked { .. }))
        );
    }
    #[test]
    fn when_attacking_deletion_removes_blocker_before_reaction_q4144() {
        let registry = crate::card_registry();
        let mut game = game();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &["ST6-02"])];
        game.players[1].battle = vec![inst(3, &["BT3-017"])];
        let mut engine = Engine::new(game, &registry);
        let mut step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 3,
                target: AttackTargetData::Player,
            },
        );
        for _ in 0..16 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    assert!(
                        !options.contains(&1),
                        "Blocker must be gone after purple deletion"
                    );
                    Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                }
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected Q4144 {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(engine.committed().players[0].battle[0].iid, 1);
        assert_eq!(engine.committed().players[0].security.len(), 4);
        assert!(
            !engine
                .events()
                .iter()
                .any(|e| matches!(e, ClientEvent::Blocked { .. }))
        );
    }
    #[test]
    fn purple_tamer_does_not_satisfy_digimon_condition() {
        let registry = crate::card_registry();
        let mut game = game();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![inst(1, &[CARD.number]), inst(2, &["ST6-14"])];
        game.players[1].battle = vec![inst(3, &["ST1-03"])];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 3,
                target: AttackTargetData::Player,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[0].security.len(), 4);
        assert!(
            !engine
                .events()
                .iter()
                .any(|e| matches!(e, ClientEvent::Blocked { .. }))
        );
    }
}
