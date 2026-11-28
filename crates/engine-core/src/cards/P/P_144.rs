//! P-144 Gotsumon (X Antibody) / ゴツモンX抗体 — digimon; colors: black.
//! Lv: 3; DP: 4000; play/use: 4; form: Rookie; attribute: Data.
//! Traits: 鉱石型/X抗体.
//! 進化条件1: 黒 Lv.2から0.
//! [特殊進化] 〔進化〕「ゴツモン」:コスト0
//! [効果] ≪ブロッカー≫
//! [効果] 【自分のターン】進化元に「ゴツモン」/「X抗体」がないこのデジモンはアタックできない。
//! [効果] 【相手のターン】[ターンに1回]アタックの対象が変更されたとき、≪ブロッカー≫を持つ自分のデジモン1体をアクティブにできる。
//! [進化元効果] 【お互いのターン】≪ブロッカー≫を持つ自分のデジモン全てをDP+1000。
//! Q&A: Q4259.

use crate::card_query::catalog::p_144 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_144::*;

fn restricted(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|i| {
        !i.under_cards(pctx.registry)
            .any(|(_, d)| d.matches_name(&query::GOTSU) || d.matches_name(&query::X))
    })
}
fn blocker(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.has_keyword(Property::Blocker)
}
fn ready(ctx: &ActivationCtx) -> RunResult {
    let candidates = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.has_keyword(iid, Property::Blocker))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&READY_PROMPT, |ctx| {
        Ok(ops_or_nothing(
            ctx.pick_from_iids_prompt(candidates, 1, 1, &TARGET_PROMPT)?
                .into_iter()
                .map(|iid| Op::Unsuspend { iid })
                .collect(),
        ))
    })
    .map(|picked| picked.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "P-144",
    name: "ゴツモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Rookie,
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::ROCK, TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ゴツモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-ready",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When the attack target is switched, you may unsuspend 1 of your Digimon with ＜Blocker＞.",
                "【相手のターン】[ターンに1回]アタックの対象が変更されたとき、≪ブロッカー≫を持つ自分のデジモン1体をアクティブにできる。",
                "【對方回合】［每回合1次］攻擊對象變更時，我方1隻持有《格擋》數碼寶貝可置為活動狀態。",
                "【对方的回合】[每回合1次]当攻击对象被变更时，可以将我方1只拥有《阻挡者》效果的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-restriction",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon without [Gotsumon] or [X Antibody] in its digivolution cards can't attack.",
                "【自分のターン】進化元に「ゴツモン」/「X抗体」がないこのデジモンはアタックできない。",
                "【我方回合】進化元中沒有「礦石獸」/「X抗體」的此數碼寶貝無法攻擊。",
                "【我方的回合】进化源中没有“矿石兽”/“X抗体”的此数码宝贝无法进行攻击。\n",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(1)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] All of your Digimon with ＜Blocker＞ get +1000 DP.",
                "【お互いのターン】≪ブロッカー≫を持つ自分のデジモン全てをDP+1000。",
                "【雙方回合】我方持有《格擋》的數碼寶貝全體DP值+1000。",
                "【双方的回合】我方所有拥有《阻挡者》效果的数码宝贝DP+1000。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::TargetSwitched,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| ready(ctx),
        },
    )],
    properties: &[Property::Blocker],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: restricted,
                grants: &[Modifier::Restrict(Restriction::Attack)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::YourMatching(blocker),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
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
    fn only_the_named_gotsumon_or_x_antibody_source_releases_the_attack_lock() {
        let registry = registry();
        for source in [None, Some("BT2-054"), Some("BT9-109"), Some("BT9-050")] {
            let mut game = board();
            let mut stack = Vec::new();
            if let Some(source) = source {
                stack.push(source);
            }
            stack.push("P-144");
            game.players[0].battle.push(instance(1, &stack, false));
            let attacks =
                crate::legal_actions(&game, &registry)
                    .unwrap()
                    .contains(&Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    });
            assert_eq!(
                attacks,
                matches!(source, Some("BT2-054" | "BT9-109")),
                "an X Antibody trait is not a card named X Antibody"
            );
        }
    }
    #[test]
    fn buster_dives_real_effect_attack_respects_the_named_source_lock() {
        let registry = registry();
        for source in [None, Some("BT2-054"), Some("BT9-109"), Some("BT9-050")] {
            let allowed = matches!(source, Some("BT2-054" | "BT9-109"));
            let mut game = board();
            let mut stack = source.into_iter().collect::<Vec<_>>();
            stack.push("P-144");
            game.players[0].battle.push(instance(1, &stack, false));
            game.players[0].breeding = vec![instance(2, &["ST4-04"], false)];
            game.players[0].hand = vec!["BT11-104".into()];
            game.players[1].battle.push(instance(10, &["ST1-03"], true));
            let mut engine = Engine::new(game, &registry);
            let action = Action::UseOption {
                player: 0,
                hand_idx: 0,
            };
            assert_eq!(
                input(&mut engine, &registry, Ok(action.clone())),
                StepResult::AwaitDecision
            );
            let decision = engine.decision().unwrap();
            assert_eq!(decision.chooser, 0);
            match decision.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![1]),
                other => panic!("expected Buster Dive boost target, got {other:?}"),
            }
            let step = answer(&mut engine, &registry, Answer::Iids(vec![1]));
            if allowed {
                assert_eq!(step, StepResult::AwaitDecision);
                let decision = engine.decision().unwrap();
                assert_eq!(decision.chooser, 0);
                match decision.kind.selection_kind() {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        assert_eq!(options, &vec![10]);
                    }
                    other => panic!("expected the real optional attack target, got {other:?}"),
                }
                assert_eq!(
                    answer(&mut engine, &registry, Answer::Iids(vec![10])),
                    StepResult::Idle
                );
            } else {
                assert_eq!(step, StepResult::Idle, "the lock withholds the attack");
            }
            let committed = engine.committed();
            assert_eq!(committed.memory, 6);
            assert_eq!(committed.players[0].hand.len(), 0);
            assert_eq!(crate::effective_dp(committed, &registry, 1), 9000);
            assert_eq!(
                committed.players[0].battle[0].suspended, allowed,
                "only the named-source carrier actually attacks"
            );
            assert_eq!(committed.players[1].battle.len(), usize::from(!allowed));
            assert_eq!(
                engine
                    .events()
                    .iter()
                    .filter(|event| matches!(event, ClientEvent::AttackDeclared { .. }))
                    .count(),
                usize::from(allowed)
            );
            assert_eq!(engine.completed_steps().len(), 1);
            assert_eq!(engine.completed_steps()[0].action, Some(action));
        }
    }
    #[test]
    fn two_inherited_sources_let_another_blocker_win_a_real_battle() {
        let registry = registry();
        for inherited in [false, true] {
            let mut game = board();
            game.turn = 1;
            game.memory = -10;
            let source_stack: &[&str] = if inherited {
                &["P-144", "ST5-08"]
            } else {
                &["ST5-08"]
            };
            game.players[0].battle = vec![
                instance(1, source_stack, true),
                instance(2, source_stack, true),
                instance(3, &["ST5-08"], false),
            ];
            game.players[1]
                .battle
                .push(instance(10, &["ST1-06"], false));
            let mut engine = Engine::new(game, &registry);
            let action = Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            };
            assert_eq!(
                input(&mut engine, &registry, Ok(action.clone())),
                StepResult::AwaitDecision
            );
            let decision = engine.decision().unwrap();
            assert_eq!(decision.chooser, 0);
            match decision.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![3]),
                other => panic!("expected the one active blocker, got {other:?}"),
            }
            assert_eq!(
                answer(&mut engine, &registry, Answer::Iids(vec![3])),
                StepResult::Idle
            );
            let committed = engine.committed();
            assert_eq!(
                committed.players[0].battle.iter().any(|host| host.iid == 3),
                inherited,
                "the other blocker wins at 7000 DP and loses at 5000 DP"
            );
            assert_eq!(
                committed.players[1]
                    .battle
                    .iter()
                    .any(|host| host.iid == 10),
                !inherited,
                "the opponent blocker receives no inherited DP bonus"
            );
            assert_eq!(committed.players[0].security.len(), 6);
            assert_eq!(
                committed.players[0].battle.len(),
                2 + usize::from(inherited)
            );
            assert_eq!(engine.completed_steps().len(), 1);
            assert_eq!(engine.completed_steps()[0].action, Some(action));
        }
    }
    #[test]
    fn opponents_block_switch_can_ready_another_blocker_and_inherited_dp_reaches_all_blockers() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![
            instance(1, &["P-144"], true),
            instance(2, &["ST5-08"], false),
        ];
        game.players[1]
            .battle
            .push(instance(10, &["ST1-11"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2]), Answer::Iids(vec![1])],
        );
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        );
        let mut game = board();
        game.players[0].battle = vec![
            instance(1, &["P-144", "ST5-08"], false),
            instance(2, &["ST5-08"], false),
            instance(3, &["ST1-03"], false),
        ];
        assert_eq!(crate::effective_dp(&game, &registry, 1), 6000);
        assert_eq!(crate::effective_dp(&game, &registry, 2), 6000);
        assert_eq!(crate::effective_dp(&game, &registry, 3), 2000);
    }
    #[test]
    fn the_exact_gotsumon_special_line_costs_zero_and_draws_once() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT2-054"], false));
        game.players[0].hand = vec!["P-144".into()];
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
        assert_eq!(engine.committed().memory, 10);
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["BT2-054", "P-144"]
        );
        assert_eq!(engine.committed().players[0].hand.len(), 1);
    }
}
