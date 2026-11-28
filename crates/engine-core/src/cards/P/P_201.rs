//! P-201 Phascomon / ファスコモン — digimon; green,purple.
//! Lv: 3; DP: 1000; play cost: 3; form: Rookie; attribute: Virus.
//! Traits: 魔獣型.
//! Digivolve: [{"colors": ["green", "purple"], "cost": 1, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Kapurimon]: Cost 0
//! effect (en): [On Play] [On Deletion] Reveal the top 3 cards of your deck. Add 1 card with [Belphemon] or [Gizmon] in its text among them to the hand. Return the rest to the bottom of the deck. Then, trash 1 card in your hand.
//! inherited_effect (en): [End of Opponent's Turn] [Once Per Turn] By trashing 1 card in your hand, suspend 1 of your opponent's Digimon.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「カプリモン」:コスト0
//! effect (ja): 【登場時】【消滅時】自分のデッキの上から3枚オープンする。その中の「ベルフェモン」/「ギズモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。その後、自分の手札1枚を破棄する。
//! inherited_effect (ja): 【相手のターン終了時】[ターンに1回]自分の手札1枚を破棄することで、相手のデジモン1体をレストさせる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「卡普利獸」:消耗值0【登場時】【消滅時】從我方卡組最上面翻開3張卡片。將其中1張有記載「貝爾菲獸」/「基茲獸」的卡片加入手牌。其餘卡片放回卡組下面。之後，廢除我方手牌1張。
//! inherited_effect (zh-Hant): 【對方回合結束時】［每回合1次］廢除我方手牌1張，並使對方1隻數碼寶貝休息。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“卡普利兽”:费用0
//! effect (zh-Hans): 【登场时】【消灭时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“贝尔菲兽”/“基兹兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，丢弃我方的1张手牌。
//! inherited_effect (zh-Hans): 【对方的回合结束时】[每回合1次]可丢弃我方的1张手牌，并将对方的1只数码宝贝转换为休息状态。
//! security_effect (zh-Hans): none
//! Q&A: Q5192.

use crate::card_query::catalog::p_201 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_201::*;

