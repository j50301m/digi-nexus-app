//! P-220 ミレニアモン — digimon; colors red,black; play/use cost 14.
//! Level 7; DP 14000; Mega; Virus; traits 合成型/DM/Ver.3/Ver.5.
//! Normal digivolution: [{"colors": ["red", "black"], "cost": 4, "level": 6}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Kimeramon]: Cost 6[DNA Digivolve] [Kimeramon] + [Machinedramon]: Cost 0
//! effect (en): ＜Reboot＞ ＜Blocker＞[On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, you may delete 1 Digimon.[On Deletion] By returning 3 [Composite], [Wicked God] or [DM] trait cards from your trash to the bottom of the deck, you may play 2 level 6 or lower [Composite], [Ver.3] or [Ver.5] trait Digimon cards from your trash without paying the costs. This effect can't play cards of the same level.
//! effect (en): [Special Play Condition] Assembly -6: 3 [Composite]/[Ver.3]/[Ver.5] trait Digimon cards w/different levels
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「キメラモン」:コスト6〔ジョグレス〕「キメラモン」+「ムゲンドラモン」:コスト0
//! effect (ja): ≪再起動≫≪ブロッカー≫【登場時】【進化時】相手のデジモン1体を≪退化2≫。その後、デジモン1体を消滅できる。【消滅時】自分のトラッシュから、特徴に「合成型」/「邪神型」/「DM」を持つカード3枚をデッキの下に戻すことで、自分のトラッシュから、特徴に「合成型」/「Ver.3」/「Ver.5」を持つLv.6以下のデジモンカード2枚をコストを支払わずに登場できる。この効果では、Lv.の同じカードは登場できない。
//! effect (ja): [特殊登場] アセンブリ-6:特徴に「合成型」/「Ver.3」/「Ver.5」を持つLv.の異なるデジモンカード3枚
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「基米拉獸」:消耗值6〔合體進化〕「基米拉獸」+「機械邪龍獸」:消耗值0《再起動》《格擋》【登場時】【進化時】將對方1隻數碼寶貝《退化2》。之後，可以消滅1隻數碼寶貝。【消滅時】從我方廢卡區中，將3張擁有「合成型」/「邪神型」/「DM」特徵的卡片放回卡組下面，從我方廢卡區中，2張擁有「合成型」/「Ver.3」/「Ver.5」特徵Lv.6以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果，無法使相同Lv.的卡片登場。集結-6:擁有「合成型」/「Ver.3」/「Ver.5」特徵Lv.不同的數碼寶貝卡3張
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“奇美拉兽”：费用6
//! effect (zh-Hans): 〔合步〕“奇美拉兽”+“无限龙兽”：费用0
//! effect (zh-Hans): 《重启》《阻挡者》
//! effect (zh-Hans): 【登场时】【进化时】将对方的1只数码宝贝《退化2》。此后，可以消灭1只数码宝贝。
//! effect (zh-Hans): 【消灭时】可从我方的废弃区中，将3张拥有“合成型”/“邪神型”/“DM”特征的卡牌放回到卡组最下方，并可以从我方的废弃区中，不支付费用登场2张拥有“合成型”/“Ver.3”/“Ver.5”特征且等级不高于Lv.6的数码宝贝卡牌。通过此效果无法登场Lv.数值相同的卡牌。
//! effect (zh-Hans): 【组装-6：3张拥有“合成型”/“Ver.3”/“Ver.5”特征且Lv.数值不同的数码宝贝卡牌】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q5764: はい、消滅できます。

use crate::card_query::catalog::p_220 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_220::*;

