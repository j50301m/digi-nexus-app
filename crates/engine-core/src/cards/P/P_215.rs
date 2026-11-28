//! P-215 アイスモン — digimon; colors blue,black; play/use cost 5.
//! Level 4; DP 6000; Champion; Data; traits 氷雪型.
//! Normal digivolution: [{"colors": ["blue", "black"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Ice-Snow]/[Mineral]/[Rock] trait: Cost 2
//! effect (en): [When Moving] [On Play] [When Digivolving] By placing 1level 4 or lower [Ice-Snow], [Mineral] or [Rock] trait card from your hand or trash as this Digimon's bottom digivolution card, until your opponent's turn ends, their effects can't return 1 of your [Ice-Snow], [Mineral] or [Rock] trait Digimon to hands or decks or affect it with ＜De-Digivolve＞ effects.(Rule) Trait: Has [Mineral] Type.
//! inherited_effect (en): ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴に「氷雪型」/「鉱物型」/「鉱石型」を持つLv.3:コスト2
//! effect (ja): 【移動時】【登場時】【進化時】自分の手札/トラッシュから、特徴に「氷雪型」/「鉱物型」/「鉱石型」を持つLv.4以下のカード1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、特徴に「氷雪型」/「鉱物型」/「鉱石型」を持つ自分のデジモン1体は相手の効果で手札/デッキに戻らず、≪退化≫の効果を受けない。〈ルール〉特徴:タイプ「鉱物型」を持つ。
//! inherited_effect (ja): ≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「冰雪型」/「礦物型」/「礦石型」特徵Lv.3:消耗值2【移動時】【登場時】【進化時】從我方手牌/廢卡區中，將1張擁有「冰雪型」/「礦物型」/「礦石型」特徵Lv.4以下的卡片放置在此數碼寶貝的進化元下面，在對方回合結束前，我方1隻擁有「冰雪型」/「礦物型」/「礦石型」特徵的數碼寶貝不會因對方的效果而放回手牌/卡組、不受《退化》的效果影響。〈規則〉特徵:擁有「礦物型」類型。
//! inherited_effect (zh-Hant): 《格擋》（此數碼寶貝在格擋時間可以進行格擋）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“冰雪型”/“矿物型”/“矿石型”特征的Lv.3：费用2
//! effect (zh-Hans): 【移动时】【登场时】【进化时】可从我方的手牌/废弃区中，将1张拥有“冰雪型”/“矿物型”/“矿石型”特征且等级不高于Lv.4的卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，我方1只拥有“冰雪型”/“矿物型”/“矿石型”特征的数码宝贝不会因对方的效果而放回到手牌/卡组，且不受到《退化》效果的影响。
//! effect (zh-Hans): <规则>特征：拥有类型“矿物型”。
//! inherited_effect (zh-Hans): 《阻挡者》（此数码宝贝在阻挡时点中可以进行阻挡）
//! security_effect (zh-Hans): none

use crate::card_query::catalog::p_215 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_215::*;

