//! P-002 Biyomon（ピヨモン） — Red Digimon, Lv.3, DP 2000, play cost 3.
//! Rookie / Vaccine / ヒナ鳥型.
//! Digivolve: Red Lv.2, cost 0.
//! Effect: none
//! none
//! Inherited: [Your Turn] When this Digimon deletes one of your opponent's Digimon in battle and survives, trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! 【自分のターン】このデジモンがバトルで相手のデジモンだけを消滅させたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。
//! Security: none
//! none

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-002",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::BIRD],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
            "[Your Turn] When this Digimon deletes one of your opponent's Digimon in battle and survives, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】このデジモンがバトルで相手のデジモンだけを消滅させたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】此數碼寶貝在對戰中只消滅對方的數碼寶貝時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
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
    fn own_turn_surviving_battle_winner_draws_and_security_battle_does_not() {
        let registry = crate::card_registry();
        for security in [false, true] {
            let mut game = game();
            game.players[0].battle = vec![inst(1, &[CARD.number, "ST1-10"])];
            let mut enemy = inst(2, &["ST1-03"]);
            enemy.suspended = true;
            game.players[1].battle = vec![enemy];
            let mut engine = Engine::new(game, &registry);
            let target = if security {
                AttackTargetData::Player
            } else {
                AttackTargetData::Digimon(2)
            };
            let step = act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target,
                },
            );
            finish(&mut engine, &registry, step);
            assert_eq!(
                engine.committed().players[0].hand.len(),
                usize::from(!security)
            );
            assert_eq!(
                engine
                    .events()
                    .iter()
                    .filter(|event| matches!(event, ClientEvent::Drew { player: 0, n: 1 }))
                    .count(),
                usize::from(!security)
            );
            assert_eq!(engine.committed().players[0].battle.len(), 1);
        }
    }
    #[test]
    fn double_ko_losing_battle_and_top_card_do_not_draw() {
        let registry = crate::card_registry();
        for (stack, target) in [
            (&[CARD.number, "ST1-10"][..], "ST1-10"),
            (&[CARD.number, "ST1-06"][..], "ST1-10"),
            (&[CARD.number][..], "ST1-03"),
        ] {
            let mut game = game();
            game.players[0].battle = vec![inst(1, stack)];
            let mut enemy = inst(2, &[target]);
            enemy.suspended = true;
            game.players[1].battle = vec![enemy];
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
            assert!(engine.committed().players[0].hand.is_empty());
        }
    }
    #[test]
    fn opponent_turn_blocking_win_does_not_draw() {
        let registry = crate::card_registry();
        let mut game = game();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![inst(1, &[CARD.number, "ST5-08"])];
        game.players[1].battle = vec![inst(2, &["ST1-03"])];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 2,
                    target: AttackTargetData::Player
                }
            ),
            StepResult::AwaitDecision
        );
        let step = answer(&mut engine, &registry, Answer::Iids(vec![1]));
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[0].hand.is_empty());
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert!(engine.committed().players[1].battle.is_empty());
    }
}