fn delete(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::any_digimon(), true, &TARGET)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Delete { iid }])
        }))
}
fn evolve(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DE_DIGIVOLVE)? {
        Ok(Outcome::then_sequence(
            vec![Op::DeDigivolve { iid, max: 2 }],
            |ctx, _| delete(ctx),
        ))
    } else {
        delete(ctx)
    }
}
fn material(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && (query::PLAY_COMPOSITE.matches(&d) || query::VER3.matches(&d) || query::VER5.matches(&d))
}
fn revive(ctx: &Ctx) -> RunResult {
    let cards: Vec<_> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_level().at_most(6) && material(d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let mut combos = vec![];
    for (a, (_, ca)) in cards.iter().enumerate() {
        for (b, (_, cb)) in cards.iter().enumerate().skip(a.saturating_add(1)) {
            if ctx
                .registry
                .get(ca)
                .zip(ctx.registry.get(cb))
                .is_some_and(|(a, b)| !a.printed_level().equal_to(b.printed_level()))
            {
                combos.push(vec![a, b]);
            }
        }
    }
    if combos.is_empty() {
        combos = (0..cards.len()).map(|i| vec![i]).collect();
    }
    combos.push(vec![]);
    let selected = ctx.for_play(
        ctx.controller,
        CardZone::Trash,
        ctx.pick_grouped_combinations_prompt(
            cards.iter().map(|(_, c)| c.clone()).collect(),
            vec![PromptGroup::selection(
                &PLAY,
                (0..cards.len()).collect(),
                (0, 2),
            )],
            vec![CardZone::Trash; cards.len()],
            combos,
            &PLAY,
        ),
    )?;
    let sources = selected
        .iter()
        .filter_map(|i| cards.get(*i))
        .map(|(index, _)| PlaySource::Zone {
            player: ctx.controller,
            zone: Zone::Trash,
            index: *index,
        })
        .collect();
    Ok(ops_or_nothing(
        Simultaneous::PlayWithoutPaying {
            sources,
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops(),
    ))
}
static RETURN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        count: CostCardCount::Exact(3),
        accept: |d| {
            query::COMPOSITE.matches(&d) || query::WICKED.matches(&d) || query::DM.matches(&d)
        },
        prompt: &COST,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| revive(ctx)),
});

