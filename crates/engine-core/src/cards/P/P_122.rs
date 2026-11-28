//! P-122 Patamon (パタモン) — digimon; yellow; play 3.
//! Level: 3; DP: 1000; Form: Rookie; Attribute: Data; Traits: 哺乳類型.
//! Digivolve: [{"colors": ["yellow", "black"], "cost": 0, "level": 2}].
//! [効果]: 【登場時】自分のセキュリティを全て確認する。その中の黄/黒を含む2色以上のカード1枚を手札に加えられる。加えたなら、≪リカバリー＋1《デッキ》≫。その後、自分のセキュリティをシャッフルする。
//! [進化元効果]: 【自分のターン】相手のセキュリティデジモン全てをDP-2000。
//! Inherited / Security: see quoted fields above.
//! Q&A: Q4235, Q4848.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_122::*;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity { player: p }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let Some(index) = ctx.pick_inspected_security_card_gated(
                batch.clone(),
                CardFilter::any()
                    .any_colors(&[Color::Yellow, Color::Black])
                    .min_colors(2),
                &ADD_GATE,
                &ADD_PICK,
            )?
            else {
                return Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                    batch,
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::AddInspectedSecurityToHand {
                    batch: batch.clone(),
                    index,
                }],
                move |_, applied| {
                    let mut ops = Vec::new();
                    if applied.count(0) == 1 {
                        ops.push(Op::ToSecurityFromDeck { player: p, n: 1 });
                    }
                    // Q4848: shuffle even when no card was added.
                    ops.push(Op::FinishSecurityInspection { batch });
                    Ok(Outcome::Sequence(ops))
                },
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-122",
    name: "パタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    form: Form::Rookie,
    attribute: Attribute::Data,
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::MAMMAL],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -2000,
    }],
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
                "[On Play] Search your security stack. You may add 1 yellow or black card with 2 or more colors among it to the hand. If you added cards, ＜Recovery +1 (Deck)＞. Then, shuffle your security stack.",
                "【登場時】自分のセキュリティを全て確認する。その中の黄/黒を含む2色以上のカード1枚を手札に加えられる。加えたなら、≪リカバリー＋1《デッキ》≫。その後、自分のセキュリティをシャッフルする。",
                "【登場時】確認我方安全區全數卡片。可將其中1張含有黃色/黑色的2色以上卡片加入手牌。若有加入手牌，《復活+1《卡組》》。之後，將我方安全區卡片洗牌。",
                "【登场时】确认我方所有的安防卡牌内容。可以将其中1张颜色为2种或更多且包含黄色/黑色的卡牌加入手牌。若选择加入手牌，则《恢复+1〈卡组〉》。此后，将我方的安防卡牌进行洗牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::SecurityMod(0)],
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
                "[Your Turn] All of your opponent's Security Digimon get -2000 DP.",
                "【自分のターン】相手のセキュリティデジモン全てをDP-2000。",
                "【我方回合】對方安全區數碼寶貝全體DP值-2000。",
                "【我方的回合】对方所有的安防数码宝贝DP-2000。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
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
    fn inspect_add_recover_or_decline_still_shuffles() {
        let r = registry();
        for decline in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].security = vec!["BT16-049".into(), "BT1-010".into()];
            let rng = g.rng;
            let mut e = Engine::new(g, &r);
            let mut step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
            if decline {
                assert_eq!(step, StepResult::AwaitDecision);
                assert!(
                    matches!(
                        e.decision().unwrap().kind.selection_kind(),
                        DecisionKind::YesNo
                    ),
                    "decline the actual security-add question: {:?}",
                    e.decision()
                );
                step = answer(&mut e, &r, Answer::Bool(false));
            }
            finish(&mut e, &r, step);
            assert_eq!(
                e.game().players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == "BT16-049"),
                !decline
            );
            assert_eq!(
                e.game().players[0].deck.len(),
                if decline { 20 } else { 19 }
            );
            assert_eq!(e.game().players[0].security.len(), 2);
            assert_ne!(
                serde_json::to_value(e.game().rng).unwrap(),
                serde_json::to_value(rng).unwrap()
            );
        }
    }
    #[test]
    fn single_color_and_wrong_dual_color_are_not_added() {
        let r = registry();
        for card in ["ST3-04", "BT16-017"] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].security = vec![card.into(), "BT1-010".into()];
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            assert!(e.game().players[0].hand.is_empty());
            assert_eq!(e.game().players[0].deck.len(), 20);
            assert_eq!(e.game().players[0].security.len(), 2);
        }
    }
    #[test]
    fn inherited_security_dp_changes_a_real_security_battle_only_on_your_turn() {
        let r = registry();
        for inherited in [true, false] {
            let mut g = board();
            let stack = if inherited {
                vec![CARD.number, "ST1-05"]
            } else {
                vec!["ST1-05"]
            };
            g.players[0].battle = vec![inst(1, &stack, false)];
            g.players[1].security = vec!["ST1-05".into()];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            assert_eq!(e.game().players[0].battle.len(), usize::from(inherited));
        }
    }
}
