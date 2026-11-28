//! P-016 Diaboromon（ディアボロモン） — Black Digimon, Lv.6, DP 11000, play cost 11.
//! Mega / Unknown / 種族不明.
//! Digivolve: Black Lv.5, cost 3.
//! Effect: [Your Turn] For each [Diaboromon] you have in play, this Digimon gets ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! 【自分のターン】自分の「ディアボロモン」1体ごとに、このデジモンは≪セキュリティアタック+1≫を得る。
//! Inherited: none
//! none
//! Security: none
//! none

use crate::card_query::catalog::p_016 as query;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-016",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Mega,
    attribute: Attribute::Unknown,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[TypeTrait::UNIDENTIFIED],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Persistent(0)],
        id: "main-1",
        registrations: &[],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] For each [Diaboromon] you have in play, this Digimon gets ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)",
            "【自分のターン】自分の「ディアボロモン」1体ごとに、このデジモンは≪セキュリティアタック+1≫を得る。",
            "【我方回合】我方每有1隻「超惡魔獸」，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
            "【我方的回合】我方的场上每存在1只“超恶魔兽”，此数码宝贝获得《安防攻击+1》(此数码宝贝判定安防卡牌的张数+1)效果。",
        ),
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |ctx| {
                ctx.count_battle(Side::Yours, |instance| {
                    ctx.game
                        .live_field_top(ctx.registry, &instance.iid())
                        .is_some_and(|card| card.is_digimon() && query::DIABOROMON.matches(&card))
                })
                .nonzero()
            },
            grants: &[CountedModifier::SecurityAttack(1)],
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
    fn counts_itself_and_real_created_token_and_recomputes_after_token_deletion() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![
            inst(1, &[CARD.number]),
            inst(2, &["BT2-082"]),
            inst(4, &[CARD.number]),
            inst(5, &["ST6-14"]),
        ];
        game.players[0].hand = vec!["BT7-107".into()];
        game.players[0].security = vec!["ST1-03".into(); 20];
        game.players[1].security = vec!["ST1-03".into(); 20];
        let mut engine = Engine::new(game, &registry);
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 2,
                target: AttackTargetData::Player,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().players[0].battle.len(), 5);
        let token = engine.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token"))
            .unwrap()
            .iid;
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
            engine.committed().players[1].security.len(),
            14,
            "one creator check plus five counted checks"
        );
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
        let step = answer(&mut engine, &registry, Answer::Iids(vec![token]));
        finish(&mut engine, &registry, step);
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == token)
        );
        let step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 4,
                target: AttackTargetData::Player,
            },
        );
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[1].security.len(),
            10,
            "token gone means four checks from three own Diaboromon"
        );
    }
    #[test]
    fn opponent_names_and_breeding_copies_do_not_add_checks() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number])];
        game.players[0].breeding = vec![inst(2, &[CARD.number])];
        game.players[1].battle = vec![inst(3, &[CARD.number])];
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
            engine.committed().players[1].security.len(),
            3,
            "only itself gives one extra check"
        );
    }
}
