//! P-195 Inori Misono / 御園イノリ — tamer; yellow.
//! Lv: None; DP: None; play cost: 3; form: None; attribute: None.
//! Traits: TS.
//! Digivolve: [].
//! effect (en): [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.[On Play] Activate 1 of the effects below:・You may play 1 [Elecmon] from your hand without paying the cost.・1 of your Digimon may digivolve into [Aegiomon] in the hand without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。【登場時】以下の効果から1つを発揮する。・自分の手札から、「エレキモン」1枚をコストを支払わずに登場できる。・自分のデジモン1体を手札の「アイギオモン」にコストを支払わずに進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わずに登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。【登場時】發揮以下其中1種効果。・從我方手牌中，1張「艾力獸」不需耗費消耗值即可登場。・我方1隻數碼寶貝不需耗費消耗值即可進化成手牌中的「埃癸奧獸」。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。
//! effect (zh-Hans): 【登场时】发动以下的1个效果。
//! effect (zh-Hans): ·可以从我方的手牌中，不支付费用登场1只“艾力兽”。
//! effect (zh-Hans): ·可以不支付费用将我方1只数码宝贝进化成手牌中的“埃奎奥兽”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。

use crate::card_query::catalog::p_195 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_195::*;

fn start(ctx: &Ctx) -> RunResult {
    Ok(if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    })
}
fn play(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        pick_free_play_from_zones_offered(ctx, &[Zone::Hand], |d| query::ELEC.matches(&d), &PLAY)?
            .into_iter()
            .collect(),
    ))
}
fn evolve(ctx: &Ctx) -> RunResult {
    let sources = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| {
            !ctx.effect_digivolve_candidates(
                i,
                CardZone::Hand,
                &crate::effect_evolution::catalog::p_195::RESPECT.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| query::AEGIO.matches(&d),
            )
            .is_empty()
        })
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &HOST)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.effect_digivolve_candidates(
        &target,
        CardZone::Hand,
        &crate::effect_evolution::catalog::p_195::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::AEGIO.matches(&d),
    );
    let opts = cands
        .iter()
        .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
        .collect();
    let Some(hand_index) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &EVOLUTION_CARD)?
        .first()
        .and_then(|i| cands.get(*i))
        .copied()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target,
        hand_index,
        payment: Payment::WithoutPaying,
        requirements: crate::effect_evolution::catalog::p_195::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}
fn on_play(ctx: &Ctx) -> RunResult {
    if ctx.pick_mode_prompt(&[&MODE_PLAY, &MODE_EVOLVE], &MODE)? == 0 {
        play(ctx)
    } else {
        evolve(ctx)
    }
}

pub static CARD: CardDef = CardDef {
    number: "P-195",
    name: "御園イノリ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Activate 1 of the effects below:・You may play 1 [Elecmon] from your hand without paying the cost.・1 of your Digimon may digivolve into [Aegiomon] in the hand without paying the cost.",
                "【登場時】以下の効果から1つを発揮する。・自分の手札から、「エレキモン」1枚をコストを支払わずに登場できる。・自分のデジモン1体を手札の「アイギオモン」にコストを支払わずに進化できる。",
                "【登場時】發揮以下其中1種効果。・從我方手牌中，1張「艾力獸」不需耗費消耗值即可登場。・我方1隻數碼寶貝不需耗費消耗值即可進化成手牌中的「埃癸奧獸」。",
                "【登场时】发动以下的1个效果。\n·可以从我方的手牌中，不支付费用登场1只“艾力兽”。\n·可以不支付费用将我方1只数码宝贝进化成手牌中的“埃奎奥兽”。",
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
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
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
    fn elecmon_mode_plays_only_exact_named_card() {
        let (mut g, r) = setup();
        g.players[0].hand.push("BT1-028".into());
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::PlayFromHand { player: 0, idx: 0 },
            false,
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT1-028"))
        );
        assert_eq!(e.game().memory, 7);
    }
    #[test]
    fn aegiomon_mode_preserves_printed_requirements_and_free_payment() {
        let (mut g, r) = setup();
        g.players[0].battle[0] = Instance::new(1, vec!["P-197".into()]);
        g.players[0].hand.push("P-194".into());
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        let d = e.decision().unwrap();
        assert!(matches!(
            d.kind.selection_kind(),
            DecisionKind::ChooseMode { .. }
        ));
        answer(&mut e, &r, Answer::Number(1));
        finish(&mut e, &r, false);
        assert_eq!(
            e.game().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("P-194")
        );
        assert_eq!(e.game().memory, 7);
    }
    #[test]
    fn start_main_only_gains_memory_if_opponent_has_a_digimon() {
        for present in [false, true] {
            let (mut g, r) = setup();
            g.phase = Phase::Breeding;
            g.memory = 5;
            g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[0].hand.clear();
            if !present {
                g.players[1].battle.clear()
            }
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::AdvancePhase, false);
            assert_eq!(e.game().memory, if present { 6 } else { 5 });
        }
    }
    #[test]
    fn security_plays_this_tamer_and_runs_real_on_play_choice() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.clear();
        g.players[0].hand = vec!["BT1-028".into()];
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
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT1-028"))
        );
    }
}