pub static CARD: CardDef = CardDef {
    number: "P-220",
    name: "ミレニアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    play_cost: CardNumber::new(14),
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::COMPOSITE,
        TypeTrait::DM,
        TypeTrait::VER_3,
        TypeTrait::VER_5,
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: None,
        },
        right: DnaSourceSpec {
            color: None,
            level: None,
        },
        cost: 0,
    }],
    dna_card_reqs: &[[
        Some(DnaCardReq::Is("キメラモン")),
        Some(DnaCardReq::Is("ムゲンドラモン")),
    ]],
    assembly: Some(AssemblyReq {
        discount: 6,
        distinct_names: false,
        materials: AssemblyMaterials::DifferentLevels {
            count: 3,
            is: material,
            max_level: None,
        },
    }),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("キメラモン"),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Reboot, Property::Blocker],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| evolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| evolve(ctx),
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN,
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, you may delete 1 Digimon.",
                "【登場時】【進化時】相手のデジモン1体を≪退化2≫。その後、デジモン1体を消滅できる。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化2》。之後，可以消滅1隻數碼寶貝。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化2》。此后，可以消灭1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] By returning 3 [Composite], [Wicked God] or [DM] trait cards from your trash to the bottom of the deck, you may play 2 level 6 or lower [Composite], [Ver.3] or [Ver.5] trait Digimon cards from your trash without paying the costs. This effect can't play cards of the same level.",
                "【消滅時】自分のトラッシュから、特徴に「合成型」/「邪神型」/「DM」を持つカード3枚をデッキの下に戻すことで、自分のトラッシュから、特徴に「合成型」/「Ver.3」/「Ver.5」を持つLv.6以下のデジモンカード2枚をコストを支払わずに登場できる。この効果では、Lv.の同じカードは登場できない。",
                "【消滅時】從我方廢卡區中，將3張擁有「合成型」/「邪神型」/「DM」特徵的卡片放回卡組下面，從我方廢卡區中，2張擁有「合成型」/「Ver.3」/「Ver.5」特徵Lv.6以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果，無法使相同Lv.的卡片登場。",
                "【消灭时】可从我方的废弃区中，将3张拥有“合成型”/“邪神型”/“DM”特征的卡牌放回到卡组最下方，并可以从我方的废弃区中，不支付费用登场2张拥有“合成型”/“Ver.3”/“Ver.5”特征且等级不高于Lv.6的数码宝贝卡牌。通过此效果无法登场Lv.数值相同的卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Reboot＞ ＜Blocker＞",
                "≪再起動≫≪ブロッカー≫",
                "《再起動》《格擋》",
                "《重启》《阻挡者》\n",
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
                options,
                groups,
                combos,
                allow_none,
                min_total,
                zones,
                zone_limits,
                ..
            } => Answer::Indices(if decline && *allow_none {
                vec![]
            } else if let Some(c) = combos.first() {
                c.clone()
            } else {
                let mut limits = groups
                    .iter()
                    .map(|g| MaterialLimit {
                        min: usize::from(g.min),
                        indices: g.eligible.clone(),
                        max: usize::from(g.max),
                    })
                    .collect::<Vec<_>>();
                limits.extend(zone_limits.iter().map(|limit| {
                    MaterialLimit {
                        min: 0,
                        indices: zones
                            .iter()
                            .enumerate()
                            .filter_map(|(i, zone)| (*zone == limit.zone).then_some(i))
                            .collect(),
                        max: limit.max,
                    }
                }));
                let constraints = MaterialConstraints {
                    eligible: (0..options.len())
                        .map(|i| {
                            groups
                                .iter()
                                .enumerate()
                                .filter_map(|(g, group)| group.eligible.contains(&i).then_some(g))
                                .collect()
                        })
                        .collect(),
                    capacities: groups.iter().map(|g| usize::from(g.max)).collect(),
                    wildcards: vec![],
                    conflicts: vec![],
                    limits,
                };
                constraints
                    .complete_selection(&[], usize::from(*min_total))
                    .expect("the actual grouped window must have a complete selection")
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
        panic!(
            "actual choices did not finish: decision={:?}, turn={}, own_hand={}, own_trash={}",
            e.decision(),
            e.game().turn,
            e.game().players[e.game().turn].hand.len(),
            e.game().players[e.game().turn].trash.len()
        )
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
    fn play_choosing_own_digimon<'r>(e: &mut Engine<'r>, r: &'r Registry) {
        let player = e.game().turn;
        input(e, r, Ok(Action::PlayFromHand { player, idx: 0 }));
        let mut selected = false;
        for _ in 0..80 {
            let Some(d) = e.decision().cloned() else {
                assert!(
                    selected,
                    "the actual either-player target choice must be reached"
                );
                return;
            };
            let explicit = matches!(d.kind.selection_kind(),DecisionKind::ChooseDigimon{options,..}if options.contains(&1));
            let a = if explicit {
                selected = true;
                let target = Answer::Iids(vec![1]);
                if matches!(&d.kind, DecisionKind::Optional { .. }) {
                    Answer::Optional(Some(Box::new(target)))
                } else {
                    target
                }
            } else if matches!(
                d.kind.selection_kind(),
                DecisionKind::ChooseNumber { min: 1, max: 2, .. }
            ) {
                Answer::Number(2)
            } else {
                pick(&d.kind, false)
            };
            assert!(!matches!(answer(e, r, a), StepResult::Failed(_)));
        }
        panic!("actual choices did not finish: {:?}", e.decision());
    }
    #[test]
    fn actual_on_play_or_option_main_at_both_seats() {
        for seat in 0..2 {
            let (mut g, r) = setup(seat);
            g.players[1 - seat].battle[0] = Instance::new(
                10,
                vec![
                    MATCH.number.into(),
                    SOURCE.number.into(),
                    OTHER.number.into(),
                ],
            );
            let mut e = Engine::new(g, &r);
            play_choosing_own_digimon(&mut e, &r);
            assert!(!owned(&e, seat).battle.iter().any(|i| i.iid == 1));
            assert_eq!(e.game().players[1 - seat].battle.len(), 2);
            assert_eq!(
                e.game().players[1 - seat].battle[0].stack(),
                vec![MATCH.number.to_owned()]
            );
            let events: Vec<_> = e
                .completed_steps()
                .iter()
                .flat_map(|s| s.events.iter())
                .collect();
            let peeled = events.iter().position(|event| matches!(event, crate::ClientEvent::StackTrashed { card, cards, de_digivolve: true } if card.iid == Some(10) && cards.len() == 2 && cards.iter().any(|c| c == OTHER.number) && cards.iter().any(|c| c == SOURCE.number))).unwrap();
            let own_deleted = events.iter().position(|event| matches!(event, crate::ClientEvent::Deleted { card, .. } if card.iid == Some(1))).unwrap();
            assert!(peeled < own_deleted);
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
    fn deletion_returns_three_actual_fee_cards_and_plays_different_levels_together() {
        let (mut g, _) = setup(0);
        let r = extended();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        g.players[0].trash = vec![
            MATERIAL.number.into(),
            MATERIAL.number.into(),
            MATERIAL.number.into(),
            MATCH.number.into(),
            SOURCE.number.into(),
        ];
        g.players[1].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
        let mut e = Engine::new(g, &r);
        delete_self(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, MATCH.number), 1);
        assert_eq!(top_count(&e, 0, SOURCE.number), 1);
        assert_eq!(
            owned(&e, 0)
                .trash
                .iter()
                .filter(|c| *c == MATERIAL.number)
                .count(),
            0
        );
        assert_eq!(
            owned(&e, 0)
                .deck
                .iter()
                .filter(|c| *c == MATERIAL.number)
                .count(),
            3
        );
        assert!(
            e.completed_steps()
                .iter()
                .flat_map(|s| s.events.iter())
                .any(|v| matches!(v, crate::ClientEvent::Played { .. }))
        );
    }
    #[test]
    fn assembly_accepts_three_distinct_levels_and_rejects_duplicate_levels() {
        for duplicate in [false, true] {
            let (mut g, _) = setup(0);
            let r = extended();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].trash = vec![
                MATCH.number.into(),
                SOURCE.number.into(),
                if duplicate {
                    MATCH.number
                } else {
                    EVOLUTION.number
                }
                .into(),
            ];
            let a = Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![],
            };
            assert_eq!(
                crate::legal_actions(&g, &r).unwrap().contains(&a),
                !duplicate
            );
            if !duplicate {
                let mut e = Engine::new(g, &r);
                input(&mut e, &r, Ok(a));
                finish(&mut e, &r, false);
                assert_eq!(top_count(&e, 0, CARD.number), 1);
                assert_eq!(e.game().memory, 2);
                assert_eq!(
                    owned(&e, 0)
                        .battle
                        .iter()
                        .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                        .unwrap()
                        .stack()
                        .len(),
                    4
                );
            }
        }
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
        level: CardNumber::new(6),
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
        level: CardNumber::new(7),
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
    fn opponent_trash_never_funds_the_own_three_card_fee_at_both_seats() {
        for seat in 0..2 {
            for own_prior in [0usize, 1] {
                let (mut g, _) = setup(seat);
                let r = extended();
                let actor = 1 - seat;
                g.turn = actor;
                g.memory = if actor == 0 { 10 } else { -10 };
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[seat].trash = vec![MATERIAL.number.into(); own_prior];
                g.players[actor].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
                g.players[actor].trash =
                    vec![MATERIAL.number.into(); if own_prior == 0 { 2 } else { 3 }];
                let mut e = Engine::new(g, &r);
                let opponent_before = serde_json::to_value(&e.game().players[actor].trash).unwrap();
                input(&mut e, &r, Ok(Action::ActivateMain { iid: 10 }));
                for _ in 0..80 {
                    let Some(d) = e.decision().cloned() else {
                        break;
                    };
                    assert!(
                        !d.prompt
                            .effect_ref
                            .as_ref()
                            .is_some_and(|f| f.card == CARD.number && f.id == "main-2"),
                        "no fee activation or payment choice is legal without three own cards"
                    );
                    answer(&mut e, &r, pick(&d.kind, false));
                }
                assert!(e.decision().is_none());
                assert!(owned(&e, seat).battle.is_empty());
                assert_eq!(owned(&e, seat).trash.len(), own_prior + 1);
                assert_eq!(owned(&e, seat).deck.len(), 20);
                assert_eq!(
                    serde_json::to_value(&e.game().players[actor].trash).unwrap(),
                    opponent_before
                );
                assert!(owned(&e, seat).trash.iter().any(|c| c == CARD.number));
            }
        }
    }
    #[test]
    fn exact_own_three_can_include_this_card_before_two_actual_different_level_plays() {
        for seat in 0..2 {
            let (mut g, _) = setup(seat);
            let r = extended();
            let actor = 1 - seat;
            g.turn = actor;
            g.memory = if actor == 0 { 10 } else { -10 };
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].trash = vec![
                MATERIAL.number.into(),
                MATERIAL.number.into(),
                MATCH.number.into(),
                SOURCE.number.into(),
            ];
            g.players[actor].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
            g.players[actor].trash = vec![MATERIAL.number.into(); 3];
            let mut e = Engine::new(g, &r);
            let opponent_before = serde_json::to_value(&e.game().players[actor].trash).unwrap();
            input(&mut e, &r, Ok(Action::ActivateMain { iid: 10 }));
            let mut paid_this_card = false;
            for _ in 0..80 {
                let Some(d) = e.decision().cloned() else {
                    break;
                };
                let a = if let DecisionKind::ChooseCards {
                    options, min, max, ..
                } = d.kind.selection_kind()
                {
                    if *min == 3
                        && *max == 3
                        && d.prompt
                            .effect_ref
                            .as_ref()
                            .is_some_and(|f| f.card == CARD.number && f.id == "main-2")
                    {
                        let mut indices = options
                            .iter()
                            .enumerate()
                            .filter_map(|(i, c)| (c == MATERIAL.number).then_some(i))
                            .take(2)
                            .collect::<Vec<_>>();
                        indices.push(options.iter().position(|c| c == CARD.number).unwrap());
                        assert_eq!(indices.len(), 3);
                        paid_this_card = true;
                        let a = Answer::Indices(indices);
                        if matches!(&d.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(Some(Box::new(a)))
                        } else {
                            a
                        }
                    } else {
                        pick(&d.kind, false)
                    }
                } else {
                    pick(&d.kind, false)
                };
                answer(&mut e, &r, a);
            }
            assert!(e.decision().is_none());
            assert!(paid_this_card);
            assert_eq!(top_count(&e, seat, MATCH.number), 1);
            assert_eq!(top_count(&e, seat, SOURCE.number), 1);
            assert_eq!(owned(&e, seat).battle.len(), 2);
            assert_eq!(
                owned(&e, seat)
                    .deck
                    .iter()
                    .filter(|c| *c == MATERIAL.number)
                    .count(),
                2
            );
            assert_eq!(
                owned(&e, seat)
                    .deck
                    .iter()
                    .filter(|c| *c == CARD.number)
                    .count(),
                1
            );
            assert_eq!(
                serde_json::to_value(&e.game().players[actor].trash).unwrap(),
                opponent_before
            );
            assert!(!owned(&e, seat).trash.iter().any(|c| c == CARD.number));
        }
    }
    #[test]
    fn exact_own_three_may_be_paid_even_without_a_followup_play_candidate() {
        for seat in 0..2 {
            let (mut g, _) = setup(seat);
            let r = extended();
            let actor = 1 - seat;
            g.turn = actor;
            g.memory = if actor == 0 { 10 } else { -10 };
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].trash = vec![MATERIAL.number.into(); 2];
            g.players[actor].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
            let mut e = Engine::new(g, &r);
            delete_self(&mut e, &r, false);
            assert!(owned(&e, seat).battle.is_empty());
            assert!(owned(&e, seat).trash.is_empty());
            assert_eq!(owned(&e, seat).deck.len(), 23);
            assert_eq!(
                owned(&e, seat)
                    .deck
                    .iter()
                    .filter(|c| *c == CARD.number)
                    .count(),
                1
            );
        }
    }

    #[test]
    fn named_kimeramon_and_dna_routes_pay_their_exact_costs_and_refuse_wrong_names() {
        for seat in 0..2 {
            for (dna, source, accepted) in [
                (false, "BT2-077", true),
                (false, SOURCE.number, false),
                (true, "BT2-077", true),
                (true, SOURCE.number, false),
            ] {
                let (mut g, r) = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![source.into()])];
                if dna {
                    g.players[seat]
                        .battle
                        .push(Instance::new(2, vec!["BT2-066".into()]));
                }
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash.clear();
                let action = crate::legal_actions(&g, &r).unwrap().into_iter().find(|a| {
                    if dna { matches!(a, Action::DnaDigivolve { player, hand_idx: 0, sources: [1, 2] } if *player == seat) }
                    else { matches!(a, Action::Digivolve { player, hand_idx: 0, target: 1 } if *player == seat) }
                });
                assert_eq!(action.is_some(), accepted);
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, true);
                    let host = owned(&e, seat)
                        .battle
                        .iter()
                        .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                        .unwrap()
                        .iid;
                    let memory = if dna { 10 } else { 4 };
                    assert_eq!(e.game().memory, if seat == 0 { memory } else { -memory });
                    for keyword in [Property::Reboot, Property::Blocker] {
                        assert!(crate::has_keyword(e.game(), &r, host, keyword));
                        assert!(!crate::has_keyword(e.game(), &r, 10, keyword));
                    }
                }
            }
        }
    }
}
