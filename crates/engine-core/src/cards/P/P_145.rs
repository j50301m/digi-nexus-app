//! P-145 Myotismon (X Antibody) / ヴァンデモンX抗体 — digimon; colors: purple.
//! Lv: 5; DP: 8000; play/use: 8; form: Ultimate; attribute: Virus.
//! Traits: アンデッド型/X抗体.
//! 進化条件1: 紫 Lv.4から3.
//! [特殊進化] 〔進化〕「ヴァンデモン」:コスト0
//! [効果] 【登場時】【進化時】Lv.4以下の相手のデジモン1体を消滅させる。
//! [効果] 【消滅時】このデジモンの進化元に「ヴァンデモン」/「X抗体」があったなら、自分のトラッシュから、名称に「ヴァンデモン」を含むLv.6のデジモンカード1枚をコストを支払わずに登場できる。
//! Q&A: Q4260.

use crate::card_query::catalog::p_145 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_145::*;

fn deletion(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4),
            false,
            &TARGET_PROMPT,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}
fn revive(ctx: &Ctx) -> RunResult {
    let Some(deletion) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    if !deletion.digivolution_cards.iter().any(|id| {
        ctx.registry
            .get(id)
            .is_some_and(|d| d.matches_name(&query::MYOTIS) || d.matches_name(&query::X))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(ops_or_nothing(
        pick_free_play_from_zones_offered(
            ctx,
            &[Zone::Trash],
            |d| {
                d.is_digimon_card() && d.printed_level().equal_to(6) && d.matches_name(&query::MEGA)
            },
            &PLAY_PROMPT,
        )?
        .into_iter()
        .collect(),
    ))
}
static DELETE_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| deletion(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "P-145",
    name: "ヴァンデモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    traits: &[TypeTrait::UNDEAD, TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ヴァンデモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-clear",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.",
                "【登場時】【進化時】Lv.4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-delete",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If [Myotismon] or [X Antibody] is in this Digimon's digivolution cards, you may play 1 level 6 Digimon card with [Myotismon] in its name from your trash without paying the cost.",
                "【消滅時】このデジモンの進化元に「ヴァンデモン」/「X抗体」があったなら、自分のトラッシュから、名称に「ヴァンデモン」を含むLv.6のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】若此數碼寶貝的進化元中有「吸血魔獸」/「X抗體」，從我方廢卡區中，1張名稱包含「吸血魔獸」Lv.6的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】若此数码宝贝的进化源中存在“吸血魔兽”/“X抗体”，则可以从我方的废弃区中，不支付费用登场1张名称中包含“吸血魔兽”的Lv.6数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        DELETE_BOX.at(When::OnPlay),
        DELETE_BOX.at(When::WhenDigivolving),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| revive(ctx),
            },
        ),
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
    fn play_and_zero_cost_special_evolution_delete_a_level_four_or_lower_target() {
        let registry = registry();
        for evolve in [false, true] {
            let mut game = board();
            if evolve {
                game.players[0]
                    .battle
                    .push(instance(1, &["BT8-080"], false));
            }
            game.players[0].hand = vec!["P-145".into()];
            game.players[1].battle = vec![
                instance(10, &["ST1-03"], false),
                instance(11, &["ST1-09"], false),
            ];
            let mut engine = Engine::new(game, &registry);
            let action = if evolve {
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }
            } else {
                Action::PlayFromHand { player: 0, idx: 0 }
            };
            scripted(&mut engine, &registry, action, &[Answer::Iids(vec![10])]);
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .map(|i| i.iid)
                    .collect::<Vec<_>>(),
                vec![11]
            );
            assert_eq!(engine.committed().memory, if evolve { 10 } else { 2 });
        }
    }
    #[test]
    fn deletion_plays_a_named_level_six_from_trash_only_when_the_required_source_was_present() {
        let registry = registry();
        for named in [false, true] {
            let mut game = board();
            game.turn = 1;
            game.memory = -10;
            game.players[0].battle.push(instance(
                1,
                if named {
                    &["BT9-109", "P-145"]
                } else {
                    &["BT9-050", "P-145"]
                },
                false,
            ));
            game.players[0].trash = vec!["BT3-092".into()];
            game.players[1]
                .battle
                .push(instance(10, &["ST1-11"], false));
            game.players[1].hand = vec!["ST1-16".into()];
            let mut engine = Engine::new(game, &registry);
            let answers = if named {
                vec![Answer::Iids(vec![1]), Answer::Indices(vec![0])]
            } else {
                vec![Answer::Iids(vec![1])]
            };
            scripted(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                },
                &answers,
            );
            assert_eq!(
                engine.committed().players[0].battle.len(),
                usize::from(named)
            );
            if named {
                assert_eq!(
                    engine.committed().players[0].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some("BT3-092")
                );
            }
        }
    }
    #[test]
    fn proto_form_removed_before_deletion_is_not_a_historical_x_antibody_source() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0]
            .battle
            .push(instance(1, &["EX5-070", "P-145"], false));
        game.players[0].trash = vec!["BT3-092".into()];
        game.players[1]
            .battle
            .push(instance(10, &["ST1-11"], false));
        game.players[1].hand = vec!["ST1-16".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1]), Answer::Indices(vec![0])],
        );
        assert!(engine.committed().players[0].battle.is_empty());
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "BT3-092")
        );
        assert_eq!(
            engine.committed().players[0].security.last().unwrap().card,
            "EX5-070"
        );
    }
}
