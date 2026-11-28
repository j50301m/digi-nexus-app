//! P-141 MameTyramon / マメティラモン — digimon; colors: black, green.
//! Lv: 5; DP: 6000; play/use: 6; form: Ultimate; attribute: Data.
//! Traits: 突然変異型/X抗体.
//! 進化条件1: 黒緑 Lv.4から4.
//! [特殊進化] 〔進化〕名称に「マメモン」/「ティラノモン」を含むLv.4:コスト3
//! [効果] ≪衝突≫≪ブロッカー≫
//! [効果] 【お互いのターン】[ターンに1回]相手のデジモンがレストしたとき、このデジモンをアクティブにできる。
//! [効果] ＜ルール＞名称:「マメモン」/「ティラノモン」を含むものとしても扱う。
//! [進化元効果] 【お互いのターン】[ターンに1回]相手のデジモンがレストしたとき、このデジモンをアクティブにできる。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_141::*;

fn opposing_suspended(ctx: &Ctx) -> bool {
    matches!(&ctx.event, Event::Suspended { members } if members.iter().any(|m| m.owner != ctx.controller && m.facts.is_digimon))
}
fn ready(ctx: &ActivationCtx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&READY_PROMPT)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}
pub static CARD: CardDef = CardDef {
    number: "P-141",
    name: "マメティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    form: Form::Ultimate,
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[TypeTrait::MUTANT, TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            name: Some("マメモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            name: Some("ティラノモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an opponent's Digimon becomes suspended, you may unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]相手のデジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an opponent's Digimon becomes suspended, you may unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]相手のデジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(opposing_suspended)),
                run: |ctx| ready(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(opposing_suspended)),
                run: |ctx| ready(ctx),
            },
        ),
    ],
    properties: &[Property::Collision, Property::Blocker],
    also_having: &["マメモン", "ティラノモン"],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input, instance};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 20];
            player.security = vec![SecCard::down("ST1-03".into()); 6];
        }
        game
    }
    fn scripted<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        action: Action,
        answers: &[Answer],
    ) {
        let mut step = input(engine, registry, Ok(action));
        let mut cursor = 0;
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine
                .decision()
                .expect("real public pause")
                .kind
                .selection_kind()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => {
                    let result = answers
                        .get(cursor)
                        .unwrap_or_else(|| {
                            panic!("missing scenario answer at {:?}", engine.decision())
                        })
                        .clone();
                    cursor += 1;
                    result
                }
            };
            step = answer(engine, registry, raw);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            cursor,
            answers.len(),
            "every declared answer reached a public pause"
        );
    }
    #[test]
    fn top_and_inherited_ready_only_when_an_opposing_digimon_actually_suspends() {
        let registry = registry();
        for inherited in [false, true] {
            let mut game = board();
            game.players[0].battle.push(instance(
                1,
                if inherited {
                    &["P-141", "ST4-11"]
                } else {
                    &["P-141"]
                },
                true,
            ));
            game.players[1]
                .battle
                .push(instance(10, &["ST1-03"], false));
            game.players[0].hand = vec!["ST4-15".into()];
            let mut engine = Engine::new(game, &registry);
            scripted(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                &[Answer::Iids(vec![10]), Answer::Bool(true)],
            );
            assert!(!engine.committed().players[0].battle[0].suspended);
            assert!(engine.committed().players[1].battle[0].suspended);
            assert_eq!(engine.committed().memory, 8);
        }
    }
    #[test]
    fn decline_and_already_rested_opponent_do_not_ready_the_host() {
        let registry = registry();
        for already_rested in [false, true] {
            let mut game = board();
            game.players[0].battle.push(instance(1, &["P-141"], true));
            game.players[1]
                .battle
                .push(instance(10, &["ST1-03"], already_rested));
            game.players[0].hand = vec!["ST4-15".into()];
            let mut engine = Engine::new(game, &registry);
            let answers = if already_rested {
                vec![Answer::Iids(vec![10])]
            } else {
                vec![Answer::Iids(vec![10]), Answer::Bool(false)]
            };
            scripted(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                &answers,
            );
            assert!(engine.committed().players[0].battle[0].suspended);
        }
    }
    #[test]
    fn inherited_and_top_collision_blocker_and_name_rules_are_live() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle.push(instance(1, &["P-141"], false));
        assert!(crate::has_keyword(&game, &registry, 1, Property::Collision));
        assert!(crate::has_keyword(&game, &registry, 1, Property::Blocker));
        assert!(crate::name_matches_contains(
            &game,
            &registry,
            1,
            "マメモン"
        ));
        assert!(crate::name_matches_contains(
            &game,
            &registry,
            1,
            "ティラノモン"
        ));
    }
    #[test]
    fn collision_forces_a_real_block_and_the_red_tyrannomon_special_line_costs_three() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle.push(instance(1, &["P-141"], false));
        game.players[1].battle = vec![
            instance(10, &["ST1-03"], false),
            instance(11, &["ST1-03"], false),
        ];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10]), Answer::Bool(false)],
        );
        assert_eq!(engine.committed().players[1].security.len(), 6);
        assert_eq!(
            engine.committed().players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![11]
        );
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT1-016"], false));
        game.players[0].hand = vec!["P-141".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(engine.committed().memory, 7);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["BT1-016", "P-141"]
        );
    }
}
