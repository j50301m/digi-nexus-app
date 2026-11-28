//! P-156 Future Potential! / 未来への可能性！！ — option; colors: white.
//! Lv: None; DP: None; play/use: 2; form: None; attribute: None.
//! Traits: .
//! [効果] 自分のテイマーがいる間、このカードは色条件を無視できる。
//! [効果] 【メイン】テイマー1体を選ぶ。自分の手札/トラッシュから、選んだテイマーと同じ色の登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。
//! [セキュリティ効果] 【セキュリティ】自分の手札から、テイマーカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。
//! Q&A: Q4270, Q4271, Q4272.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_156::*;

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| d.is_tamer())
}
fn main(ctx: &Ctx) -> RunResult {
    let tamers = (0..2)
        .flat_map(|p| ctx.game.battle(p))
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    let Some(tamer) = ctx
        .pick_from_iids_prompt(tamers, 1, 1, &TAMER_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let colors = ctx.game.effective_colors(ctx.registry, &tamer);
    let candidates = [CardZone::Hand, CardZone::Trash]
        .into_iter()
        .flat_map(|zone| {
            let cards = if zone == CardZone::Hand {
                ctx.game.own_hand()
            } else {
                ctx.game.trash(ctx.controller)
            };
            cards
                .iter()
                .enumerate()
                .filter(|(_, id)| {
                    ctx.registry.get(id).is_some_and(|d| {
                        d.is_digimon_card()
                            && d.play_cost().at_most(3)
                            && d.printed_colors()
                                .iter()
                                .any(|color| colors.contains(color))
                    })
                })
                .map(move |(index, _)| {
                    if zone == CardZone::Hand {
                        SelectionSource::Hand(index)
                    } else {
                        SelectionSource::Trash(index)
                    }
                })
        })
        .collect::<Vec<_>>();
    let selected = ctx.for_play(
        ctx.controller,
        CardZone::Hand,
        ctx.choose_card_sources_prompt(&candidates, (0, 1), &PLAY_PROMPT),
    )?;
    Ok(ops_or_nothing(
        selected
            .into_iter()
            .filter_map(|source| match source {
                SelectedSource::Hand(hand_index) => Some(Op::PlayCardFromZone {
                    player: ctx.controller,
                    zone: Zone::Hand,
                    index: hand_index,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }),
                SelectedSource::Trash(trash_index) => Some(Op::PlayCardFromZone {
                    player: ctx.controller,
                    zone: Zone::Trash,
                    index: trash_index,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }),
                _ => None,
            })
            .collect(),
    ))
}
fn security(ctx: &Ctx) -> RunResult {
    let mut ops = pick_free_play_from_zones_offered(
        ctx,
        &[Zone::Hand],
        |d| d.is_tamer_card(),
        &SECPLAY_PROMPT,
    )?
    .into_iter()
    .collect::<Vec<_>>();
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}
pub static CARD: CardDef = CardDef {
    number: "P-156",
    name: "未来への可能性！！",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Choose 1 Tamer. You may play 1 Digimon card of the same color as the chosen Tamer and a play cost of 3 or less from your hand or trash without paying the cost.",
                "【メイン】テイマー1体を選ぶ。自分の手札/トラッシュから、選んだテイマーと同じ色の登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】選擇1隻馴獸師。從我方手牌/廢卡區中，1張和選擇的馴獸師顏色相同登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【主要】选择1张驯兽师。可以从我方的手牌/废弃区中，不支付费用登场1张与被选中的驯兽师相同颜色且登场费用不高于3的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Tamer card from your hand without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札から、テイマーカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌中，1張馴獸師卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌中，不支付费用登场1张驯兽师卡牌。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    color_waiver: Some(waiver),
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
    fn choosing_the_opponents_tamer_can_play_a_matching_color_digimon_from_own_trash() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT1-085"], false));
        game.players[1]
            .battle
            .push(instance(10, &["BT1-086"], false));
        game.players[0].hand = vec!["P-156".into(), "ST1-03".into()];
        game.players[0].trash = vec!["ST2-03".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10]), Answer::Indices(vec![0])],
        );
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST2-03"))
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .all(|id| id != "ST2-03")
        );
        assert_eq!(engine.committed().memory, 8);
    }
    #[test]
    fn one_shared_color_suffices_for_a_two_color_tamer_and_play_cost_four_is_excluded() {
        let registry = registry();
        let mut game = board();
        game.players[0]
            .battle
            .push(instance(1, &["BT18-089"], false));
        game.players[0].hand = vec![
            "P-156".into(),
            "ST1-03".into(),
            "ST2-03".into(),
            "ST1-05".into(),
        ];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseCards {options,..} if options.len()==2)
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST1-03"))
        );
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == "ST1-05")
        );
    }
    #[test]
    fn security_can_decline_the_tamer_play_and_still_returns_the_option() {
        let registry = registry();
        for play in [false, true] {
            let mut game = board();
            game.turn = 1;
            game.memory = -10;
            game.players[0].hand = vec!["BT1-085".into()];
            game.players[0].security.push(SecCard::down("P-156".into()));
            game.players[1]
                .battle
                .push(instance(10, &["ST1-03"], false));
            let mut engine = Engine::new(game, &registry);
            scripted(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Player,
                },
                &[if play {
                    Answer::Indices(vec![0])
                } else {
                    Answer::Optional(None)
                }],
            );
            assert_eq!(
                engine.committed().players[0].battle.len(),
                usize::from(play)
            );
            assert!(
                engine.committed().players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == "P-156")
            );
            assert_eq!(
                engine.committed().players[0].hand.len(),
                2 - usize::from(play)
            );
        }
    }
}
