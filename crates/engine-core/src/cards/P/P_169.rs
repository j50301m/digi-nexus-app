//! P-169 Close / クローズ — tamer; black; play cost 3.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: リベレイター.
//! Digivolve: [].
//! Effect (en): [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.[All Turns] When effects trash digivolution cards from any of your [Mineral] or [Rock] trait Digimon, by suspending this Tamer, place 1 card with the [Mineral] or [Rock] trait from your trash as any of those Digimon's bottom digivolution card.
//! Effect (ja): 【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。【お互いのターン】特徴に「鉱物型」/「鉱石型」を持つ自分のデジモンの進化元が効果で破棄されたとき、このテイマーをレストさせることで、自分のトラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード1枚をそのデジモンの進化元の下に置く。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): [Security] Play this card without paying the cost.
//! Security (ja): 【セキュリティ】このカードをコストを支払わずに登場させる。

use crate::card_query::catalog::p_169 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_169::*;

fn memory(ctx: &Ctx) -> RunResult {
    Ok(if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    })
}
fn triggered(ctx: &Ctx) -> bool {
    let Event::DigivolutionCardTrashed { hosts } = &ctx.event else {
        return false;
    };
    hosts.iter().any(|(_, facts)| {
        facts.owner == ctx.controller
            && facts.is_digimon
            && (facts.matches_trait(&query::MINERAL) || facts.matches_trait(&query::ROCK))
    })
}
fn recipients(ctx: &Ctx) -> Vec<Iid> {
    let Event::DigivolutionCardTrashed { hosts } = &ctx.event else {
        return Vec::new();
    };
    hosts
        .iter()
        .filter(|(iid, f)| {
            f.owner == ctx.controller
                && f.is_digimon
                && (f.matches_trait(&query::MINERAL) || f.matches_trait(&query::ROCK))
                && ctx.game.battle(ctx.controller).any(|i| &i.iid() == iid)
                && top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.is_digimon())
        })
        .map(|(i, _)| i.clone())
        .collect()
}
static STORE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let hosts = recipients(ctx);
        if hosts.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let cards = ctx
            .game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    query::CARD_MINERAL.matches(&d) || query::CARD_ROCK.matches(&d)
                })
            })
            .map(|(i, c)| (i, c.clone()))
            .collect::<Vec<_>>();
        if cards.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(&index) = ctx
            .pick_from_cards_prompt(
                cards.iter().map(|(_, c)| c.clone()).collect(),
                1,
                1,
                &CARD_PICK,
            )?
            .first()
            .and_then(|i| cards.get(*i).map(|(i, _)| i))
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Selected,
            below_top: false,
            player: ctx.controller,
            indices: vec![index],
            host,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-169",
    name: "クローズ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When effects trash digivolution cards from any of your [Mineral] or [Rock] trait Digimon, by suspending this Tamer, place 1 card with the [Mineral] or [Rock] trait from your trash as any of those Digimon's bottom digivolution card.",
                "【お互いのターン】特徴に「鉱物型」/「鉱石型」を持つ自分のデジモンの進化元が効果で破棄されたとき、このテイマーをレストさせることで、自分のトラッシュから、特徴に「鉱物型」/「鉱石型」を持つカード1枚をそのデジモンの進化元の下に置く。",
                "【雙方回合】我方擁有「礦物型」/「礦石型」特徵的數碼寶貝的進化元因效果被廢除時，使此馴獸師休息，從我方廢卡區中，將1張擁有「礦物型」/「礦石型」特徵的卡片放置在該數碼寶貝的進化元下面。",
                "【双方的回合】当我方拥有“矿物型”/“矿石型”特征的数码宝贝进化源因效果被丢弃时，可将此驯兽师转换为休息状态，并从我方的废弃区中，将1张拥有“矿物型”/“矿石型”特征的卡牌置于该数码宝贝的进化源最下方。",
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
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| memory(ctx),
            },
        ),
        Effect::staged(
            When::DigivolutionCardTrashed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(triggered)),
                stages: &STORE,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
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

    #[test]
    fn q4277_real_landramon_fee_accepts_any_trashed_under_of_mineral_host() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![MATCH.number.into(), "P-167".into()]),
            Instance::new(2, vec!["P-169".into()]),
        ];
        g.players[0].trash = vec![MATCH.number.into()];
        g.players[0].hand.clear();
        g.phase = Phase::Breeding;
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::AdvancePhase));
        finish(&mut e, &r, false);
        assert!(e.game().players[0].battle[1].suspended);
        assert!(e.game().players[0].battle[0].stack().len() >= 2);
    }
    #[test]
    fn already_resting_tamer_does_not_move_trash() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![MATCH.number.into(), "P-167".into()]),
            Instance::new(2, vec!["P-169".into()]).with_suspended(true),
        ];
        g.players[0].trash = vec![MATCH.number.into()];
        g.players[0].hand.clear();
        g.phase = Phase::Breeding;
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::AdvancePhase));
        finish(&mut e, &r, false);
        assert_eq!(e.game().players[0].trash.len(), 2);
    }
    #[test]
    fn security_plays_tamer_without_cost() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.clear();
        g.players[0].hand.clear();
        g.players[0].security = vec![SecCard::down("P-169".into())];
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 10,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(&mut e, &r, true);
        assert_eq!(e.game().players[0].battle[0].stack_top().unwrap(), "P-169");
    }

    #[test]
    fn ice_statue_departed_host_does_not_cancel_payable_tamer_suspension() {
        let (mut game, registry) = setup();
        game.turn = 1;
        game.memory = -10;
        game.players[0].hand.clear();
        game.players[0].battle = vec![
            Instance::new(1, vec!["ST1-03".into(), "P-167".into()]),
            Instance::new(2, vec!["P-169".into()]),
        ];
        game.players[0].trash = vec!["P-144".into()];
        game.players[1].battle = vec![Instance::new(10, vec!["ST2-02".into()])];
        game.players[1].hand = vec!["BT11-099".into()];
        game.ensure_next_iid(100);
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::UseOption {
                    player: 1,
                    hand_idx: 0
                })
            ),
            StepResult::AwaitDecision
        );
        answer(&mut engine, &registry, Answer::Iids(vec![1]));
        answer(&mut engine, &registry, Answer::Iids(vec![1]));
        assert!(engine.game().players[0].battle.iter().all(|i| i.iid != 1));
        assert!(
            engine.game().players[0]
                .hand
                .iter()
                .any(|c| c.number() == "P-167")
        );
        let decision = engine
            .decision()
            .expect("triggered Close still offers its payable cost");
        assert_eq!(decision.chooser, 0);
        assert_eq!(decision.prompt.source_iid, Some(2));
        assert_eq!(decision.prompt.source.as_deref(), Some("P-169"));
        let payment = pick(&decision.kind, false);
        answer(&mut engine, &registry, payment);
        finish(&mut engine, &registry, false);
        assert!(
            engine.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert!(
            engine.game().players[0]
                .trash
                .iter()
                .any(|c| c.number() == "P-144")
        );
    }
}
