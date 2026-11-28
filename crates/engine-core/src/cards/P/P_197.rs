//! P-197 Patamon / パタモン — digimon; yellow.
//! Lv: 3; DP: 1000; play cost: 3; form: Rookie; attribute: Data.
//! Traits: 哺乳類型/TS.
//! Digivolve: [{"colors": ["yellow"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0
//! effect (en): [Start of Your Main Phase] If you have 4 or less memory, this Digimon may digivolve into a Digimon card with the [Angel] or [TS] trait in the hand without paying the cost.
//! inherited_effect (en): [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴に「TS」を持つLv.2:コスト0
//! effect (ja): 【自分のメインフェイズ開始時】メモリーが4以下なら、このデジモンを手札の特徴に「天使型」/「TS」を持つデジモンカードにコストを支払わずに進化できる。
//! inherited_effect (ja): 【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.2:消耗值0【我方主要階段開始時】若記憶體在4以下，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「天使型」/「TS」特徵的數碼寶貝卡。
//! inherited_effect (zh-Hant): 【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.2：费用0
//! effect (zh-Hans): 【我方的主要阶段开始时】若内存值不多于4，则可以不支付费用将此数码宝贝进化成手牌中拥有“天使型”/“TS”特征的数码宝贝卡牌。
//! inherited_effect (zh-Hans): 【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。
//! security_effect (zh-Hans): none
//! Q&A: Q5761.

use crate::card_query::catalog::p_197 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_197::*;

fn evolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::p_197::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && (query::FAMILY.matches(&d) || query::TS.matches(&d)),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    };
    ctx.activate_selection(&EVOLVE, |ctx| {
        let opts = cands
            .iter()
            .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
            .collect();
        let Some(index) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &EVOLUTION_CARD)?
            .first()
            .and_then(|i| cands.get(*i))
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index: index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::p_197::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn inherited(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "P-197",
    name: "パタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    attribute: Attribute::Data,
    traits: &[TypeTrait::MAMMAL, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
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
                "[Start of Your Main Phase] If you have 4 or less memory, this Digimon may digivolve into a Digimon card with the [Angel] or [TS] trait in the hand without paying the cost.",
                "【自分のメインフェイズ開始時】メモリーが4以下なら、このデジモンを手札の特徴に「天使型」/「TS」を持つデジモンカードにコストを支払わずに進化できる。",
                "【我方主要階段開始時】若記憶體在4以下，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「天使型」/「TS」特徵的數碼寶貝卡。",
                "【我方的主要阶段开始时】若内存值不多于4，则可以不支付费用将此数码宝贝进化成手牌中拥有“天使型”/“TS”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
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
                run: |ctx| evolve(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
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
    fn start_main_respects_memory_gate_and_normal_lines() {
        for memory in [4, 5] {
            let (mut g, r) = setup();
            g.phase = Phase::Breeding;
            g.memory = memory;
            g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into()]);
            g.players[0].hand = vec![MATCH.number.into()];
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::AdvancePhase, false);
            assert_eq!(
                e.game().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(if memory == 4 {
                    MATCH.number
                } else {
                    CARD.number
                })
            );
            assert_eq!(e.game().memory, memory);
        }
    }
    #[test]
    fn inherited_attack_modifies_the_actual_opponent() {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec![CARD.number.into(), SOURCE.number.into()]);
        g.players[0].hand.clear();
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            true,
        );
        assert_eq!(crate::effective_dp(e.game(), &r, 10), 3000);
    }
    #[test]
    fn special_ts_route_requires_trait_and_level_at_both_seats() {
        const ROUTE_SOURCE: CardDef = CardDef {
            card_type: CardType::DigiEgg,
            colors: &[Color::White],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P197-ROUTE-trait",
                name: "Route",
                traits: &[TypeTrait::TS],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P197-ROUTE-unrelated",
                name: "Route",
                traits: &[],
                ..ROUTE_SOURCE
            },
            CardDef {
                number: "T537-P197-ROUTE-wrong-level",
                name: "Route",
                traits: &[TypeTrait::TS],
                level: CardNumber::new(3),
                card_type: CardType::Digimon,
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
