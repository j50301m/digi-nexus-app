//! P-160 Tyrannomon (X Antibody) / ティラノモンX抗体 — digimon; colors: red, green.
//! Lv: 4; DP: 6000; play/use: 6; form: Champion; attribute: Data.
//! Traits: 恐竜型/X抗体.
//! 進化条件1: 赤緑 Lv.3から3.
//! [特殊進化] 〔進化〕名称に「ティラノモン」を含み、特徴に「X抗体」を持たないLv.4:コスト0
//! [効果] ≪突進≫
//! [効果] 【アタック時】このデジモンの進化元に名称に「ティラノモン」を含むカードか「X抗体」があるなら、このデジモンを手札の名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカードに支払う進化コスト-1で進化できる。
//! [進化元効果] ≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）
//! Q&A: Q4273, Q4274.

use crate::card_query::catalog::p_160 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_160::*;

fn qualifies(ctx: &Ctx) -> bool {
    ctx.self_iid
        .as_ref()
        .and_then(|iid| ctx.game.instance(iid))
        .is_some_and(|i| {
            i.under_cards(ctx.registry)
                .any(|(_, d)| d.matches_name(&query::TYRAN) || d.matches_name(&query::X))
        })
}
fn evolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let payment = Payment::PrintedCost { discount: 1 };
    let candidates = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::p_160::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| {
                d.is_digimon_card()
                    && (d.matches_name(&query::TYRAN) || d.matches_trait(&query::DINOSAUR))
            },
        )
        .into_iter()
        .filter(|index| ctx.printed_hand_digivolution_payment_allows(&me, *index, &payment))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVOLVE_PROMPT, |ctx| {
        let Some(hand_index) = ctx
            .pick_from_cards_prompt(
                candidates
                    .iter()
                    .filter_map(|index| ctx.game.own_hand().get(*index).cloned())
                    .collect(),
                1,
                1,
                &CARD_PROMPT,
            )?
            .first()
            .and_then(|index| candidates.get(*index))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment,
            requirements: crate::effect_evolution::catalog::p_160::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "P-160",
    name: "ティラノモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    form: Form::Champion,
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[TypeTrait::DINOSAUR, TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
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
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If a card with [Tyrannomon] in its name or [X Antibody] is in this Digimon's digivolution cards, this Digimon may digivolve into a Digimon card with [Tyrannomon] in its name or the [Dinosaur] trait in the hand with the digivolution cost reduced by 1.",
                "【アタック時】このデジモンの進化元に名称に「ティラノモン」を含むカードか「X抗体」があるなら、このデジモンを手札の名称に「ティラノモン」を含むか特徴に「恐竜型」を持つデジモンカードに支払う進化コスト-1で進化できる。",
                "【攻擊時】若此數碼寶貝的進化元中有名稱包含「巨龍獸」的卡片或「X抗體」，此數碼寶貝可以耗費進化消耗值-1進化成手牌中名稱包含「巨龍獸」或擁有「恐龍型」特徵的數碼寶貝卡。",
                "【攻击时】若此数码宝贝的进化源中存在名称中包含“巨龙兽”的卡牌或“X抗体”，则可以将此数码宝贝以需支付的进化费用-1进化成手牌中的名称中包含“巨龙兽”或拥有“恐龙型”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle, it checks security before the attack ends.)",
                "≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）",
                "《貫通》（此數碼寶貝進行攻擊的對戰階段消滅對方數碼寶貝時，在攻擊結束前將進行確認）",
                "《贯通》（当此数码宝贝进行攻击的战斗中对方数码宝贝被消灭时，在攻击结束前进行判定）",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(qualifies)),
            run: |ctx| evolve(ctx),
        },
    )],
    properties: &[Property::Raid],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("ティラノモン"),
        from_pred: Some(|d| d.printed_level().equal_to(4) && !d.matches_trait(&query::XTRAIT)),
        cost: 0,
        condition: |_| true,
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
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
    fn attack() -> Action {
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }
    }
    #[test]
    fn attack_evolution_pays_printed_cost_minus_one_and_retains_the_same_attack() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT9-109", "P-160"], false));
        game.players[0].hand = vec!["BT2-046".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            attack(),
            &[Answer::Indices(vec![0])],
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["BT9-109", "P-160", "BT2-046"]
        );
        assert_eq!(engine.committed().memory, 9);
        assert_eq!(engine.committed().players[0].hand.len(), 1);
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Piercing
        ));
        assert_eq!(engine.committed().players[1].security.len(), 5);
    }
    #[test]
    fn an_x_antibody_trait_source_is_not_the_named_option_and_decline_keeps_the_hand_card() {
        let registry = registry();
        for named in [false, true] {
            let mut game = board();
            game.players[0].battle.push(instance(
                1,
                if named {
                    &["BT9-109", "P-160"]
                } else {
                    &["BT9-050", "P-160"]
                },
                false,
            ));
            game.players[0].hand = vec!["BT2-046".into()];
            let mut engine = Engine::new(game, &registry);
            let answers = if named {
                vec![Answer::Optional(None)]
            } else {
                vec![]
            };
            scripted(&mut engine, &registry, attack(), &answers);
            assert_eq!(
                engine.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some("P-160")
            );
            assert_eq!(engine.committed().players[0].hand, vec!["BT2-046"]);
            assert_eq!(engine.committed().memory, 10);
        }
    }
    #[test]
    fn special_evolution_requires_a_non_x_antibody_level_four_tyrannomon_and_inherited_piercing_checks_security()
     {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT1-016"], false));
        game.players[0].hand = vec!["P-160".into()];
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
            vec!["BT1-016", "P-160"]
        );
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["P-160", "BT2-046"], false));
        game.players[1].battle.push(instance(10, &["ST1-03"], true));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(engine.committed().players[1].security.len(), 5);
    }
}
