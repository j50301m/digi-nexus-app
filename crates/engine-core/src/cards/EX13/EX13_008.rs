//! EX13-008 Dracomon / ドラコモン — digimon; red; Lv.3; DP 1000; play cost 3.
//! Form: Rookie; Attribute: Data; Traits: 竜型.
//! Digivolve: [{"colors": ["red"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Bebydomon]: Cost 0
//! [When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Dracomon] or [Examon] in its text among them to the hand. Return the rest to the bottom of the deck.
//! inherited_effect (en): [End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a Digimon card in the hand.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ベビドモン」:コスト0
//! 【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の「ドラコモン」/「エグザモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。
//! inherited_effect (ja): 【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「幼龍獸」:消耗值0【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「天龍獸」/「艾克薩獸」的卡片加入手牌。其餘卡片放回卡組下面。
//! inherited_effect (zh-Hant): 【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，可以合體進化成手牌中的數碼寶貝卡。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“幼龙兽”：费用0
//! 【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“龙仔兽”/“艾可萨兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。
//! inherited_effect (zh-Hans): 【我方的回合结束时】可以将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。
//! security_effect (zh-Hans): none
//! Q&A: Q7226, Q7227.
use crate::card_query::catalog::ex13_008 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_008::*;
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let cards = ctx.revealed(&batch);
            let chosen = pick_cards_from_revealed_where(
                ctx,
                &cards,
                |card| query::DRAGON.matches(card),
                1,
                1,
                &PICK,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(chosen)],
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
    run: |ctx| reveal(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-008",
    name: "ドラコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ベビドモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Dracomon] or [Examon] in its text among them to the hand. Return the rest to the bottom of the deck.",
                "【移動時】【登場時】自分のデッキの上から3枚オープンする。その中の「ドラコモン」/「エグザモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【移動時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「天龍獸」/「艾克薩獸」的卡片加入手牌。其餘卡片放回卡組下面。",
                "【移动时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“龙仔兽”/“艾可萨兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a Digimon card in the hand.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，可以合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        SEARCH.at(When::WhenMoving),
        SEARCH.at(When::OnPlay),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: end_of_turn_granted_dna,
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

    static MATCH: CardDef = CardDef {
        colors: &[Color::Green],
        ..body("T540-008-MATCH", "エグザモン", 3)
    };
    static OTHER: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T540-008-OTHER", "Other", 3)
    };
    static PARTNER: CardDef = CardDef {
        colors: &[Color::Green],
        ..body("T540-008-PARTNER", "Partner", 3)
    };
    static DNA: CardDef = CardDef {
        colors: &[Color::Red, Color::Green],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(3),
            },
            cost: 0,
        }],
        ..body("T540-008-DNA", "DNA", 4)
    };
    #[test]
    fn real_play_and_breeding_move_reveal_take_one_text_card_and_return_the_remaining_order() {
        let registry = Registry::new(vec![&CARD, &MATCH, &OTHER, &FILL, &SEC]);
        for seat in 0..2 {
            for moving in [false, true] {
                for matching in [false, true] {
                    for short in [false, true] {
                        let mut game = setup(seat);
                        let eligible = if matching { MATCH.number } else { OTHER.number };
                        game.players[seat].deck = if short {
                            vec![eligible.into()]
                        } else {
                            vec![
                                FILL.number.into(),
                                OTHER.number.into(),
                                eligible.into(),
                                SEC.number.into(),
                            ]
                        };
                        game.players[seat].deck.reverse();
                        let action = if moving {
                            game.phase = Phase::Breeding;
                            game.players[seat].breeding =
                                vec![Instance::new(1, vec![CARD.number.into()])];
                            Action::AdvancePhase
                        } else {
                            game.players[seat].hand = vec![CARD.number.into()];
                            Action::PlayFromHand {
                                player: seat,
                                idx: 0,
                            }
                        };
                        let mut engine = Engine::new(game, &registry);
                        let mut step = input(&mut engine, &registry, Ok(action));
                        if moving {
                            assert_eq!(
                                engine.decision().unwrap().prompt.intent,
                                PickIntent::Breeding
                            );
                            step = answer(&mut engine, &registry, Answer::Number(1));
                        }
                        finish(&mut engine, &registry, step, true);
                        assert_eq!(
                            engine.committed().players[seat].hand,
                            if matching {
                                vec![MATCH.number.to_string()]
                            } else {
                                vec![]
                            }
                        );
                        let mut expected = if short {
                            vec![]
                        } else {
                            vec![
                                SEC.number.to_string(),
                                FILL.number.to_string(),
                                OTHER.number.to_string(),
                            ]
                        };
                        if !matching {
                            expected.push(OTHER.number.into());
                        }
                        expected.reverse();
                        assert_eq!(engine.committed().players[seat].deck, expected);
                        assert!(
                            engine.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn real_end_turn_dna_requires_this_inherited_host_and_a_legal_partner_and_can_be_declined() {
        let registry = Registry::new(vec![&CARD, &MATCH, &OTHER, &PARTNER, &DNA, &FILL, &SEC]);
        for seat in 0..2 {
            for inherited in [false, true] {
                for legal in [false, true] {
                    for accept in [false, true] {
                        let mut game = setup(seat);
                        game.players[seat].battle = vec![
                            Instance::new(
                                1,
                                if inherited {
                                    vec![CARD.number.into(), CARD.number.into()]
                                } else {
                                    vec![CARD.number.into()]
                                },
                            ),
                            Instance::new(
                                2,
                                vec![if legal { PARTNER.number } else { OTHER.number }.into()],
                            ),
                        ];
                        game.players[seat].hand = vec![DNA.number.into()];
                        let mut engine = Engine::new(game, &registry);
                        let step = input(&mut engine, &registry, Ok(Action::Pass));
                        finish(&mut engine, &registry, step, accept);
                        let applied = inherited && legal && accept;
                        assert_eq!(
                            engine.committed().players[seat].battle.len(),
                            if applied { 1 } else { 2 }
                        );
                        assert_eq!(
                            engine.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == DNA.number)),
                            applied
                        );
                        assert_eq!(
                            engine.committed().players[seat]
                                .hand
                                .iter()
                                .any(|c| c == DNA.number),
                            !applied
                        );
                    }
                }
            }
        }
    }
}
