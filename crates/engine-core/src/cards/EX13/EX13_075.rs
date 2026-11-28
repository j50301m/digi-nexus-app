//! EX13-075 Mon / もん — tamer; white; Lv.None; DP None; play cost 4.
//! Form: None; Attribute: None; Traits: .
//! Digivolve: [].
//! effect (en): [Start of Your Turn] If you have 2 or less memory, set it to 3.[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Huckmon] in its text among them to the hand. Return the rest to the bottom of the deck.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のターン開始時】メモリーが2以下なら、3にする。【登場時】自分のデッキの上から3枚オープンする。その中の「ハックモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わず登場させる。
//! effect (zh-Hant): 【我方回合開始時】若記憶體在2以下，增加至3。【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「哈克獸」的卡片加入手牌。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的回合开始时】若内存值不多于2，则将内存值变为3。
//! 【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“哈克兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q&A: Q7456.
use crate::card_query::catalog::ex13_075 as query;
use crate::cards::prelude::*;

fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let take = common::pick_one_revealed(ctx, &cards, |c| query::HUCK.matches(c))?
                .into_iter()
                .collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(take)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-075",
    name: "もん",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】若記憶體在2以下，增加至3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Huckmon] in its text among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「ハックモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「哈克獸」的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“哈克兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(if ctx.memory_for(ctx.controller) <= 2 {
                        Outcome::Sequence(vec![Op::SetMemory {
                            player: ctx.controller,
                            value: 3,
                        }])
                    } else {
                        Outcome::Nothing
                    })
                },
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    const FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if let DecisionKind::ChooseReaction { options } = decision.kind.selection_kind()
            {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    const HUCK: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..body("T541-075-HUCK", "ハックモン", 3)
    };
    static TAMER: CardDef = CardDef {
        number: "T541-075-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..HUCK
    };
    static OPTION: CardDef = CardDef {
        number: "T541-075-OPTION",
        card_type: CardType::Option,
        ..HUCK
    };
    static WRONG: CardDef = CardDef {
        number: "T541-075-WRONG",
        name: "Wrong",
        ..HUCK
    };
    static UNOPENED: CardDef = CardDef {
        number: "T541-075-UNOPENED",
        name: "Unopened",
        ..FILL
    };
    #[test]
    fn real_play_mandatorily_adds_one_matching_card_of_any_type_and_returns_the_rest_below_the_unopened_deck()
     {
        let dual = &crate::cards::card_ex13_065::CARD;
        for (candidate, eligible) in [
            (&HUCK, true),
            (&TAMER, true),
            (&OPTION, true),
            (dual, true),
            (&WRONG, false),
        ] {
            let registry = Registry::new(vec![&CARD, candidate, &UNOPENED, &FILL, &SEC]);
            for seat in 0..2 {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[seat].deck = vec![
                        UNOPENED.number.into(),
                        FILL.number.into(),
                        FILL.number.into(),
                        candidate.number.into(),
                    ];
                    let mut e = Engine::new(g, &registry);
                    let step = input(
                        &mut e,
                        &registry,
                        Ok(Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }),
                    );
                    finish(&mut e, &registry, step, accept);
                    assert_eq!(
                        e.committed().players[seat]
                            .hand
                            .iter()
                            .filter(|c| c.as_str() == candidate.number)
                            .count(),
                        usize::from(eligible)
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        4 - usize::from(eligible)
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.last().map(|c| c.as_str()),
                        Some(UNOPENED.number)
                    );
                    assert!(e.committed().players[seat].trash.is_empty());
                    assert_eq!(crate::memory_from(e.committed(), seat), 6);
                }
            }
        }
    }
    #[test]
    fn real_turn_opening_sets_low_memory_to_three_only_on_the_owners_turn() {
        let registry = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            for own in [false, true] {
                for memory in [0, 2, 3, 5] {
                    let actor = if own { seat } else { 1 - seat };
                    let mut g = setup(actor);
                    g.phase = Phase::Unsuspend;
                    g.memory = if actor == 0 { memory } else { -memory };
                    g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(Action::AdvancePhase));
                    finish(&mut e, &registry, step, false);
                    assert_eq!(
                        crate::memory_from(e.committed(), seat),
                        if own { memory.max(3) } else { -memory }
                    );
                }
            }
        }
    }
    #[test]
    fn a_real_security_attack_plays_mon_and_resolves_the_same_mandatory_on_play_reveal() {
        let registry = Registry::new(vec![&CARD, &HUCK, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            g.players[seat].deck = vec![FILL.number.into(), FILL.number.into(), HUCK.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HUCK.number.into()])];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &registry, step, false);
            assert_eq!(e.committed().players[seat].battle.len(), 1);
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(e.committed().players[seat].hand, [HUCK.number]);
            assert_eq!(e.committed().players[seat].deck.len(), 2);
            assert_eq!(crate::memory_from(e.committed(), 1 - seat), 10);
        }
    }
}
