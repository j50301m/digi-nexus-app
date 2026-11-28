//! EX13-009 Huckmon / ハックモン — digimon; red / white; Lv.3; DP 2000; play cost 3.
//! Form: Rookie; Attribute: Data; Traits: 小竜型.
//! Digivolve: [{"colors": ["red"], "cost": 0, "level": 2}].
//! effect (en): [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Huckmon] or [Sistermon] in its text and 1 such Tamer card or Option card among them to the hand. Return the rest to the bottom of the deck.
//! inherited_effect (en): [Your Turn] [Once Per Turn] When any of your white Digimon are played, gain 1 memory.
//! security_effect (en): none
//! effect (ja): 【登場時】自分のデッキの上から3枚オープンする。その中の「ハックモン」/「シスタモン」の記述がある、デジモンカード1枚とテイマーカード/オプションカード1枚を手札に加える。残りはデッキの下に戻す。
//! inherited_effect (ja): 【自分のターン】[ターン1回]白の自分のデジモンが登場したとき、メモリー+1。
//! security_effect (ja): none
//! effect (zh-Hant): 【登場時】從我方卡組最上面翻開3張卡片。將其中有記載「哈克獸」/「修女獸」的數碼寶貝卡1張和馴獸師卡/行動卡1張加入手牌。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］我方白色數碼寶貝登場時，記憶體+1。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“哈克兽”/“修女兽”的数码宝贝卡牌和1张记述有“哈克兽”/“修女兽”的驯兽师卡牌/选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当我方的白色数码宝贝登场时，内存值+1。
//! security_effect (zh-Hans): none
//! Q&A: Q7228, Q7229, Q7230.
use crate::card_query::catalog::ex13_009 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_009::*;
fn family(card: &impl CardFacts) -> bool {
    query::HUCKMON.matches(card) || query::SISTERMON.matches(card)
}
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let first =
                revealed_offsets_where(&cards, |card| card.is_digimon_card() && family(card));
            let second = revealed_offsets_where(&cards, |card| {
                (card.is_tamer_card() || card.is_option_card()) && family(card)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &cards,
                vec![
                    RevealRoleSpec {
                        label: TAKE_DIGIMON.clone(),
                        groups: vec![RevealGroup::selection(
                            &DIGIMON,
                            joint_first_role_cands(&first, &second),
                            (1, 1),
                        )],
                    },
                    RevealRoleSpec {
                        label: TAKE_OTHER.clone(),
                        groups: vec![RevealGroup::selection(&OTHER, second, (1, 1))],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut take = sets.into_iter().flatten().collect::<Vec<_>>();
            take.sort_unstable();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(take)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-009",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::White],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MINI_DRAGON],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Huckmon] or [Sistermon] in its text and 1 such Tamer card or Option card among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「ハックモン」/「シスタモン」の記述がある、デジモンカード1枚とテイマーカード/オプションカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中有記載「哈克獸」/「修女獸」的數碼寶貝卡1張和馴獸師卡/行動卡1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“哈克兽”/“修女兽”的数码宝贝卡牌和1张记述有“哈克兽”/“修女兽”的驯兽师卡牌/选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your white Digimon are played, gain 1 memory.",
                "【自分のターン】[ターン1回]白の自分のデジモンが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方白色數碼寶貝登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的白色数码宝贝登场时，内存值+1。",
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
                run: |ctx| reveal(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event.digimon_plays().any(|play| {
                        play.player == ctx.controller
                            && play
                                .facts
                                .as_ref()
                                .is_some_and(|facts| facts.colors.contains(&Color::White))
                    })
                })),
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
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T540-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T540-EGG-SEC",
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
                Answer::Number(options.len() as i32)
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept && matches!(decision.kind, DecisionKind::ChooseDigimon { min: 0, .. })
            {
                Answer::Iids(vec![])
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

    static HUCK: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-009-HUCK", "ハックモン", 3)
    };
    static SISTER: CardDef = CardDef {
        colors: &[Color::White],
        ..body("T540-009-SISTER", "シスタモン", 3)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T540-009-HOST", "Host", 4)
    };
    static TAMER: CardDef = CardDef {
        number: "T540-009-TAMER",
        name: "ハックモン",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T540-009-OPTION",
        name: "シスタモン",
        card_type: CardType::Option,
        ..CardDef::EMPTY
    };
    static DUAL: CardDef = CardDef {
        dual: Some(DualSide {
            name: "Test",
            colors: &[Color::White],
            use_cost: CardNumber::new(1),
            option_effect: &[],
        }),
        ..body("T540-009-DUAL", "ハックモン", 3)
    };
    static PLAY_WHITE: CardDef = CardDef {
        number: "T540-009-PLAY-WHITE",
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        ..body("T540-009-WHITE", "White", 3)
    };
    static PLAY_RED: CardDef = CardDef {
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..body("T540-009-RED", "Red", 3)
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-009-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                        payment: Payment::WithoutPaying,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn real_reveal_takes_both_roles_and_reserves_an_overlapping_dual_for_the_second_role() {
        let registry = Registry::new(vec![
            &CARD, &HUCK, &SISTER, &TAMER, &OPTION, &DUAL, &FILL, &SEC,
        ]);
        let cases: [([&CardDef; 3], &[&str]); 7] = [
            ([&FILL, &HUCK, &TAMER], &[HUCK.number, TAMER.number]),
            ([&FILL, &SISTER, &OPTION], &[SISTER.number, OPTION.number]),
            ([&FILL, &DUAL, &HUCK], &[DUAL.number, HUCK.number]),
            ([&FILL, &DUAL, &FILL], &[DUAL.number]),
            ([&FILL, &TAMER, &FILL], &[TAMER.number]),
            ([&FILL, &HUCK, &FILL], &[HUCK.number]),
            ([&FILL, &FILL, &FILL], &[]),
        ];
        for seat in 0..2 {
            for (cards, expected) in cases {
                let mut game = setup(seat);
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[seat].deck = cards
                    .into_iter()
                    .map(|c| c.number.into())
                    .chain([SEC.number.into()])
                    .collect();
                game.players[seat].deck.reverse();
                let mut engine = Engine::new(game, &registry);
                let step = input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut engine, &registry, step, true);
                let mut actual: Vec<_> = engine.committed().players[seat]
                    .hand
                    .iter()
                    .map(|card| card.as_str().to_owned())
                    .collect();
                actual.sort();
                let mut wanted: Vec<_> = expected.iter().map(|s| s.to_string()).collect();
                wanted.sort();
                assert_eq!(actual, wanted);
                let leftovers: Vec<_> = cards
                    .into_iter()
                    .filter(|c| !expected.contains(&c.number))
                    .map(|c| c.number.to_string())
                    .collect();
                let mut wanted_deck = vec![SEC.number.to_string()];
                wanted_deck.extend(leftovers);
                wanted_deck.reverse();
                assert_eq!(engine.committed().players[seat].deck, wanted_deck);
            }
        }
    }
    #[test]
    fn actual_normal_or_effect_white_play_grants_memory_only_on_own_turn_and_inherited_once() {
        let registry = Registry::new(vec![
            &CARD,
            &HOST,
            &PLAY_WHITE,
            &PLAY_RED,
            &DRIVER,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for inherited in [false, true] {
                    for white in [false, true] {
                        for effect_play in [false, true] {
                            let actor = if own_turn { seat } else { 1 - seat };
                            let played = if white { &PLAY_WHITE } else { &PLAY_RED };
                            let mut game = setup(actor);
                            game.memory = 8 * if actor == 0 { 1 } else { -1 };
                            game.players[seat].battle = vec![Instance::new(
                                1,
                                if inherited {
                                    vec![CARD.number.into(), HOST.number.into()]
                                } else {
                                    vec![CARD.number.into()]
                                },
                            )];
                            game.players[actor].hand = vec![played.number.into(); 2];
                            if effect_play {
                                game.players[actor]
                                    .battle
                                    .push(Instance::new(9, vec![DRIVER.number.into()]));
                            }
                            let mut engine = Engine::new(game, &registry);
                            for n in 0..2 {
                                let action = if effect_play {
                                    Action::ActivateMain { iid: 9 }
                                } else {
                                    Action::PlayFromHand {
                                        player: actor,
                                        idx: 0,
                                    }
                                };
                                let step = input(&mut engine, &registry, Ok(action));
                                finish(&mut engine, &registry, step, true);
                                let gain = own_turn && inherited && white;
                                assert_eq!(
                                    engine.committed().memory,
                                    (8 - if effect_play { 0 } else { n + 1 } + i32::from(gain))
                                        * if actor == 0 { 1 } else { -1 }
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
