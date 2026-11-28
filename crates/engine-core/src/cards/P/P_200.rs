//! P-200 Kanan Yuki / 結城カナン — tamer; green.
//! Lv: None; DP: None; play cost: 3; form: None; attribute: None.
//! Traits: TS.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] If you have 4 or less memory, suspend 1 of your opponent's Digimon.[Your Turn] When any of your Digimon would digivolve into a Digimon card with the [TS] trait, by suspending this Tamer, reduce the digivolution cost by 1.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】メモリーが4以下なら、相手のデジモン1体をレストさせる。【自分のターン】自分のデジモンが特徴に「TS」を持つデジモンカードに進化するとき、このテイマーをレストさせることで、支払う進化コスト-1。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わずに登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】若記憶體在4以下，使對方1隻數碼寶貝休息。【我方回合】我方數碼寶貝進化成擁有「TS」特徵的數碼寶貝卡時，使此馴獸師休息，耗費進化消耗值-1。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】若内存值不多于4，则将对方的1只数码宝贝转换为休息状态。
//! effect (zh-Hans): 【我方的回合】当我方数码宝贝将要进化成拥有“TS”特征的数码宝贝时，可将此驯兽师转换为休息状态，并使需支付的进化费用-1。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。

use crate::card_query::catalog::p_200 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_200::*;

fn start(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    };
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::Suspend { iid }])
        }))
}
static REDUCE: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.game.turn() == ctx.controller
            && your_digimon_is_digivolving(ctx)
            && matches!(&ctx.event,Event::WouldDigivolve{into,..}if ctx.registry.get(into).is_some_and(|d|d.is_digimon_card()&&query::TS.matches(&d)))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(1)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "P-200",
    name: "結城カナン",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::TS],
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
                "[Start of Your Main Phase] If you have 4 or less memory, suspend 1 of your opponent's Digimon.",
                "【自分のメインフェイズ開始時】メモリーが4以下なら、相手のデジモン1体をレストさせる。",
                "【我方主要階段開始時】若記憶體在4以下，使對方1隻數碼寶貝休息。",
                "【我方的主要阶段开始时】若内存值不多于4，则将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon would digivolve into a Digimon card with the [TS] trait, by suspending this Tamer, reduce the digivolution cost by 1.",
                "【自分のターン】自分のデジモンが特徴に「TS」を持つデジモンカードに進化するとき、このテイマーをレストさせることで、支払う進化コスト-1。",
                "【我方回合】我方數碼寶貝進化成擁有「TS」特徵的數碼寶貝卡時，使此馴獸師休息，耗費進化消耗值-1。",
                "【我方的回合】当我方数码宝贝将要进化成拥有“TS”特征的数码宝贝时，可将此驯兽师转换为休息状态，并使需支付的进化费用-1。",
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
                run: |ctx| start(ctx),
            },
        ),
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &REDUCE,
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
    fn tamer_suspend_reduces_ts_evolution_and_decline_preserves_cost() {
        for decline in [true, false] {
            let (mut g, r) = setup();
            g.players[0].battle = vec![
                Instance::new(1, vec![MATCH.number.into()]),
                Instance::new(2, vec![CARD.number.into()]),
            ];
            g.players[0].hand = vec![EVOLUTION.number.into()];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                decline,
            );
            assert_eq!(e.game().memory, if decline { 7 } else { 8 });
            assert_eq!(
                e.game().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .suspended,
                !decline
            );
        }
    }
    #[test]
    fn start_main_suspend_is_memory_limited() {
        for memory in [4, 5] {
            let (mut g, r) = setup();
            g.phase = Phase::Breeding;
            g.memory = memory;
            g.players[0]
                .battle
                .push(Instance::new(2, vec![CARD.number.into()]));
            g.players[0].hand.clear();
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::AdvancePhase, false);
            assert_eq!(e.game().players[1].battle[0].suspended, memory == 4);
        }
    }
    #[test]
    fn security_plays_this_tamer() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.clear();
        g.players[0].hand.clear();
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            false,
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
        );
    }
}
