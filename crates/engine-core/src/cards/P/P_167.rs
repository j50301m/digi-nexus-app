//! P-167 Landramon / ランドラモン — digimon; black; play cost 4.
//! Level: 4; DP: 4000; Form: Champion; Attribute: Virus; Traits: 鉱物型/リベレイター.
//! Digivolve: [{"colors": ["black"], "cost": 2, "level": 3}].
//! Effect (en): [Start of Your Main Phase] [When Digivolving] By trashing 1 [Mineral] or [Rock] trait card from any of your Digimon's digivolution cards, reveal the top 3 cards of your deck. Among them, add 1 [Mineral] or [Rock] trait card to the hand or place 1 such card as this Digimon's bottom digivolution card. Return the rest to the top or bottom of the deck.
//! Effect (ja): 【自分のメインフェイズ開始時】【進化時】自分のデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード1枚を破棄することで、自分のデッキの上から3枚オープンする。その中の特徴に「鉱物型」/「鉱石型」を持つカード1枚を手札に加えるか、このデジモンの進化元の下に置く。残りはデッキの上か下だけに戻す。
//! Inherited (en): When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! Inherited (ja): このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、相手のデジモン1体を≪退化1≫。
//! Security (en): none
//! Security (ja): none

use crate::card_query::catalog::p_167 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_167::*;

fn mineral(d: &impl CardTraits) -> bool {
    query::MINERAL.matches(d) || query::ROCK.matches(d)
}
fn route(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch);
    let pick = pick_cards_from_revealed_where(ctx, &reveal, mineral, 1, 1, &CARD_PICK)?;
    let Some(offset) = pick.first().copied() else {
        return return_owned_revealed_top_or_bottom(ctx, batch);
    };
    let host = ctx.self_iid.clone();
    let mode = if host.is_some() {
        ctx.with_revealed(
            &reveal,
            ctx.pick_mode_prompt(&[&TO_HAND, &UNDER], &DESTINATION),
        )?
    } else {
        0
    };
    let op = if let Some(host) = host.filter(|_| mode == 1) {
        Op::PlaceRevealedUnder {
            batch: batch.clone(),
            offsets: vec![offset],
            host,
            below_top: false,
        }
    } else {
        Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: vec![offset],
        }
    };
    Ok(Outcome::then_sequence(vec![op], move |ctx, _| {
        return_owned_revealed_top_or_bottom(ctx, batch)
    }))
}
static SEARCH: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
        accept: Some(|d| mineral(&d)),
        count: CostCardCount::Exact(1),
        prompt: &COST_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::then_sequence(
            vec![Op::BeginReveal {
                player: ctx.controller,
                n: 3,
            }],
            |ctx, a| {
                a.reveal_batch(0)
                    .map_or(Ok(Outcome::Nothing), |batch| route(ctx, batch))
            },
        ))
    }),
});
fn inherited(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { source_host, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !source_host.is_digimon
        || !(source_host.matches_trait(&query::HOST_MINERAL)
            || source_host.matches_trait(&query::HOST_ROCK))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DE_DIGIVOLVE)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "P-167",
    name: "ランドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::MINERAL, TypeTrait::LIBERATOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        cost: 2,
        level: Some(3),
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [When Digivolving]",
                "【自分のメインフェイズ開始時】【進化時】",
                "【我方主要階段開始時】【進化時】",
                "【我方的主要阶段开始时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [When Digivolving] By trashing 1 [Mineral] or [Rock] trait card from any of your Digimon's digivolution cards, reveal the top 3 cards of your deck. Among them, add 1 [Mineral] or [Rock] trait card to the hand or place 1 such card as this Digimon's bottom digivolution card. Return the rest to the top or bottom of the deck.",
                "【自分のメインフェイズ開始時】【進化時】自分のデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード1枚を破棄することで、自分のデッキの上から3枚オープンする。その中の特徴に「鉱物型」/「鉱石型」を持つカード1枚を手札に加えるか、このデジモンの進化元の下に置く。残りはデッキの上か下だけに戻す。",
                "【我方主要階段開始時】【進化時】從我方數碼寶貝的進化元中，廢除1張擁有「礦物型」/「礦石型」特徵的卡片，並從我方卡組最上面翻開3張卡片。將其中1張擁有「礦物型」/「礦石型」特徵的卡片加入手牌、或放置在此數碼寶貝的進化元下面。其餘卡片只放回卡組上面或下面。",
                "【我方的主要阶段开始时】【进化时】可从我方数码宝贝的进化源中，丢弃1张拥有“矿物型”/“矿石型”特征的卡牌，并翻开我方卡组最上方的3张卡牌。将其中1张拥有“矿物型”/“矿石型”特征的卡牌加入手牌，或置于此数码宝贝进化源的最下方。剩余的卡牌仅放回到卡组最上方或最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、相手のデジモン1体を≪退化1≫。",
                "這張卡片因效果而從擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中被廢除時，將對方1隻數碼寶貝《退化1》。",
                "当此卡牌因效果从拥有“矿物型”/“矿石型”特征的数码宝贝进化源中被丢弃时，将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SEARCH,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SEARCH,
            },
        ),
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited(ctx),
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

    fn evolve<'r>(engine: &mut Engine<'r>, registry: &'r Registry) {
        input(
            engine,
            registry,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        );
        finish(engine, registry, false);
    }
    #[test]
    fn actual_digivolve_pays_matching_under_then_reveals_and_returns_rest() {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec![MATCH.number.into(), SOURCE.number.into()]);
        g.players[0].deck = vec!["BT1-010".into(), MATCH.number.into(), "BT1-010".into()];
        let mut e = Engine::new(g, &r);
        evolve(&mut e, &r);
        assert!(e.game().players[0].trash.iter().any(|c| c == MATCH.number));
        assert!(e.game().players[0].hand.iter().any(|c| c == MATCH.number));
        assert_eq!(e.game().players[0].deck.len(), 1);
    }
    #[test]
    fn no_payable_matching_under_never_reveals() {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec!["BT2-055".into()]);
        let mut e = Engine::new(g, &r);
        evolve(&mut e, &r);
        assert_eq!(e.game().players[0].deck.len(), 11);
    }
    #[test]
    fn inherited_trash_uses_former_host_trait() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![Instance::new(1, vec!["P-167".into(), "P-167".into()])];
        g.players[1].battle = vec![Instance::new(10, vec!["BT1-010".into(), "BT1-023".into()])];
        g.players[0].hand.clear();
        g.phase = Phase::Breeding;
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::AdvancePhase));
        finish(&mut e, &r, false);
        assert_eq!(
            e.game().players[1].battle[0].stack_top().unwrap(),
            "BT1-010"
        );
    }
}
