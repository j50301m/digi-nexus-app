//! LM-035 Amber Memory Boost!（アンバー・メモリーブースト！！） — Option / yellow / use cost 3.
//! Level / DP / digivolution / traits: none.
//! Effect (JP): このカードは紫でも色条件を満たせる。【メイン】自分のデッキの上から3枚オープンする。その中の黄/紫のデジモンカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。【メイン】≪ディレイ≫・メモリー+2。
//! Inherited: none.
//! Security (JP): 【セキュリティ】このカードをバトルエリアに置く。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_035::*;

fn color_waiver(ctx: &PersistentCtx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .chain(ctx.game.breeding(ctx.controller))
        .any(|i| {
            ctx.game
                .live_field_top(ctx.registry, &i.iid())
                .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && d.has_color(Color::Purple))
        })
}

fn reveal_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |d| {
                    d.is_digimon_card()
                        && (d.has_color(Color::Yellow) || d.has_color(Color::Purple))
                },
                &REVEAL_PICK,
            )?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

const DELAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY_GATE),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "LM-035",
    name: "アンバー・メモリーブースト！！",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    color_waiver: Some(color_waiver),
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 yellow or purple Digimon card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の黄/紫のデジモンカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張黃色/紫色數碼寶貝卡加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中的1张黄色/紫色数码宝贝卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・Gain 2 memory.",
                "【メイン】≪ディレイ≫・メモリー+2。",
                "【主要】《延遲》・記憶體+2。",
                "【主要】《延迟》\n·内存值+2。",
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
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALT: CardDef = CardDef {
        number: "T-ALT",
        name: "Alternate",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WHITE: CardDef = CardDef {
        number: "T-WHITE",
        name: "White",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-OPTION",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[],
            level: Some(3),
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
    static INVALID: CardDef = CardDef {
        number: "T-INVALID",
        name: "Invalid",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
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
    static MISSING_DP: CardDef = CardDef {
        number: "T-NO-DP",
        name: "Missing DP",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAME_NAME: CardDef = CardDef {
        number: "T-SAME-NAME",
        name: CARD.name,
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &SOURCE,
            &ALT,
            &WHITE,
            &TAMER,
            &OPTION,
            &TARGET,
            &INVALID,
            &MISSING_DP,
            &SAME_NAME,
        ])
    }
    fn instance(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.into()])
    }
    fn base() -> Game {
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 8;
        game.next_iid = 100;
        game.players[0].deck = vec!["T-WHITE".into(); 6];
        game.players[1].deck = vec!["T-WHITE".into(); 6];
        game
    }
    fn present(game: &Game, card: &str) -> bool {
        game.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|top| top == card))
    }
    fn usable(game: &Game, registry: &Registry) -> bool {
        legal_actions(game, registry)
            .unwrap()
            .contains(&Action::UseOption {
                player: 0,
                hand_idx: 0,
            })
    }
    fn drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut result: StepResult,
        accept: bool,
        preferred: &str,
    ) -> Vec<Vec<String>> {
        let mut offered = Vec::new();
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap().clone();
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    Answer::Iids(if !accept && *min == 0 {
                        vec![]
                    } else {
                        options.iter().take(1).copied().collect()
                    })
                }
                DecisionKind::ChooseCards { options, min, .. } => {
                    offered.push(options.clone());
                    Answer::Indices(if !accept && *min == 0 {
                        vec![]
                    } else {
                        vec![options.iter().position(|c| c == preferred).unwrap_or(0)]
                    })
                }
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => {
                    let reversed: Vec<_> = selected.iter().copied().rev().collect();
                    Answer::Indices(constraints.complete_order(selected, &reversed).unwrap())
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(accept),
                other => panic!("Unexpected decision: {other:?}"),
            };
            let snapshot =
                serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap();
            let restored = Engine::restore(snapshot, registry);
            assert_eq!(restored.decision(), engine.decision());
            *engine = restored;
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        offered
    }

    #[test]
    fn main_adds_either_color_digimon_and_orders_the_remainder() {
        let registry = registry();
        let mut game = base();
        game.players[0].battle.push(instance(1, "T-SOURCE"));
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].deck = vec![
            "T-WHITE".into(),
            "T-OPTION".into(),
            "T-ALT".into(),
            "T-SOURCE".into(),
        ];
        let mut engine = Engine::new(game, &registry);
        let result = engine.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let offers = drive(&mut engine, &registry, result, true, "T-ALT");
        assert!(
            offers
                .iter()
                .any(|cards| cards == &vec!["T-SOURCE".to_string(), "T-ALT".to_string()])
        );
        assert_eq!(engine.committed().players[0].hand, vec!["T-ALT"]);
        assert_eq!(
            engine.committed().players[0].deck,
            vec!["T-SOURCE", "T-OPTION", "T-WHITE"]
        );
        assert!(present(engine.committed(), CARD.number));
        assert_eq!(engine.committed().memory, 5);
        let iid = engine.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|n| n == CARD.number))
            .unwrap()
            .iid;
        assert!(
            !legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&Action::ActivateMain { iid })
        );
    }
    #[test]
    fn main_still_places_when_no_card_matches_or_deck_is_empty() {
        let registry = registry();
        for deck in [
            vec![],
            vec!["T-OPTION".into(), "T-TAMER".into(), "T-WHITE".into()],
        ] {
            let mut game = base();
            game.players[0].battle.push(instance(1, "T-SOURCE"));
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = deck.clone();
            let mut engine = Engine::new(game, &registry);
            let result = engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let offers = drive(&mut engine, &registry, result, true, "");
            assert!(offers.is_empty());
            assert!(engine.committed().players[0].hand.is_empty());
            assert_eq!(engine.committed().players[0].deck.len(), deck.len());
            assert!(present(engine.committed(), CARD.number));
        }
    }
    #[test]
    fn alternate_color_requires_own_digimon_or_tamer_and_includes_breeding() {
        let registry = registry();
        for (card, owner, breeding, allowed) in [
            ("T-ALT", 0, false, true),
            ("T-TAMER", 0, false, true),
            ("T-ALT", 0, true, true),
            ("T-OPTION", 0, false, false),
            ("T-ALT", 1, false, false),
            ("T-WHITE", 0, false, false),
        ] {
            let mut game = base();
            game.players[0].hand = vec![CARD.number.into()];
            if breeding {
                game.players[owner].breeding = vec![instance(1, card)];
            } else {
                game.players[owner]
                    .battle
                    .push(instance(1, card).with_effect_placement());
            }
            assert_eq!(
                usable(&game, &registry),
                allowed,
                "{card}/{owner}/{breeding}"
            );
        }
        let mut game = base();
        game.players[0]
            .battle
            .push(instance(1, CARD.number).with_effect_placement());
        assert_eq!(
            crate::effective_colors(&game, &registry, 1),
            vec![Color::Yellow]
        );
    }
    #[test]
    fn delay_decline_and_accept_pay_once_and_survive_restore() {
        let registry = registry();
        for accept in [false, true] {
            let mut game = base();
            game.memory = 0;
            game.players[0]
                .battle
                .push(instance(1, CARD.number).with_effect_placement());
            let mut engine = Engine::new(game, &registry);
            let result = engine.act(Action::ActivateMain { iid: 1 });
            assert_eq!(result, StepResult::AwaitDecision);
            drive(&mut engine, &registry, result, accept, "");
            assert_eq!(engine.committed().memory, if accept { 2 } else { 0 });
            assert_eq!(present(engine.committed(), CARD.number), !accept);
            assert_eq!(
                engine.committed().players[0]
                    .trash
                    .iter()
                    .filter(|n| *n == CARD.number)
                    .count(),
                usize::from(accept)
            );
            assert_eq!(
                legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&Action::ActivateMain { iid: 1 }),
                !accept
            );
        }
    }
    #[test]
    fn security_places_without_revealing_or_spending_memory() {
        let registry = registry();
        let mut game = base();
        game.turn = 1;
        game.memory = -8;
        game.players[1].battle.push(instance(1, "T-WHITE"));
        game.players[0].security = vec![CARD.number.into()];
        let mut engine = Engine::new(game, &registry);
        let deck = engine.committed().players[0].deck.clone();
        let action = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&action)
        );
        let result = engine.act(action);
        drive(&mut engine, &registry, result, false, "");
        assert!(present(engine.committed(), CARD.number));
        assert_eq!(engine.committed().players[0].deck, deck);
        assert_eq!(engine.committed().memory, -8);
    }
}
