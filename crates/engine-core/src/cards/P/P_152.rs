//! P-152 Shoutmon + Dorulu Cannon / シャウトモン+ドルルキャノン — digimon; colors: red, yellow.
//! Lv: 3; DP: 4000; play/use: 5; form: Rookie; attribute: Data.
//! Traits: 強化型/クロスハート.
//! 進化条件1: 赤黄 Lv.2から1.
//! [特殊進化] 〔進化〕登場コスト4以下の「シャウトモン」/「ドルルモン」:コスト0
//! [効果] 【アタック時】ターン終了まで、相手のデジモン1体をDP-2000。その後、このデジモンの進化元から、特徴に「クロスハート」を持つデジモンカード1枚を自分のテイマー1体の下に置くことで、DP3000以下の相手のデジモン1体を消滅させる。
//! [効果] 〈ルール〉名称:「シャウトモン」/「ドルルモン」としても扱う。
//! [特殊登場] デジクロス-1:「シャウトモン」×「ドルルモン」
//! Q&A: Q4267.

use crate::card_query::catalog::p_152 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_152::*;

static ATTACK: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PROMPT)?
            .into_iter()
            .map(|iid| Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            })
            .collect())
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_PROMPT),
        payment: CostPlan::One(CostPart::PlaceSelfDigivolutionUnderTamer {
            count: 1,
            accept: |d| d.is_digimon_card() && d.matches_trait(&query::XROS),
            prompt: &CARD_PROMPT,
            host_prompt: &HOST_PROMPT,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(
                match ctx.pick_digimon_prompt(
                    Filter::opponent_digimon()
                        .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
                    false,
                    &DELETE_PROMPT,
                )? {
                    Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
                    None => Outcome::Nothing,
                },
            )
        }),
    }),
};
pub static CARD: CardDef = CardDef {
    number: "P-152",
    name: "シャウトモン+ドルルキャノン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    form: Form::Rookie,
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::ENHANCEMENT, TypeTrait::XROS_HEART],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("シャウトモン"),
            source_play_cost: Some(PlayCostBound::AtMost(4)),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ドルルモン"),
            source_play_cost: Some(PlayCostBound::AtMost(4)),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] 1 of your opponent's Digimon gets -2000 DP for the turn. Then, by placing 1 Digimon card with the [Xros Heart] trait from this Digimon's digivolution cards under 1 of your Tamers, delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【アタック時】ターン終了まで、相手のデジモン1体をDP-2000。その後、このデジモンの進化元から、特徴に「クロスハート」を持つデジモンカード1枚を自分のテイマー1体の下に置くことで、DP3000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】在回合結束前，對方1隻數碼寶貝的DP值-2000。之後，從此數碼寶貝的進化元中，將1張擁有「Xros Heart」特徵的數碼寶貝卡放置在我方1隻馴獸師下面，並消滅對方1隻DP值3000以下的數碼寶貝。",
            "【攻击时】直到回合结束为止，对方的1只数码宝贝DP-2000。此后，可从此数码宝贝的进化源中，将1张拥有“Xros Heart”特征的数码宝贝卡牌置于我方1张驯兽师下方，并消灭对方1只DP不高于3000的数码宝贝。\n",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ATTACK,
        },
    )],
    also_named: &["シャウトモン", "ドルルモン"],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ドルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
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
    fn attack_reduces_dp_before_paying_a_real_under_card_and_deleting_a_post_reduction_target() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle = vec![
            instance(1, &["BT10-008", "P-152"], false),
            instance(2, &["BT1-085"], false),
        ];
        game.players[1]
            .battle
            .push(instance(10, &["ST1-05"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Iids(vec![10]),
                Answer::Indices(vec![0, 1]),
                Answer::Iids(vec![10]),
            ],
        );
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["P-152"]
        );
        assert_eq!(
            engine.committed().players[0].battle[1].stack(),
            vec!["BT10-008", "BT1-085"]
        );
    }
    #[test]
    fn no_tamer_or_non_xros_heart_source_leaves_the_independent_dp_reduction_intact() {
        let registry = registry();
        for tamer in [false, true] {
            let mut game = board();
            game.players[0].battle.push(instance(
                1,
                if tamer {
                    &["ST5-02", "P-152"]
                } else {
                    &["BT10-008", "P-152"]
                },
                false,
            ));
            if tamer {
                game.players[0]
                    .battle
                    .push(instance(2, &["BT1-085"], false));
            }
            game.players[1]
                .battle
                .push(instance(10, &["ST1-05"], false));
            let mut engine = Engine::new(game, &registry);
            scripted(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                &[Answer::Iids(vec![10])],
            );
            assert_eq!(crate::effective_dp(engine.committed(), &registry, 10), 3000);
            assert_eq!(engine.committed().players[0].battle[0].stack().len(), 2);
        }
    }
    #[test]
    fn digixros_uses_the_two_exact_names_and_special_evolution_costs_zero() {
        let registry = registry();
        let mut game = board();
        game.players[0].hand = vec!["P-152".into(), "BT10-008".into(), "BT10-034".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![],
            },
            &[Answer::Indices(vec![0, 1])],
        );
        assert_eq!(engine.committed().memory, 7);
        let top = &engine.committed().players[0].battle[0];
        assert_eq!(top.stack().len(), 3);
        assert!(top.stack().iter().any(|card| card == "BT10-008"));
        assert!(top.stack().iter().any(|card| card == "BT10-034"));
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT10-008"], false));
        game.players[0].hand = vec!["P-152".into()];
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
            vec!["BT10-008", "P-152"]
        );
    }
    #[test]
    fn decline_keeps_the_self_digivolution_card_and_the_prior_dp_reduction() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle = vec![
            instance(1, &["BT10-008", "P-152"], false),
            instance(2, &["BT1-085"], false),
        ];
        game.players[1]
            .battle
            .push(instance(10, &["ST1-05"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10]), Answer::Optional(None)],
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["BT10-008", "P-152"]
        );
        assert_eq!(
            engine.committed().players[0].battle[1].stack(),
            vec!["BT1-085"]
        );
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 10), 3000);
        assert_eq!(engine.committed().players[1].battle.len(), 1);
    }
    #[test]
    fn a_face_down_self_source_has_no_xros_heart_information_and_cannot_pay() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle = vec![
            instance(1, &["P-152"], false).with_facedown_digivolution(vec!["BT10-008".into()]),
            instance(2, &["BT1-085"], false),
        ];
        game.players[1]
            .battle
            .push(instance(10, &["ST1-05"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        assert_eq!(engine.committed().players[0].battle[0].stack().len(), 2);
        assert_eq!(
            engine.committed().players[0].battle[1].stack(),
            vec!["BT1-085"]
        );
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 10), 3000);
        assert_eq!(engine.committed().players[1].battle.len(), 1);
    }
}
