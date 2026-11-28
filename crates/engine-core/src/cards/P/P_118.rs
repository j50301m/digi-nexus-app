//! P-118 Wormmon（ワームモン） — digimon / green / play 3.
//! Level: 3; DP: 1000; Form: Rookie; Attribute: Free; Traits: 幼虫型.
//! Digivolve: [{"colors": ["green", "blue"], "cost": 0, "level": 2}].
//! Effect (en): [On Play] Reveal the top 3 cards of your deck. Add 1 green or blue card with 2 or more colors and 1 Tamer card with [Ken Ichijoji] in its name among them to the hand. Return the rest to the bottom of the deck.
//! Effect (ja): 【登場時】自分のデッキの上から3枚オープンする。その中の緑/青を含む2色以上のカードと名称に「一乗寺賢」を含むテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。
//! Inherited (en): [End of Your Turn] This Digimon and another of your Digimon may DNA digivolve into a Digimon card in your hand.
//! Inherited (ja): 【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_118 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_118::*;
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let a = revealed_offsets_where(&revealed, |r| {
                r.printed_colors().len() >= 2
                    && (r.has_color(Color::Green) || r.has_color(Color::Blue))
            });
            let b = revealed_offsets_where(&revealed, |r| {
                r.is_tamer_card() && r.matches_name(&query::TAMER)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: COLOR_PICK.clone(),
                        groups: vec![RevealGroup::selection(
                            &GROUP_COLOR,
                            joint_first_role_cands(&a, &b),
                            (1, 1),
                        )],
                    },
                    RevealRoleSpec {
                        label: TAMER_PICK.clone(),
                        groups: vec![RevealGroup::selection(&GROUP_TAMER, b, (1, 1))],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(sets.into_iter().flatten().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "P-118",
    name: "ワームモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Free,
    traits: &[TypeTrait::LARVA],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 green or blue card with 2 or more colors and 1 Tamer card with [Ken Ichijoji] in its name among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の緑/青を含む2色以上のカードと名称に「一乗寺賢」を含むテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中含有綠色/藍色的2色以上卡片和名稱包含「一乘寺賢」的馴獸師卡各1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张颜色为2种或更多且包含绿色/蓝色的卡牌和1张名称中包含“一乘寺贤”的驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play(ctx),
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
    static FILL: CardDef = CardDef {
        number: "T535-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T535-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T535-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MULTI: CardDef = CardDef {
        number: "T535-MULTI",
        name: "Multi",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PARTNER: CardDef = CardDef {
        number: "T535-PARTNER",
        name: "Partner",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DNA: CardDef = CardDef {
        number: "T535-DNA",
        name: "DNA",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static WRONG: CardDef = CardDef {
        number: "T535-WRONG",
        name: "Wrong",
        card_type: CardType::Option,
        colors: &[Color::Purple, Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&WRONG, &FILL, &SOURCE, &TAMER, &MULTI, &PARTNER, &DNA]);
        Registry::new(cards)
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn compare_run(left: &Engine<'_>, right: &Engine<'_>, r: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.decision(), right.decision());
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(right.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                left.event_log().project(EventViewer::Seat(seat)),
                right.event_log().project(EventViewer::Seat(seat))
            );
            let l: Vec<_> = left
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            let r: Vec<_> = right
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            assert_eq!(l, r);
        }
    }
    fn assert_projection(e: &Engine<'_>, r: &Registry) {
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        assert_eq!(e.decision(), restored.decision());
        if e.decision().is_some() {
            assert_eq!(
                serde_json::to_value(e.events()).unwrap(),
                serde_json::to_value(restored.events()).unwrap()
            );
        } else {
            assert!(restored.events().is_empty());
        }
        for seat in 0..2 {
            if e.decision().is_some() {
                assert_eq!(
                    e.event_log().project(EventViewer::Seat(seat)),
                    restored.event_log().project(EventViewer::Seat(seat))
                );
            }
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.game(), seat, r).unwrap())
                    .unwrap()
            );
        }
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert_projection(e, r);
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        compare_run(e, &restored, r);
        assert_projection(e, r);
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let k = e.decision().unwrap().kind.clone();
            let raw = match k.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&k),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
        // Compare the completed action before checking an idle restore's intentionally empty feed.
        assert_projection(e, r);
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) -> StepResult {
        assert!(
            crate::legal_actions(e.committed(), r).unwrap().contains(&a),
            "{a:?}"
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut twin = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.act(a.clone());
        assert_eq!(twin.act(a), result);
        compare_run(e, &twin, r);
        result
    }
    fn present(g: &Game, n: &str) -> bool {
        g.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|s| s == n))
    }

    #[test]
    fn shared_first_and_exclusive_first_preserve_two_distinct_adds() {
        let r = registry();
        for shared in ["BT8-088", "BT16-085", "BT17-084"] {
            for reversed in [false, true] {
                let mut deck = vec![FILL.number.into(), MULTI.number.into(), shared.into()];
                if reversed {
                    deck.swap(1, 2);
                }
                let mut g = base();
                g.players[0].hand = vec![CARD.number.into()];
                g.players[0].deck = deck;
                let mut e = Engine::new(g, &r);
                let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
                finish(&mut e, &r, step);
                assert_eq!(e.committed().players[0].hand.len(), 2);
                assert!(e.committed().players[0].hand.iter().any(|n| n == shared));
                assert!(
                    e.committed().players[0]
                        .hand
                        .iter()
                        .any(|n| n == MULTI.number)
                );
                assert_eq!(e.committed().players[0].deck, vec![FILL.number]);
            }
        }
    }
    #[test]
    fn two_physical_shared_copies_fill_both_roles_and_one_copy_is_added_once() {
        let r = registry();
        for count in [1, 2] {
            let mut g = base();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec!["BT8-088".into(); count];
            let mut e = Engine::new(g, &r);
            let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, step);
            assert_eq!(e.committed().players[0].hand.len(), count);
            assert!(e.committed().players[0].deck.is_empty());
        }
    }
    #[test]
    fn either_role_alone_is_added_and_nonmatching_reveal_returns() {
        let r = registry();
        for (card, expected) in [(MULTI.number, 1), ("BT3-094", 1), (FILL.number, 0)] {
            let mut g = base();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![card.into()];
            let mut e = Engine::new(g, &r);
            let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, &r, step);
            assert_eq!(e.committed().players[0].hand.len(), expected);
            assert_eq!(e.committed().players[0].deck.len(), 1 - expected);
            assert_eq!(e.committed().memory, 7);
        }
    }
    #[test]
    fn under_adding_a_fillable_second_role_is_reasked() {
        let r = registry();
        let mut g = base();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![FILL.number.into(), MULTI.number.into(), "BT8-088".into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(step, StepResult::AwaitDecision);
        let d = e.decision().unwrap().clone();
        let DecisionKind::ChooseRevealedRoles { options, roles, .. } = d.kind.selection_kind()
        else {
            panic!("expected paired reveal");
        };
        let safe = options.iter().position(|n| n == MULTI.number).unwrap();
        let shared = options.iter().position(|n| n == "BT8-088").unwrap();
        assert!(!roles[0].groups[0].eligible.contains(&shared));
        let step = answer(&mut e, &r, Answer::RoleIndices(vec![vec![safe], vec![]]));
        assert_eq!(step, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().unwrap().kind.selection_kind(),
            d.kind.selection_kind()
        );
        let step = answer(
            &mut e,
            &r,
            Answer::RoleIndices(vec![vec![safe], vec![shared]]),
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[0].hand.len(), 2);
    }
    #[test]
    fn inherited_end_turn_performs_real_dna_and_source_moves_into_the_result() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![
            inst(1, &[CARD.number, MULTI.number]),
            inst(2, &[PARTNER.number]),
        ];
        g.players[0].hand = vec![DNA.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, step);
        assert!(present(e.committed(), DNA.number));
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert!(
            e.committed().players[0].battle[0]
                .stack()
                .iter()
                .any(|n| n == CARD.number)
        );
    }
    #[test]
    fn top_only_or_missing_partner_cannot_apply_inheritance() {
        let r = registry();
        for inherited in [false, true] {
            let mut g = base();
            g.players[0].battle = vec![if inherited {
                inst(1, &[CARD.number, MULTI.number])
            } else {
                inst(1, &[CARD.number])
            }];
            g.players[0].hand = vec![DNA.number.into()];
            let mut e = Engine::new(g, &r);
            let step = act(&mut e, &r, Action::Pass);
            finish(&mut e, &r, step);
            assert!(!present(e.committed(), DNA.number));
            assert_eq!(e.committed().players[0].hand, vec![DNA.number]);
        }
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-118");
        assert_eq!(CARD.name, "ワームモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Green]);
        assert_eq!(CARD.play_cost, CardNumber::new(3));
        assert_eq!(CARD.level, CardNumber::new(3));
        assert_eq!(CARD.dp, CardNumber::new(1000));
        assert_eq!(CARD.form.as_trait(), Form::Rookie.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Free.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::LARVA]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(2) && r.cost == 0)
        );
        assert_eq!(CARD.effect_texts.len(), 2);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert_eq!(b.registrations, &[0]);
        assert!(b.passive.is_empty());
        let b = CARD
            .effect_texts
            .iter()
            .find(|b| b.id == "inherited-1")
            .unwrap();
        assert_eq!(b.registrations, &[1]);
        assert!(b.passive.is_empty());
    }
    #[test]
    fn wrong_multicolor_card_is_not_added() {
        let r = registry();
        let mut g = base();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![WRONG.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        finish(&mut e, &r, step);
        assert!(e.committed().players[0].hand.is_empty());
        assert_eq!(e.committed().players[0].deck, vec![WRONG.number]);
    }
}
