//! BT7-049 MameTyramon（マメティラモン） — Green Digimon, Lv.5, DP 5000, play cost 5, Ultimate, [Mutant]
//! (ja type cell: 突然変異型), Data.
//! Official ruling 2021-08-26「ネクストアドベンチャー【BT-07】カードの特徴に関するお知らせ」
//! (<https://digimoncard.com/rule/rule_change/>): 「特徴に「X抗体」を持つカードとして扱う。」
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [When Attacking] Reveal the top 3 cards of your deck. You may digivolve this Digimon into
//!         a green level 6 card among them without paying its memory cost. Place the remaining cards
//!         at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1587, Q1588, Q1589, Q1590, §8-1-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_049::DIGIVOLVE_PICK;

/// "a green level 6 card" — a Digimon card of level 6 with green among its colours. (The digivolve
/// itself ignores the line's memory cost; the owned reveal batch validates the line accepts the
/// source.)
fn green_lv6(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.is_level(6) && d.printed_colors().contains(&Color::Green)
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let selected = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                |d| green_lv6(d) && ctx.revealed_digivolution_available(&me, d),
                0,
                1,
                &DIGIVOLVE_PICK,
            )?;
            let rest = Op::ReturnRevealed {
                batch: batch.clone(),
                to_top_offsets: vec![],
            };
            let Some(offset) = selected.first().copied() else {
                return Ok(Outcome::Sequence(vec![rest]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::DigivolveRevealed {
                    batch,
                    offset,
                    target: me,
                }],
                move |_, _| Ok(Outcome::Sequence(vec![rest.clone()])),
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-049",
    name: "マメティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    // Not printed on the Japanese face: a ruling-added trait (see the header).
    rule_traits: &["X抗体"],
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
            "[When Attacking] Reveal the top 3 cards of your deck. You may digivolve this Digimon into a green level 6 card among them without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
            "【アタック時】自分のデッキの上から3枚オープンする。その中の緑のLv.6のカード1枚に、このデジモンからコストを支払わずに進化できる。残ったカードは好きな順番でデッキの下に戻す。",
            "【攻擊時】從我方卡組最上面翻開3張卡片。此數碼寶貝不需耗費消耗值即可進化成其中1張綠色Lv.6的卡片。其餘卡片依任意順序放回卡組下面。",
            "【攻击时】翻开我方卡组最上方的3张卡牌。可以不支付费用，将此数码宝贝进化成其中1张Lv.6的绿色数码宝贝卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_revealed_green_level_six_candidates_must_accept_the_attacker() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_ex10_021::CARD,
            &crate::cards::card_bt1_080::CARD,
            &crate::cards::card_bt3_079::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT7-049"));
        g.players[1]
            .battle
            .push(on_field(2, "BT3-079").with_suspended(true));
        g.players[0].deck = vec![
            "BT3-079".into(),
            "BT1-080".into(),
            "EX10-021".into(),
            "BT3-079".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_evolution = false;
        for _ in 0..30 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    saw_evolution = true;
                    assert_eq!(
                        options,
                        ["BT1-080"],
                        "Belphemon is green Lv.6 but needs purple Lv.5 or Rage Mode"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints.complete_order(&selected, &selected).unwrap(),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_evolution);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("BT1-080")
        );
        assert_eq!(e.committed().memory, 3);
        assert!(
            e.committed().players[0]
                .deck
                .iter()
                .any(|card| card == "EX10-021")
        );
    }

    /// 2021-08-26 ruling: 特徴に「X抗体」を持つカードとして扱う. The Japanese face prints only
    /// the type cell, so the trait has to come from `rule_traits`.
    #[test]
    fn the_ruling_added_x_antibody_trait_is_read_as_a_trait() {
        assert!(
            !CARD
                .traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "the type cell does not print it"
        );
        assert!(crate::TraitRef::test_exact("X抗体").matches(&crate::LiveCard::loose(&CARD)));
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
        assert!(
            CardFilter::any()
                .with_trait(const { &crate::TraitRef::test_exact("X抗体") })
                .matches(Some(LiveCard::loose(&CARD)))
        );
    }

    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        // A green Lv.6 line FROM a green Lv.5 — so the owned reveal batch accepts MameTyramon (Lv.5).
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [When Attacking]: reveal 3, free-digivolve MameTyramon into the revealed green Lv.6 (no cost).
    #[test]
    fn attacking_free_digivolves_into_revealed_green_lv6() {
        let reg = Registry::new(vec![&CARD, &GREEN6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut atk = on_field(1, "BT7-049");
        atk.entered_turn = 0; // not summoning-sick
        g.players[0].battle.push(atk);
        // All three cards are revealed; none is available for the digivolution bonus draw.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-G6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick the Lv.6
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-G6"),
            "digivolved into the green Lv.6"
        );
        assert_eq!(c.memory, 0, "no memory paid (free digivolve)");
    }

    // Q1587: the player may DECLINE — all revealed cards go to the deck bottom, no digivolve.
    #[test]
    fn attacking_may_decline() {
        let reg = Registry::new(vec![&CARD, &GREEN6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut atk = on_field(1, "BT7-049");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-G6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT7-049"),
            "still MameTyramon (declined)"
        );
        // The green Lv.6 went to the deck bottom (not the hand, not played).
        assert!(c.players[0].deck.iter().any(|x| x == "T-G6"));
        assert!(c.players[0].hand.is_empty());
    }
    // Real cards, matching the PM baseline: the two remaining revealed cards cannot be drawn.
    #[test]
    fn real_revealed_digivolve_draws_only_unrevealed_cards() {
        let reg = Registry::new(
            ["BT7-049", "ST1-02", "ST1-03", "ST1-04", "ST4-12"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        for extra in [false, true] {
            for accept in [false, true] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 3;
                g.memory = 3;
                g.next_iid = 10;
                g.players[0].battle.push(on_field(1, "BT7-049"));
                g.players[0].deck = vec!["ST1-03".into(), "ST1-04".into(), "ST4-12".into()];
                if extra {
                    g.players[0].deck.insert(0, "ST1-02".into());
                }
                g.players[1].security = vec!["ST1-03".into()];
                let mut e = Engine::new(g, &reg);
                let action = Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                };
                assert!(
                    crate::legal_actions(e.committed(), &reg)
                        .expect("board query settles")
                        .contains(&action)
                );
                assert_eq!(
                    act_with_reveal_order(&mut e, action),
                    StepResult::AwaitDecision
                );
                assert!(matches!(
                    &e.decision().unwrap().kind,
                    DecisionKind::ChooseCards { options, .. } if options == &["ST4-12"]
                ));
                assert_eq!(e.game().players[0].deck.len(), usize::from(extra));
                assert_eq!(
                    player_view(e.game(), 0, &reg)
                        .expect("board query settles")
                        .players[0]
                        .deck_count,
                    3 + usize::from(extra)
                );
                let saved = serde_json::to_string(&e.snapshot()).unwrap();
                let before = serde_json::to_string(e.game()).unwrap();
                assert_eq!(
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![99])),
                    StepResult::AwaitDecision
                );
                assert_eq!(serde_json::to_string(e.game()).unwrap(), before);
                let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
                let answer = Answer::Indices(if accept { vec![0] } else { vec![] });
                assert_eq!(
                    resume_with_reveal_order(&mut restored, answer.clone()),
                    StepResult::Idle
                );
                assert_eq!(resume_with_reveal_order(&mut e, answer), StepResult::Idle);
                assert_eq!(
                    serde_json::to_string(e.committed()).unwrap(),
                    serde_json::to_string(restored.committed()).unwrap()
                );
                assert_eq!(e.events(), restored.events());
                let c = e.committed();
                assert_eq!(
                    c.players[0].hand,
                    if extra && accept {
                        vec!["ST1-02".to_string()]
                    } else {
                        vec![]
                    },
                    "only a card outside the reveal may be drawn (extra={extra}, accept={accept})"
                );
                assert_eq!(
                    c.players[0].deck.len(),
                    if accept { 2 } else { 3 + usize::from(extra) }
                );
                assert_eq!(
                    c.players[0].battle[0].stack_top().map(String::as_str),
                    Some(if accept { "ST4-12" } else { "BT7-049" })
                );
                assert_eq!(c.memory, 3, "the effect digivolution pays no memory");
            }
        }
    }
}
