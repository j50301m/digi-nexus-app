//! P-121 Armadillomon (アルマジモン) — digimon; black; play 3.
//! Level: 3; DP: 1000; Form: Rookie; Attribute: Free; Traits: 哺乳類型.
//! Digivolve: [{"colors": ["black", "yellow"], "cost": 0, "level": 2}].
//! [効果]: 【登場時】自分のデッキの上から3枚オープンする。その中の黒/黄を含む2色以上のカードと名称に「火田伊織」を含むテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。
//! [進化元効果]: 【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。
//! Inherited / Security: see quoted fields above.
//! Q&A: Q4232, Q4233, Q4234.

use crate::card_query::catalog::p_121 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_121::*;

fn search(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let first = revealed_offsets_where(&cards, |d| {
                d.printed_colors().len() >= 2
                    && (d.has_color(Color::Black) || d.has_color(Color::Yellow))
            });
            let second = revealed_offsets_where(&cards, |d| {
                d.card_type() == CardType::Tamer && d.matches_name(&query::CODY)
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

pub static CARD: CardDef = CardDef {
    number: "P-121",
    name: "アルマジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    form: Form::Rookie,
    attribute: Attribute::Free,
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::MAMMAL],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 black or yellow card with 2 or more colors and 1 Tamer card with [Cody Hida] in its name among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の黒/黄を含む2色以上のカードと名称に「火田伊織」を含むテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中含有黑色/黃色的2色以上卡片和名稱包含「火田伊織」的馴獸師卡各1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张颜色为2种或更多且包含黑色/黄色的卡牌和1张名称中包含“火田伊织”的驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon and another of your Digimon may DNA digivolve into a Digimon card in your hand.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，可以合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| search(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_granted_dna(ctx),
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
    fn has(g: &Game, p: usize, n: &str) -> bool {
        g.players[p]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|top| top == n))
    }

    #[test]
    fn reveal_takes_both_roles_and_either_role_alone() {
        let r = registry();
        for deck in [
            vec!["BT1-010", "BT8-089", "BT16-049"],
            vec!["BT8-089"],
            vec!["BT16-049"],
            vec!["BT1-010"],
        ] {
            let expected = deck.iter().filter(|n| **n != "BT1-010").count();
            let mut g = board();
            g.players[0].deck = deck.iter().map(|n| (*n).into()).collect();
            g.players[0].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            assert_eq!(e.game().players[0].hand.len(), expected);
            assert_eq!(e.game().players[0].deck.len(), deck.len() - expected);
        }
    }
    #[test]
    fn inherited_end_turn_has_real_dna_and_top_only_does_not() {
        let r = registry();
        for inherited in [true, false] {
            let mut g = board();
            g.players[0].battle = vec![
                inst(
                    1,
                    if inherited {
                        &["P-121", "BT3-036"]
                    } else {
                        &["BT3-036"]
                    },
                    false,
                ),
                inst(2, &["BT3-025"], false),
            ];
            g.players[0].hand = vec!["BT8-042".into()];
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::Pass);
            assert_eq!(has(e.game(), 0, "BT8-042"), inherited);
        }
    }
}
