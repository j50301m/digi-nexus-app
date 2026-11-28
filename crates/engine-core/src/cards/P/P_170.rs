//! P-170 AvengeKidmon / アヴェンジキッドモン — digimon; red/purple; play cost 13.
//! Level: 6; DP: 13000; Form: Mega; Attribute: Virus; Traits: 竜人型.
//! Digivolve: [{"colors": ["red", "purple"], "cost": 5, "level": 5}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Three Musketeers] in text: Cost 4
//! Effect (en): When this card would be played, by returning 3 cards with [Three Musketeers] in their texts from your trash to the bottom of the deck, reduce the play cost by 6.＜Raid＞＜Blocker＞＜Retaliation＞[On Deletion] You may play 1 [Three Musketeers] trait Digimon card with a play cost of 12 or less from your hand or trash without paying the cost.(Rule) Trait: Has [Three Musketeers].
//! Effect (ja): [特殊進化] 〔進化〕「三銃士」の記述があるLv.5:コスト4
//! Effect (ja): このカードが登場するとき、自分のトラッシュから、「三銃士」の記述があるカード3枚をデッキの下に戻すことで、支払う登場コスト-6。≪突進≫≪ブロッカー≫≪道連れ≫【消滅時】自分の手札/トラッシュから、特徴に「三銃士」を持つ登場コスト12以下のデジモンカード1枚をコストを支払わずに登場できる。〈ルール〉特徴:「三銃士」を持つ。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_170 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_170::*;

static DISCOUNT: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |d| query::TEXT.matches(&d),
        count: CostCardCount::Exact(3),
        prompt: &COST_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(6)),
});
fn play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| {
            d.is_digimon_card()
                && d.printed_play_cost().at_most(12)
                && query::MUSKETEERS.matches(&d)
        },
        &PLAY,
    )
}

pub static CARD: CardDef = CardDef {
    number: "P-170",
    name: "アヴェンジキッドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::DRAGONKIN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            cost: 5,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            cost: 5,
            level: Some(5),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            in_text: Some(TextToken::ThreeMusketeers),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by returning 3 cards with [Three Musketeers] in their texts from your trash to the bottom of the deck, reduce the play cost by 6.",
                "このカードが登場するとき、自分のトラッシュから、「三銃士」の記述があるカード3枚をデッキの下に戻すことで、支払う登場コスト-6。",
                "這張卡片登場時，從我方廢卡區中，將3張有記載「三槍手」的卡片放回卡組下面，耗費登場消耗值-6。",
                "当此卡牌将要登场时，可从我方的废弃区中，将3张记述有“三枪手”的卡牌放回到卡组最下方，并使需支付的登场费用-6。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Three Musketeers] trait Digimon card with a play cost of 12 or less from your hand or trash without paying the cost.",
                "【消滅時】自分の手札/トラッシュから、特徴に「三銃士」を持つ登場コスト12以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌/廢卡區中，1張擁有「三槍手」特徵登場消耗值12以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“三枪手”特征且登场费用不高于12的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Raid＞＜Blocker＞＜Retaliation＞",
                "≪突進≫≪ブロッカー≫≪道連れ≫",
                "《突進》《格擋》《同行》",
                "《突进》《阻挡者》《同归于尽》",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &DISCOUNT,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: play,
            },
        ),
    ],
    properties: &[Property::Raid, Property::Blocker, Property::Retaliation],
    rule_traits: &["三銃士"],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T536-SOURCE",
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
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK_DRAGON,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T536-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::THREE_MUSKETEERS,
        ],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T536-EVOLUTION",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(9),
        traits: &[
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::EARTH_DRAGON,
        ],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T536-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &EVOLUTION, &DRIVER]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec!["BT1-010".into()])];
        for p in &mut game.players {
            p.deck = vec!["BT1-010".into(); 12];
            p.security = vec![SecCard::down("BT1-010".into()); 3];
        }
        (game, registry)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                let sets = roles
                    .iter()
                    .map(|role| {
                        role.groups
                            .iter()
                            .flat_map(|group| {
                                let picks = group
                                    .eligible
                                    .iter()
                                    .filter(|i| !used.contains(*i))
                                    .take(usize::from(group.min))
                                    .copied()
                                    .collect::<Vec<_>>();
                                used.extend(picks.iter().copied());
                                picks
                            })
                            .collect()
                    })
                    .collect();
                Answer::RoleIndices(sets)
            }
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped { groups, combos, .. } => {
                Answer::Indices(if let Some(first) = combos.first() {
                    first.clone()
                } else {
                    groups
                        .iter()
                        .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                        .copied()
                        .collect()
                })
            }
            other => panic!("unexpected actual pause: {other:?}"),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..40 {
            let Some(decision) = engine.decision().cloned() else {
                return;
            };
            let a = pick(&decision.kind, decline);
            let result = answer(engine, registry, a);
            assert!(!matches!(result, StepResult::Failed(_)));
        }
        panic!("did not finish actual choices");
    }
    fn play<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        input(
            engine,
            registry,
            Ok(Action::PlayFromHand { player: 0, idx: 0 }),
        );
        finish(engine, registry, false);
    }

    #[test]
    fn full_three_card_return_actually_reduces_play_fee() {
        let (mut g, r) = setup();
        g.players[0].trash = vec!["BT25-078".into(), "BT25-078".into(), "BT25-078".into()];
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert_eq!(e.game().memory, 3);
        assert!(e.game().players[0].trash.is_empty());
        assert_eq!(e.game().players[0].deck.len(), 15);
        assert!(crate::has_keyword(e.game(), &r, 20, Property::Raid));
        assert!(crate::has_keyword(e.game(), &r, 20, Property::Retaliation));
    }
    #[test]
    fn insufficient_return_does_not_receive_discount() {
        let (mut g, r) = setup();
        g.players[0].trash = vec!["BT25-078".into(); 2];
        let mut e = Engine::new(g, &r);
        play(&mut e, &r);
        assert_eq!(e.game().memory, -3);
        assert_eq!(e.game().players[0].trash.len(), 2);
        assert_eq!(e.game().turn, 1);
    }
    #[test]
    fn deletion_optional_replays_a_qualifying_hand_or_trash_card() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec!["P-170".into()]),
            Instance::new(2, vec![DRIVER.number.into()]),
        ];
        g.players[0].hand = vec!["EX7-013".into()];
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
        finish(&mut e, &r, false);
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().unwrap() == "EX7-013")
        );
    }
}
