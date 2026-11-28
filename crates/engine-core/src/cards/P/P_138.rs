//! P-138 Veedramon (ブイドラモン) — digimon; blue; play 5.
//! Level: 4; DP: 5000; Form: Champion; Attribute: Vaccine; Traits: 幻竜型.
//! Digivolve: [{"colors": ["blue"], "cost": 2, "level": 3}].
//! [効果]: 【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の名称に「ブイドラモン」を含むデジモンカードと青のテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。
//! [進化元効果]: 【自分のターン】[ターンに1回]このデジモンがアクティブになったとき、メモリー+1。
//! Inherited / Security: see quoted fields above.
//! Q&A: Q4244, Q4245.

use crate::card_query::catalog::p_138 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_138::*;

fn search(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let first = revealed_offsets_where(&cards, |d| {
                d.card_type() == CardType::Digimon && d.matches_name(&query::VEEDRAMON)
            });
            let second = revealed_offsets_where(&cards, |d| {
                d.card_type() == CardType::Tamer && d.has_color(Color::Blue)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &cards,
                vec![
                    RevealRoleSpec {
                        label: FIRST.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_FIRST.clone()),
                            eligible: joint_first_role_cands(&first, &second),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: SECOND.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_SECOND.clone()),
                            eligible: second,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let offsets = sets.into_iter().flatten().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

static SEARCH: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| search(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "P-138",
    name: "ブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::MYTHICAL_DRAGON],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Veedramon] in its name and 1 blue Tamer card among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の名称に「ブイドラモン」を含むデジモンカードと青のテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中名稱包含「V龍獸」的數碼寶貝卡和藍色馴獸師卡各1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“V龙兽”的数码宝贝卡牌和1张蓝色驯兽师卡牌加入手牌。剩余的卡牌放入卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon becomes unsuspended, gain 1 memory.",
                "【自分のターン】[ターンに1回]このデジモンがアクティブになったとき、メモリー+1。",
                "【我方回合】［每回合1次］此數碼寶貝為活動狀態時，記憶體+1。",
                "【我方的回合】[每回合1次]当此数码宝贝转换为活跃状态时，内存值+1。",
            ),
        },
    ],
    effects: &[
        SEARCH.at(When::OnPlay),
        SEARCH.at(When::WhenDigivolving),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input, instance as inst};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec!["BT1-010".into(); 20];
            p.security = vec!["BT1-010".into(); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = e.decision().expect("actual pause").kind.clone();
            let raw = match kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&kind),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
    }
    fn act<'r>(e: &mut Engine<'r>, r: &'r Registry, action: Action) {
        let step = input(e, r, Ok(action));
        finish(e, r, step);
    }

    #[test]
    fn paired_search_on_play_and_evolution_adds_all_available_roles() {
        let r = registry();
        for evolution in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec!["BT1-010".into(), "BT1-086".into(), "BT2-026".into()];
            if evolution {
                g.players[0].battle = vec![inst(1, &["ST8-04"], false)];
                g.players[0].deck.push("BT1-010".into());
            }
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                if evolution {
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    }
                } else {
                    Action::PlayFromHand { player: 0, idx: 0 }
                },
            );
            assert!(
                e.game().players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == "BT1-086")
            );
            assert!(
                e.game().players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == "BT2-026")
            );
        }
    }
    #[test]
    fn either_role_alone_adds_and_wrong_color_tamer_does_not() {
        let r = registry();
        for (card, expected) in [("BT1-086", 1), ("BT2-026", 1), ("BT1-085", 0)] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![card.into()];
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            assert_eq!(e.game().players[0].hand.len(), expected);
        }
    }
    #[test]
    fn two_real_unsuspends_gain_memory_only_once() {
        let r = registry();
        let mut g = board();
        g.memory = 5;
        g.players[0].battle = vec![inst(1, &[CARD.number, "BT1-039"], false)];
        g.players[0].hand = vec!["BT1-010".into(); 6];
        let mut e = Engine::new(g, &r);
        for _ in 0..2 {
            act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            assert_eq!(e.game().memory, 6);
            assert!(!e.game().players[0].battle[0].suspended);
        }
        assert!(e.game().players[0].hand.is_empty());
    }
}
