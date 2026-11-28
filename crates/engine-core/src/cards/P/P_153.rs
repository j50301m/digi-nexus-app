//! P-153 MagnaGarurumon / マグナガルルモン — digimon; colors: yellow, blue.
//! Lv: 6; DP: 12000; play/use: 12; form: Hybrid; attribute: Variable.
//! Traits: サイボーグ型.
//! 進化条件1: 黄青 Lv.5から4.
//! [特殊進化] 〔進化〕3色の「マグナガルルモン」:コスト2
//! [効果] ≪アーマー解除≫
//! [効果] 【進化時】Lv.3とLv.4とLv.5の相手のデジモン1体ずつを手札に戻す。
//! [効果] 【アタック終了時】このデジモンに重ねられているカードを上から1枚セキュリティの上に置くことで、このデジモン/テイマーをアクティブにする。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_153::*;

fn evolve(ctx: &Ctx) -> RunResult {
    let mut targets = Vec::new();
    for (level, prompt) in [
        (3, &LEVEL3_PROMPT),
        (4, &LEVEL4_PROMPT),
        (5, &LEVEL5_PROMPT),
    ] {
        if let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_level(level).max_level(level),
            false,
            prompt,
        )? {
            targets.push(iid);
        }
    }
    Ok(ops_or_nothing(
        Simultaneous::ReturnToHand { targets }.into_ops(),
    ))
}
static END: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TOP_PROMPT),
    payment: CostPlan::One(CostPart::FieldTopToSecurity {
        host: CostPlacementHost::This,
        bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(iid) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        if !top_card_def(ctx.game, ctx.registry, &iid)
            .is_some_and(|d| d.is_digimon() || d.is_tamer())
        {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "P-153",
    name: "マグナガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    form: Form::Hybrid,
    attribute: Attribute::Variable,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[TypeTrait::CYBORG],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-evolve",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Return 1 of your opponent's level 3, 1 of their level 4 and 1 of their level 5 Digimon to the hand.",
                "【進化時】Lv.3とLv.4とLv.5の相手のデジモン1体ずつを手札に戻す。",
                "【進化時】將對方Lv.3和Lv.4和Lv.5的數碼寶貝各1隻放回手牌。",
                "【进化时】将对方1只Lv.3的数码宝贝、1只Lv.4的数码宝贝和1只Lv.5的数码宝贝放回到其手牌中。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-ready",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] By placing this Digimon's top stacked card as the top security card, this Digimon or Tamer unsuspends.",
                "【アタック終了時】このデジモンに重ねられているカードを上から1枚セキュリティの上に置くことで、このデジモン/テイマーをアクティブにする。",
                "【攻擊結束時】將疊放在此數碼寶貝最上面的1張卡片放置在安全區上面，並將此數碼寶貝/馴獸師置為活動狀態。",
                "【攻击结束时】可将重叠在此数码宝贝最上方的1张卡牌置于安防区最上方，并将此数码宝贝/驯兽师转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| evolve(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END,
            },
        ),
    ],
    properties: &[Property::ArmorPurge],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("マグナガルルモン"),
        from_name_contains: None,
        from_pred: Some(|d| d.printed_colors().len() == 3),
        cost: 2,
        condition: |_| true,
    }],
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
    fn evolve_bounces_one_of_each_printed_level_and_leaves_level_six_in_place() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT10-037"], false));
        game.players[0].hand = vec!["P-153".into()];
        game.players[1].battle = vec![
            instance(10, &["ST1-03"], false),
            instance(11, &["ST1-05"], false),
            instance(12, &["ST1-09"], false),
            instance(13, &["ST1-11"], false),
        ];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]),
                Answer::Iids(vec![11]),
                Answer::Iids(vec![12]),
            ],
        );
        assert_eq!(
            engine.committed().players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![13]
        );
        assert_eq!(engine.committed().players[1].hand.len(), 3);
        assert_eq!(engine.committed().memory, 6);
    }
    #[test]
    fn the_three_color_magnagarurumon_special_line_pays_two_and_draws_once() {
        let registry = registry();
        let source = registry.get("BT18-042").unwrap();
        assert_eq!(source.name, CARD.name);
        assert_eq!(source.colors, &[Color::Yellow, Color::Purple, Color::Black]);
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT18-042"], false));
        game.players[0].hand = vec!["P-153".into()];
        let mut engine = Engine::new(game, &registry);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert_eq!(
            input(&mut engine, &registry, Ok(action.clone())),
            StepResult::Idle
        );
        let committed = engine.committed();
        assert_eq!(committed.memory, 8);
        assert_eq!(committed.players[0].battle[0].iid, 1);
        assert_eq!(
            committed.players[0].battle[0].stack(),
            vec!["BT18-042", "P-153"]
        );
        assert_eq!(committed.players[0].deck.len(), 19);
        assert_eq!(committed.players[0].hand.len(), 1);
        assert_eq!(committed.players[0].hand[0].number().as_str(), "ST1-03");
        assert_eq!(engine.completed_steps().len(), 1);
        assert_eq!(engine.completed_steps()[0].action, Some(action));
    }
    #[test]
    fn either_a_non_three_color_name_match_or_a_three_color_name_mismatch_is_rejected() {
        let registry = registry();
        for source in ["BT7-029", "P-153", "BT18-018"] {
            let definition = registry.get(source).unwrap();
            if source == "BT18-018" {
                assert_ne!(definition.name, CARD.name);
                assert_eq!(definition.colors.len(), 3);
            } else {
                assert_eq!(definition.name, CARD.name);
                assert_ne!(definition.colors.len(), 3);
            }
            let mut game = board();
            game.players[0].battle.push(instance(1, &[source], false));
            game.players[0].hand = vec!["P-153".into()];
            let mut engine = Engine::new(game, &registry);
            let forbidden = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                !crate::legal_actions(engine.game(), &registry)
                    .unwrap()
                    .contains(&forbidden),
                "the Lv.6 carrier must satisfy both the exact name and three-color conditions"
            );
            assert_eq!(
                input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 })
                ),
                StepResult::Idle
            );
            let committed = engine.committed();
            assert_eq!(committed.memory, -2);
            assert_eq!(committed.players[0].battle[0].stack(), vec![source]);
            assert_eq!(committed.players[0].battle.len(), 2);
            assert_eq!(committed.players[0].hand.len(), 0);
            assert_eq!(committed.players[0].deck.len(), 20);
        }
    }
    #[test]
    fn end_attack_security_payment_readies_the_remaining_digimon_or_tamer_in_the_same_instance() {
        let registry = registry();
        for base in ["ST10-04", "BT1-085"] {
            let mut game = board();
            game.players[0]
                .battle
                .push(instance(1, &[base, "P-153"], false));
            let mut engine = Engine::new(game, &registry);
            scripted(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                &[Answer::Bool(true)],
            );
            let host = &engine.committed().players[0].battle[0];
            assert_eq!(host.iid, 1);
            assert_eq!(host.stack(), vec![base]);
            assert!(!host.suspended);
            assert_eq!(
                engine.committed().players[0].security.last().unwrap().card,
                "P-153"
            );
            assert_eq!(engine.committed().players[0].security.len(), 7);
        }
    }
    #[test]
    fn decline_and_a_single_card_stack_neither_recover_nor_unsuspend() {
        let registry = registry();
        for under in [false, true] {
            let mut game = board();
            game.players[0].battle.push(instance(
                1,
                if under {
                    &["ST10-04", "P-153"]
                } else {
                    &["P-153"]
                },
                false,
            ));
            let mut engine = Engine::new(game, &registry);
            let answers = if under {
                vec![Answer::Bool(false)]
            } else {
                vec![]
            };
            scripted(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                &answers,
            );
            assert!(engine.committed().players[0].battle[0].suspended);
            assert_eq!(engine.committed().players[0].security.len(), 6);
            assert_eq!(
                engine.committed().players[0].battle[0].stack().len(),
                1 + usize::from(under)
            );
        }
    }
}