fn match_trait(d: &impl CardTraits) -> bool {
    query::ICE.matches(d) || query::MINERAL.matches(d) || query::ROCK.matches(d)
}
static PLACE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: |d| d.printed_level().at_most(4) && match_trait(&d),
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&COST),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let targets = ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .filter(|i| top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| match_trait(&d)))
            .collect();
        let Some(iid) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &TARGET)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::GrantImmunity {
                targets: vec![iid.clone()],
                immunity: Immunity::ReturnByOpponentEffects,
                duration: until_their_turn_end(ctx),
            },
            Op::GrantImmunity {
                targets: vec![iid],
                immunity: Immunity::DeDigivolveByOpponentEffects,
                duration: until_their_turn_end(ctx),
            },
        ]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-215",
    name: "アイスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    play_cost: CardNumber::new(5),
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    form: Form::Champion,
    attribute: Attribute::Data,
    traits: &[TypeTrait::ICE_SNOW],
    rule_traits: &["鉱物型"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["氷雪型"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["鉱物型"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["鉱石型"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    effects: &[
        Effect::staged(
            When::WhenMoving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE,
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【移動時】【登場時】【進化時】",
                "【移動時】【登場時】【進化時】",
                "【移动时】【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1level 4 or lower [Ice-Snow], [Mineral] or [Rock] trait card from your hand or trash as this Digimon's bottom digivolution card, until your opponent's turn ends, their effects can't return 1 of your [Ice-Snow], [Mineral] or [Rock] trait Digimon to hands or decks or affect it with ＜De-Digivolve＞ effects.",
                "【移動時】【登場時】【進化時】自分の手札/トラッシュから、特徴に「氷雪型」/「鉱物型」/「鉱石型」を持つLv.4以下のカード1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、特徴に「氷雪型」/「鉱物型」/「鉱石型」を持つ自分のデジモン1体は相手の効果で手札/デッキに戻らず、≪退化≫の効果を受けない。",
                "【移動時】【登場時】【進化時】從我方手牌/廢卡區中，將1張擁有「冰雪型」/「礦物型」/「礦石型」特徵Lv.4以下的卡片放置在此數碼寶貝的進化元下面，在對方回合結束前，我方1隻擁有「冰雪型」/「礦物型」/「礦石型」特徵的數碼寶貝不會因對方的效果而放回手牌/卡組、不受《退化》的效果影響。",
                "【移动时】【登场时】【进化时】可从我方的手牌/废弃区中，将1张拥有“冰雪型”/“矿物型”/“矿石型”特征且等级不高于Lv.4的卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，我方1只拥有“冰雪型”/“矿物型”/“矿石型”特征的数码宝贝不会因对方的效果而放回到手牌/卡组，且不受到《退化》效果的影响。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Blocker＞ (This Digimon can block in the blocker timing.)",
                "≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）",
                "《格擋》（此數碼寶貝在格擋時間可以進行格擋）",
                "《阻挡者》（此数码宝贝在阻挡时点中可以进行阻挡）",
            ),
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-SOURCE",
        name: "シードラモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::XROS_HEART,
            TypeTrait::CS,
            TypeTrait::CHRONICLE,
            TypeTrait::TS,
            TypeTrait::MINERAL,
            TypeTrait::DM,
            TypeTrait::COMPOSITE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-MIDDLE-MATCH",
        name: "ティラノモン",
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
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        attribute: Attribute::Social,
        traits: &[
            TypeTrait::TS,
            TypeTrait::TITAN,
            TypeTrait::DARK_MASTERS,
            TypeTrait::X_ANTIBODY,
            TypeTrait::CHRONICLE,
            TypeTrait::DM,
            TypeTrait::CS,
            TypeTrait::MINERAL,
            TypeTrait::THREE_MUSKETEERS,
            TypeTrait::XROS_HEART,
            TypeTrait::COMPOSITE,
            TypeTrait::LIBERATOR,
            TypeTrait::NAVI,
        ],
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        number: "T537-MIDDLE-ENEMY",
        name: "Enemy",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T537-MIDDLE-OTHER",
        name: "Other",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-MIDDLE-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-MIDDLE-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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
    fn setup(seat: Pid) -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER]);
        let r = Registry::new(cards);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.turn = seat;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.ensure_next_iid(100);
        for p in &mut g.players {
            p.deck = vec![MATCH.number.into(); 20];
            p.security = vec![SecCard::down(OTHER.number.into()); 5];
        }
        g.players[seat].battle = vec![
            Instance::new(1, vec![SOURCE.number.into()]),
            Instance::new(2, vec![MATCH.number.into()]),
        ];
        g.players[1 - seat].battle = vec![
            Instance::new(10, vec![ENEMY.number.into()]),
            Instance::new(11, vec![OTHER.number.into()]),
        ];
        g.players[seat].hand = vec![CARD.number.into(), MATCH.number.into()];
        g.players[seat].trash = vec![
            MATCH.number.into(),
            SOURCE.number.into(),
            OTHER.number.into(),
        ];
        (g, r)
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
            DecisionKind::ChooseRevealedRoles { roles, .. } => common::greedy_role_answer(roles),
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
            DecisionKind::ChooseMaterials {
                constraints,
                min,
                optional,
                ..
            } => Answer::Indices(if decline && *optional {
                vec![]
            } else {
                constraints
                    .complete_selection(&[], *min)
                    .expect("the actual material window must have a complete selection")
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
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped {
                groups,
                combos,
                allow_none,
                ..
            } => Answer::Indices(if decline && *allow_none {
                vec![]
            } else if let Some(c) = combos.first() {
                c.clone()
            } else {
                groups
                    .iter()
                    .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                    .copied()
                    .collect()
            }),
            other => panic!("unhandled actual decision {other:?}"),
        }
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        for _ in 0..80 {
            let Some(d) = e.decision().cloned() else {
                return;
            };
            assert!(!matches!(
                answer(e, r, pick(&d.kind, decline)),
                StepResult::Failed(_)
            ));
        }
        panic!("actual choices did not finish")
    }
    fn play<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        let p = e.game().turn;
        let a = if CARD.card_type == CardType::Option {
            Action::UseOption {
                player: p,
                hand_idx: 0,
            }
        } else {
            Action::PlayFromHand { player: p, idx: 0 }
        };
        assert!(!matches!(input(e, r, Ok(a)), StepResult::Failed(_)));
        finish(e, r, decline);
    }
    fn owned<'a>(e: &'a Engine<'_>, seat: Pid) -> &'a crate::Player {
        &e.game().players[seat]
    }
    fn top_count(e: &Engine<'_>, seat: Pid, number: &str) -> usize {
        owned(e, seat)
            .battle
            .iter()
            .filter(|i| i.stack_top().is_some_and(|c| c == number))
            .count()
    }
    #[test]
    fn actual_on_play_or_option_main_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, false);
            assert!(
                owned(&e, seat)
                    .battle
                    .iter()
                    .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                    .unwrap()
                    .stack()
                    .iter()
                    .any(|c| c == MATCH.number)
            );
        }
    }
    #[test]
    fn declining_the_optional_fee_or_play_preserves_cards_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert_eq!(owned(&e, seat).hand.len(), 1);
        }
    }

    static EVOLUTION: CardDef = CardDef {
        number: "T537-MIDDLE-EVOLUTION",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(12),
        traits: &[
            TypeTrait::CHRONICLE,
            TypeTrait::LIBERATOR,
            TypeTrait::CS,
            TypeTrait::COMPOSITE,
            TypeTrait::DARK_MASTERS,
            TypeTrait::XROS_HEART,
        ],
        digivolve: &[DigivolveReq {
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LEVEL4: CardDef = CardDef {
        number: "T537-MIDDLE-LEVEL4",
        name: "アイギオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[
            TypeTrait::BEASTKIN,
            TypeTrait::TS,
            TypeTrait::COMPOSITE,
            TypeTrait::CS,
        ],
        ..CardDef::EMPTY
    };
    static QUALIFYING_OPTION: CardDef = CardDef {
        number: "T537-MIDDLE-OPTION",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        traits: &[TypeTrait::PLUG_IN],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static MATERIAL: CardDef = CardDef {
        number: "T537-MIDDLE-MATERIAL",
        name: "Material",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        traits: &[TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static LINK: CardDef = CardDef {
        number: "T537-MIDDLE-LINK",
        name: "Link",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Social,
        play_cost: CardNumber::new(3),
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        traits: &[TypeTrait::NAVI],
        link: Some(LinkReq {
            cost: 1,
            ..LinkReq::EMPTY
        }),
        ..CardDef::EMPTY
    };
    static RETURN_DRIVER: CardDef = CardDef {
        number: "T537-MIDDLE-RETURN-DRIVER",
        name: "Return Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToDeckBottom {
                            iid: ctx.game.test_reference(1),
                            top: false,
                        },
                        crate::OpData::DeDigivolve {
                            iid: ctx.game.test_reference(1),
                            max: 2,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn extended() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE,
            &MATCH,
            &ENEMY,
            &OTHER,
            &TAMER,
            &DRIVER,
            &EVOLUTION,
            &LEVEL4,
            &QUALIFYING_OPTION,
            &MATERIAL,
            &LINK,
            &RETURN_DRIVER,
        ]);
        Registry::new(cards)
    }
    fn delete_self<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        input(e, r, Ok(Action::ActivateMain { iid: 10 }));
        finish(e, r, decline);
    }
    #[test]
    fn paid_protection_stops_opponent_return_and_de_digivolve() {
        let (mut g, _) = setup(0);
        let r = extended();
        g.players[0].battle[0] = Instance::new(1, vec![MATCH.number.into(), SOURCE.number.into()]);
        let mut e = Engine::new(g, &r);
        play(&mut e, &r, false);
        let mut g = e.game().clone();
        g.turn = 1;
        g.memory = -10;
        g.phase = Phase::Main;
        g.players[1].battle = vec![Instance::new(10, vec![RETURN_DRIVER.number.into()])];
        let mut e = Engine::new(g, &r);
        delete_self(&mut e, &r, false);
        assert_eq!(
            owned(&e, 0)
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack(),
            vec![MATCH.number.to_owned(), SOURCE.number.to_owned()]
        );
    }

    static NORMAL_SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-NORMAL-SOURCE",
        name: "Normal Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static WRONG_LEVEL: CardDef = CardDef {
        number: "T537-MIDDLE-WRONG-LEVEL",
        name: "Wrong Level",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(4),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    #[test]
    fn printed_normal_evolution_uses_the_actual_player_action_at_both_seats() {
        for seat in 0..2 {
            let (mut g, _) = setup(seat);
            let mut cards = crate::cards::all_cards();
            cards.extend([
                &SOURCE,
                &MATCH,
                &ENEMY,
                &OTHER,
                &TAMER,
                &DRIVER,
                &NORMAL_SOURCE,
                &WRONG_LEVEL,
            ]);
            let r = Registry::new(cards);
            g.players[seat].battle = vec![Instance::new(1, vec![NORMAL_SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            let a = Action::Digivolve {
                player: seat,
                hand_idx: 0,
                target: 1,
            };
            assert!(crate::legal_actions(&g, &r).unwrap().contains(&a));
            let mut e = Engine::new(g, &r);
            input(&mut e, &r, Ok(a));
            finish(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
        }
    }
    #[test]
    fn a_wrong_level_without_special_requirements_has_no_evolution_action() {
        let (mut g, _) = setup(0);
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE,
            &MATCH,
            &ENEMY,
            &OTHER,
            &TAMER,
            &DRIVER,
            &NORMAL_SOURCE,
            &WRONG_LEVEL,
        ]);
        let r = Registry::new(cards);
        g.players[0].battle = vec![Instance::new(1, vec![WRONG_LEVEL.number.into()])];
        g.players[0].hand = vec![CARD.number.into()];
        assert!(
            !crate::legal_actions(&g, &r)
                .unwrap()
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
    }

    #[test]
    fn special_traits_pay_two_the_mineral_rule_is_live_and_blocker_is_inherited() {
        static ICE: CardDef = CardDef {
            number: "T537-P215-ICE-SOURCE",
            name: "Ice Source",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            traits: &[TypeTrait::ICE_SNOW],
            ..CardDef::EMPTY
        };
        static MINERAL: CardDef = CardDef {
            number: "T537-P215-MINERAL-SOURCE",
            name: "Mineral Source",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            traits: &[TypeTrait::MINERAL],
            ..CardDef::EMPTY
        };
        for seat in 0..2 {
            for (source, accepted) in [
                (ICE.number, true),
                (MINERAL.number, true),
                ("ST16-05", true),
                (ENEMY.number, false),
                ("BT1-032", false),
            ] {
                let (mut g, _) = setup(seat);
                let mut cards = crate::cards::all_cards();
                cards.extend([
                    &SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER, &ICE, &MINERAL,
                ]);
                let r = Registry::new(cards);
                g.players[seat].battle = vec![Instance::new(1, vec![source.into()])];
                g.players[seat].hand = vec![CARD.number.into(), "BT1-039".into()];
                g.players[seat].trash.clear();
                let action = crate::legal_actions(&g, &r).unwrap().into_iter()
                    .find(|a| matches!(a, Action::Digivolve { player, hand_idx: 0, target: 1 } if *player == seat));
                assert_eq!(action.is_some(), accepted);
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, true);
                    assert_eq!(top_count(&e, seat, CARD.number), 1);
                    assert_eq!(e.game().memory, if seat == 0 { 8 } else { -8 });
                    let trait_ = crate::TraitRef::test_exact("鉱物型");
                    assert!(
                        crate::FieldCard::at(e.game(), &r, 1)
                            .unwrap()
                            .matches_trait(&trait_)
                    );
                    assert!(
                        !crate::FieldCard::at(e.game(), &r, 10)
                            .unwrap()
                            .matches_trait(&trait_)
                    );
                    assert!(!crate::has_keyword(e.game(), &r, 1, Property::Blocker));
                    input(
                        &mut e,
                        &r,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }),
                    );
                    finish(&mut e, &r, true);
                    assert_eq!(top_count(&e, seat, "BT1-039"), 1);
                    assert_eq!(e.game().memory, if seat == 0 { 5 } else { -5 });
                    assert!(crate::has_keyword(e.game(), &r, 1, Property::Blocker));
                    assert!(
                        !crate::FieldCard::at(e.game(), &r, 1)
                            .unwrap()
                            .matches_trait(&trait_)
                    );
                }
            }
        }
    }

    #[test]
    fn actual_move_and_digivolve_pay_for_protection_before_opposing_return_at_both_seats() {
        for seat in 0..2 {
            for moving in [false, true] {
                for (resource, zone, accept) in [
                    (MATCH.number, CardZone::Hand, true),
                    (MATCH.number, CardZone::Trash, true),
                    (MATCH.number, CardZone::Hand, false),
                    (SOURCE.number, CardZone::Hand, true),
                    (ENEMY.number, CardZone::Hand, true),
                ] {
                    let (mut g, _) = setup(seat);
                    let r = extended();
                    g.players[seat].deck = vec![ENEMY.number.into(); 20];
                    g.players[seat].battle = vec![Instance::new(
                        1,
                        vec![MATCH.number.into(), SOURCE.number.into()],
                    )];
                    g.players[1 - seat].battle =
                        vec![Instance::new(10, vec![RETURN_DRIVER.number.into()])];
                    g.players[seat].hand.clear();
                    g.players[seat].trash.clear();
                    if moving {
                        g.phase = Phase::Breeding;
                        g.players[seat].breeding = vec![Instance::new(4, vec![CARD.number.into()])];
                    } else {
                        g.players[seat]
                            .battle
                            .push(Instance::new(4, vec![MATCH.number.into()]));
                        g.players[seat].hand.push(CARD.number.into());
                    }
                    if zone == CardZone::Hand {
                        g.players[seat].hand.push(resource.into());
                    } else {
                        g.players[seat].trash.push(resource.into());
                    }
                    let mut e = Engine::new(g, &r);
                    if moving {
                        assert_eq!(
                            input(&mut e, &r, Ok(Action::AdvancePhase)),
                            StepResult::AwaitDecision
                        );
                        let d = e.decision().unwrap();
                        assert!(
                            matches!(d.kind.selection_kind(), DecisionKind::ChooseMode { labels, .. }
                            if labels.iter().map(|label| label.en.as_ref()).collect::<Vec<_>>() == vec!["nothing", "move"])
                        );
                        assert!(!matches!(
                            answer(&mut e, &r, Answer::Number(1)),
                            StepResult::Failed(_)
                        ));
                    } else {
                        assert!(!matches!(
                            input(
                                &mut e,
                                &r,
                                Ok(Action::Digivolve {
                                    player: seat,
                                    hand_idx: 0,
                                    target: 4,
                                })
                            ),
                            StepResult::Failed(_)
                        ));
                    }
                    let mut selected_target = false;
                    for _ in 0..40 {
                        let Some(d) = e.decision().cloned() else {
                            break;
                        };
                        let choice = if accept
                            && matches!(d.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options.contains(&1))
                        {
                            selected_target = true;
                            Answer::Iids(vec![1])
                        } else {
                            pick(&d.kind, !accept)
                        };
                        assert!(!matches!(answer(&mut e, &r, choice), StepResult::Failed(_)));
                    }
                    assert!(e.decision().is_none());
                    let paid = accept && resource == MATCH.number;
                    assert_eq!(selected_target, paid);
                    assert!(owned(&e, seat).breeding.is_empty());
                    let host = owned(&e, seat).battle.iter().find(|i| i.iid == 4).unwrap();
                    assert_eq!(host.stack_top().map(String::as_str), Some(CARD.number));
                    assert_eq!(
                        host.stack().len(),
                        usize::from(!moving) + 1 + usize::from(paid)
                    );
                    if paid {
                        assert_eq!(host.stack().first().map(String::as_str), Some(MATCH.number));
                        assert!(
                            !owned(&e, seat)
                                .hand
                                .iter()
                                .chain(owned(&e, seat).trash.iter())
                                .any(|c| c == MATCH.number)
                        );
                    }
                    assert_eq!(
                        e.game().memory,
                        if seat == 0 {
                            if moving { 10 } else { 8 }
                        } else {
                            if moving { -10 } else { -8 }
                        }
                    );
                    assert_eq!(
                        e.completed_steps()
                            .iter()
                            .flat_map(|s| s.events.iter())
                            .any(|event| matches!(event,
                        ClientEvent::EffectActivated { owner, effect_ref: Some(effect), .. }
                        if *owner == seat && effect.card == CARD.number && effect.id == "main-1")),
                        paid
                    );
                    assert!(!matches!(
                        input(&mut e, &r, Ok(Action::Pass)),
                        StepResult::Failed(_)
                    ));
                    finish(&mut e, &r, true);
                    assert_eq!(e.game().turn, 1 - seat);
                    assert_eq!(e.game().phase, Phase::Main);
                    assert!(!matches!(
                        input(&mut e, &r, Ok(Action::ActivateMain { iid: 10 })),
                        StepResult::Failed(_)
                    ));
                    finish(&mut e, &r, false);
                    let protected = owned(&e, seat).battle.iter().find(|i| i.iid == 1);
                    assert_eq!(protected.is_some(), paid);
                    if let Some(protected) = protected {
                        assert_eq!(
                            protected.stack(),
                            vec![MATCH.number.to_owned(), SOURCE.number.to_owned()]
                        );
                    } else {
                        assert_eq!(
                            owned(&e, seat).deck.first().map(|card| card.as_str()),
                            Some(SOURCE.number)
                        );
                    }
                    assert_eq!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event,
                        ClientEvent::EffectUnaffected { card, source }
                        if card.iid == Some(1) && source.card.as_deref() == Some(RETURN_DRIVER.number))), paid);
                }
            }
        }
    }
}
