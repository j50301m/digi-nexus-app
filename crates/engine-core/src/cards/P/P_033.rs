//! P-033 Sunarizamon（スナリザモン） — Black Digimon, Lv.3, DP 2000, play 3.
//! Rookie / Virus / 爬虫類型.
//! Digivolve: Black Lv.2, cost 0.
//! Effect: [Your Turn] All of your black Digimon with 13000 DP or more gain ＜Piercing＞. (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would.)
//! 【自分のターン】黒のDP13000以上の自分のデジモン全ては≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）を得る。
//! Inherited: [Your Turn] While this Digimon is black and has 13000 DP or more, this Digimon gains ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! 【自分のターン】このデジモンが黒のDP13000以上の間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックする枚数+1）を得る。
//! Security: none.

use crate::cards::prelude::*;

fn black_thirteen_thousand(ctx: &PersistentCtx) -> bool {
    ctx.this_card()
        .is_some_and(|card| card.has_color(Color::Black) && card.dp().at_least(13000))
}

pub static CARD: CardDef = CardDef {
    number: "P-033",
    name: "スナリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Rookie,
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::REPTILE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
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
                "[Your Turn] All of your black Digimon with 13000 DP or more gain ＜Piercing＞. (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would.)",
                "【自分のターン】黒のDP13000以上の自分のデジモン全ては≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）を得る。",
                "【我方回合】我方黑色DP值13000以上的數碼寶貝全體獲得《貫通》（此數碼寶貝進行攻擊的對戰階段只消滅對方數碼寶貝時，此數碼寶貝將進行確認安全區）。",
                "【我方的回合】我方所有DP13000或更高的黑色数码宝贝获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，此数码宝贝将判定安防卡牌）效果。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(1)],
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
                "[Your Turn] While this Digimon is black and has 13000 DP or more, this Digimon gains ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)",
                "【自分のターン】このデジモンが黒のDP13000以上の間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックする枚数+1）を得る。",
                "【我方回合】此數碼寶貝在黑色DP值13000以上時，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【我方的回合】此数码宝贝为黑色且DP13000或更高的期间，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::RecipientKeywordConditional {
                condition: black_thirteen_thousand,
                grants: &[Property::Piercing],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::RecipientKeywordConditional {
                condition: black_thirteen_thousand,
                grants: &[Property::SecurityAttack(1)],
            },
        },
    ],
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
    fn attack_dp_crossing_thirteen_thousand_immediately_grants_piercing_and_inherited_check_q4145_q4146()
     {
        let registry = crate::card_registry();
        for inherited in [false, true] {
            let mut game = game();
            let stack = if inherited {
                vec!["BT1-001", CARD.number, "ST5-13"]
            } else {
                vec!["BT1-001", "ST5-13"]
            };
            game.players[0].battle = vec![inst(1, &stack), inst(2, &[CARD.number])];
            let mut target = inst(3, &["ST1-03"]);
            target.suspended = true;
            game.players[1].battle = vec![target];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                crate::player_view(engine.committed(), 0, &registry)
                    .unwrap()
                    .players[0]
                    .battle[0]
                    .effective_dp,
                Some(12000)
            );
            assert!(!crate::has_keyword(
                engine.committed(),
                &registry,
                1,
                Property::Piercing
            ));
            let step = act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Digimon(3),
                },
            );
            finish(&mut engine, &registry, step);
            assert_eq!(
                crate::player_view(engine.committed(), 0, &registry)
                    .unwrap()
                    .players[0]
                    .battle[0]
                    .effective_dp,
                Some(13000)
            );
            assert!(engine.committed().players[1].battle.is_empty());
            assert_eq!(
                engine.committed().players[1].security.len(),
                if inherited { 2 } else { 3 }
            );
        }
    }
    #[test]
    fn wrong_colour_and_below_threshold_do_not_pierce_after_a_real_battle_win() {
        let registry = crate::card_registry();
        for top in ["BT1-084", "ST5-13"] {
            let mut game = game();
            game.players[0].battle = vec![inst(1, &[CARD.number, top]), inst(2, &[CARD.number])];
            let mut target = inst(3, &["ST1-03"]);
            target.suspended = true;
            game.players[1].battle = vec![target];
            let mut engine = Engine::new(game, &registry);
            let step = act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Digimon(3),
                },
            );
            finish(&mut engine, &registry, step);
            assert!(engine.committed().players[1].battle.is_empty());
            assert_eq!(engine.committed().players[1].security.len(), 5);
            assert!(!crate::has_keyword(
                engine.committed(),
                &registry,
                1,
                Property::Piercing
            ));
        }
    }
    #[test]
    fn security_de_digivolution_drops_dp_and_stops_the_inherited_extra_check_q4147() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number, "ST5-10", "BT7-066"])];
        game.players[1].security = vec!["ST1-03".into(), "ST5-15".into()];
        let mut engine = Engine::new(game, &registry);
        let mut step = act(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: AttackTargetData::Player,
            },
        );
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected security peel {other:?}"),
            };
            step = answer(&mut engine, &registry, raw);
        }
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec![CARD.number, "ST5-10"]
        );
        assert_eq!(
            crate::player_view(engine.committed(), 0, &registry)
                .unwrap()
                .players[0]
                .battle[0]
                .effective_dp,
            Some(9000)
        );
        assert_eq!(engine.committed().players[1].security.len(), 1);
        assert_eq!(
            engine
                .events()
                .iter()
                .filter(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
                .count(),
            1
        );
    }
    #[test]
    fn both_persistent_boxes_stop_on_actual_opponent_turn() {
        let registry = crate::card_registry();
        let mut game = game();
        game.players[0].battle = vec![inst(1, &[CARD.number, "BT7-066"]), inst(2, &[CARD.number])];
        let mut engine = Engine::new(game, &registry);
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Piercing
        ));
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::SecurityAttack(1)
        ));
        let step = act(&mut engine, &registry, Action::Pass);
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().turn, 1);
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Piercing
        ));
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::SecurityAttack(1)
        ));
    }
}