fn search(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |d| query::BELPHE.matches(&d) || query::GIZMO.matches(&d),
                &ADD,
            )?;
            Ok(Outcome::then_sequence(
                vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(chosen.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                }],
                |ctx, _| Ok(ops_or_nothing(trash_one_in_hand(ctx)?)),
            ))
        },
    ))
}
static SUSPEND: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Suspend { iid }])
            }))
    }),
});
static SEARCH: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| search(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "P-201",
    name: "ファスコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::DARK_ANIMAL],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("カプリモン"),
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
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] Reveal the top 3 cards of your deck. Add 1 card with [Belphemon] or [Gizmon] in its text among them to the hand. Return the rest to the bottom of the deck. Then, trash 1 card in your hand.",
                "【登場時】【消滅時】自分のデッキの上から3枚オープンする。その中の「ベルフェモン」/「ギズモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。その後、自分の手札1枚を破棄する。",
                "【登場時】【消滅時】從我方卡組最上面翻開3張卡片。將其中1張有記載「貝爾菲獸」/「基茲獸」的卡片加入手牌。其餘卡片放回卡組下面。之後，廢除我方手牌1張。",
                "【登场时】【消灭时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“贝尔菲兽”/“基兹兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent's Turn] [Once Per Turn] By trashing 1 card in your hand, suspend 1 of your opponent's Digimon.",
                "【相手のターン終了時】[ターンに1回]自分の手札1枚を破棄することで、相手のデジモン1体をレストさせる。",
                "【對方回合結束時】［每回合1次］廢除我方手牌1張，並使對方1隻數碼寶貝休息。",
                "【对方的回合结束时】[每回合1次]可丢弃我方的1张手牌，并将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        SEARCH.at(When::OnPlay),
        SEARCH.at(When::OnDeletion),
        Effect::staged(
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &SUSPEND,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-EARLY-SOURCE",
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
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::TS,
            TypeTrait::ROYAL_BASE,
            TypeTrait::SOC,
            TypeTrait::OLYMPOS_XII,
            TypeTrait::APPMON,
        ],
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T537-EARLY-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOND: CardDef = CardDef {
        number: "T537-EARLY-SECOND",
        name: "Second",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-EARLY-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-EARLY-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            TypeTrait::TS,
            TypeTrait::LIBERATOR,
            TypeTrait::ROYAL_BASE,
            TypeTrait::WICKED_GOD,
        ],
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T537-EARLY-EVOLUTION",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::TS, TypeTrait::ROYAL_BASE, TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-EARLY-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE, &TARGET, &SECOND, &TAMER, &MATCH, &EVOLUTION, &DRIVER,
        ]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        game.manual_breeding_skip = true;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec![TARGET.number.into()])];
        for p in &mut game.players {
            p.deck = vec![TARGET.number.into(); 12];
            p.security = vec![SecCard::down(TARGET.number.into()); 3];
        }
        (game, registry)
    }
    fn choose(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(choose(selection, false))))
                }
            }
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } if decline && (*min == 0 || *allow_none) => Answer::Iids(vec![]),
            DecisionKind::ChooseCards {
                min, allow_none, ..
            } if decline && (*min == 0 || *allow_none) => Answer::Indices(vec![]),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                Answer::RoleIndices(
                    roles
                        .iter()
                        .map(|r| {
                            r.groups
                                .iter()
                                .flat_map(|g| {
                                    let chosen = g
                                        .eligible
                                        .iter()
                                        .filter(|i| !used.contains(*i))
                                        .take(usize::from(g.min))
                                        .copied()
                                        .collect::<Vec<_>>();
                                    used.extend(chosen.iter().copied());
                                    chosen
                                })
                                .collect()
                        })
                        .collect(),
                )
            }
            other => crate::card_test_choices::first_complete_selection(other),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..64 {
            let Some(d) = engine.decision().cloned() else {
                return;
            };
            let a = choose(&d.kind, decline);
            assert!(!matches!(
                answer(engine, registry, a),
                StepResult::Failed(_)
            ));
        }
        panic!("real public choices did not complete")
    }
    fn act<'r>(engine: &mut Engine<'r>, registry: &'r Registry, action: Action, decline: bool) {
        assert!(!matches!(
            input(engine, registry, Ok(action)),
            StepResult::Failed(_)
        ));
        finish(engine, registry, decline);
    }
    #[test]
    fn reveal_search_resolves_then_mandatory_discard() {
        let (mut g, r) = setup();
        g.players[0].deck = vec![
            TARGET.number.into(),
            "BT13-088".into(),
            TARGET.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::PlayFromHand { player: 0, idx: 0 },
            false,
        );
        assert!(e.game().players[0].hand.is_empty());
        assert!(e.game().players[0].trash.iter().any(|c| c == "BT13-088"));
        assert_eq!(e.game().players[0].deck.len(), 2);
    }
    #[test]
    fn deletion_search_then_discard_is_an_off_field_pending_effect() {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into()]);
        g.players[0]
            .battle
            .push(Instance::new(2, vec![DRIVER.number.into()]));
        g.players[0].hand.clear();
        g.players[0].deck = vec![
            TARGET.number.into(),
            "BT13-088".into(),
            TARGET.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::ActivateMain { iid: 2 }, false);
        assert!(e.game().players[0].trash.iter().any(|c| c == CARD.number));
        assert!(e.game().players[0].trash.iter().any(|c| c == "BT13-088"));
        assert!(e.game().players[0].hand.is_empty());
    }
    #[test]
    fn inherited_opponent_end_turn_cost_can_be_declined_or_paid() {
        for decline in [true, false] {
            let (mut g, r) = setup();
            g.turn = 1;
            g.memory = -10;
            g.players[0].battle[0] =
                Instance::new(1, vec![CARD.number.into(), SOURCE.number.into()]);
            g.players[0].hand = vec![TARGET.number.into()];
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::Pass, decline);
            assert_eq!(e.game().players[1].battle[0].suspended, !decline);
            assert_eq!(e.game().players[0].trash.len(), usize::from(!decline));
        }
    }
    #[test]
    fn special_kapurimon_route_requires_exact_name_at_both_seats() {
        const ROUTE_SOURCE: CardDef = CardDef {
            card_type: CardType::DigiEgg,
            colors: &[Color::White],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P201-ROUTE-named",
                name: "カプリモン",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P201-ROUTE-near-name",
                name: "カプリモンX抗体",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P201-ROUTE-unrelated",
                name: "Route",
                traits: &[],
                ..ROUTE_SOURCE
            },
        ];
        for seat in [0, 1] {
            for (source, qualifies) in CASES.iter().zip([true, false, false]) {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.push(&TARGET);
                cards.extend(CASES.iter());
                let registry = Registry::new(cards);
                game.players[0].battle.clear();
                game.players[0].breeding = vec![Instance::new(1, vec![source.number.into()])];
                game.players[1].battle.clear();
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let action = Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                };
                assert_eq!(
                    crate::legal_actions(&game, &registry)
                        .unwrap()
                        .contains(&action),
                    qualifies,
                    "{} at seat {seat}",
                    source.number
                );
                if qualifies {
                    let mut engine = Engine::new(game, &registry);
                    act(&mut engine, &registry, action, true);
                    assert_eq!(engine.game().memory, if seat == 0 { 10 } else { -10 });
                    assert_eq!(
                        engine.game().players[seat].breeding[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }
}
