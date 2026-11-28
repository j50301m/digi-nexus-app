//! BT24-089 Unique Emblem: Blazing Conductor（ユニークエンブレム：烈火の指揮者） — Option / Red / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Main] You may play 1 [Elizamon] or [Owen Dreadnought] from your hand or trash without
//!     paying the cost. Then, place this card in the battle area.
//!   [Your Turn] When any of your [Owen Dreadnought]s suspend, ＜Delay＞.
//!     ・1 of your [Reptile] or [Dragonkin] trait Digimon may digivolve into a Digimon card with
//!       the [Reptile] or [Dragonkin] trait and the [LIBERATOR] trait in the hand with the
//!       digivolution cost reduced by 3.
//! [Security] [Security] Activate this card's [Main] effects.
//! Q5680: Japanese text requires (Reptile OR Dragonkin) AND LIBERATOR.

use crate::card_query::catalog::bt24_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_089::DELAY_GATE;
use crate::decision::prompt::catalog::bt24_089::DELAY_SOURCE;
use crate::decision::prompt::catalog::bt24_089::DELAY_TARGET;

/// "1 [Elizamon] or [Owen Dreadnought]" — the [Main] play target (any card type, exact names).
fn elizamon_or_owen(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d) || query::PRINTED_1.matches(&d)
}

/// "1 of your [Reptile] or [Dragonkin] trait Digimon" — the digivolve SOURCE predicate.
fn reptile_or_dragonkin_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::bt24_089::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_089::TRAIT_EXACT_2.matches(&d))
}

/// The digivolve TARGET in hand: (Reptile OR Dragonkin) AND LIBERATOR — the JA reading of
/// Q5680.
fn reptile_dragonkin_and_liberator(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt24_089::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_089::TRAIT_EXACT_2.matches(&d))
        && crate::card_query::catalog::bt24_089::TRAIT_EXACT_3.matches(&d)
}

/// effect[0] `[Main]` / effect[2] `[Security]`: optionally play 1 [Elizamon]/[Owen Dreadnought]
/// from hand or trash for free, then place this Option in battle.
fn main_play_place(ctx: &Ctx) -> RunResult {
    let play =
        common::pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], elizamon_or_owen)?;
    let place = || Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]));
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], move |_, _| place())),
        None => place(),
    }
}

/// The digivolve sources: your [Reptile]/[Dragonkin] Digimon.
fn delay_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| {
            top_card_def(ctx.game, ctx.registry, s)
                .is_some_and(|d| reptile_or_dragonkin_digimon(&d))
        })
        .collect()
}

/// The hand slots `source` could digivolve into (the -3 waives cost only, never reqs).
fn delay_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt24_089::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| reptile_dragonkin_and_liberator(d),
    )
}

/// The hand slots SOME source could digivolve into, in hand order.
fn delay_hand_targets(ctx: &Ctx) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for s in delay_sources(ctx) {
        for i in delay_slots(ctx, s) {
            if !out.contains(&i) {
                out.push(i);
            }
        }
    }
    out.sort_unstable();
    out
}

/// effect[1] `[Your Turn]` triggered ＜Delay＞: when your [Owen Dreadnought] suspends, trash this
/// Option then digivolve 1 of your [Reptile]/[Dragonkin] Digimon (hand target, cost -3).
const DELAY_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members
            .iter()
            .any(|m| m.owner == ctx.controller && m.facts.matches_name(&query::PRINTED_1))
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        // §15-7-5: the (source, hand target) pairs are read in the continuation; the §16-17 trash cost
        // is always payable, so the gate is offered whenever the same-turn lock is clear.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: sources and hand are read on the post-cost board.
            let hand_cands = delay_hand_targets(ctx);
            let opts: Vec<CardId> = hand_cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(hand_index) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DELAY_TARGET)?
                .first()
                .and_then(|&j| hand_cands.get(j).copied())
            else {
                return Ok(Outcome::Nothing);
            };
            let valid_sources: Vec<Iid> = delay_sources(ctx)
                .into_iter()
                .filter(|s| delay_slots(ctx, s.clone()).contains(&hand_index))
                .collect();
            let Some(source) = ctx
                .pick_from_iids_prompt(valid_sources, 1, 1, &DELAY_SOURCE)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 3 },
                requirements: crate::effect_evolution::catalog::bt24_089::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-089",
    name: "ユニークエンブレム：烈火の指揮者",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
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
                "[Main] You may play 1 [Elizamon] or [Owen Dreadnought] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「エリザモン」/「オーウェン・ドレッドノート」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「褶襟蜥蜴獸」/「歐文・德雷德諾特」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“皇后襟蜥兽”/“欧文·德雷德诺特”。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When any of your [Owen Dreadnought]s suspend, ＜Delay＞.・1 of your [Reptile] or [Dragonkin] trait Digimon may digivolve into a Digimon card with the [Reptile] or [Dragonkin] trait and the [LIBERATOR] trait in the hand with the digivolution cost reduced by 3.",
                "【自分のターン】自分の「オーウェン・ドレッドノート」がレストしたとき、≪ディレイ≫。・特徴に「爬虫類型」/「竜人型」を持つ自分のデジモン1体を手札の特徴に「爬虫類型」/「竜人型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化できる。",
                "【我方回合】我方的「歐文・德雷德諾特」休息時，《延遲》。・我方1隻擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝可以耗費進化消耗值-3進化成手牌中擁有「爬蟲類型」/「龍人型」和「界放者」特徵的數碼寶貝卡。",
                "【我方的回合】当我方的“欧文·德雷德诺特”转换为休息状态时，《延迟》。\n·可以将我方1只拥有“爬虫类型”/“龙人型”特征的数码宝贝以需支付的进化费用-3进化成手牌中拥有“爬虫类型”/“龙人型”和“界放者”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_place(ctx),
        }),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_play_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ELIZA: CardDef = CardDef {
        number: "T-ELZ",
        name: "エリザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static OWEN: CardDef = CardDef {
        number: "T-OWEN",
        name: "オーウェン・ドレッドノート",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A Lv.4 (Reptile & LIBERATOR) target — legal per the JA reading.
    static REP_LIB: CardDef = CardDef {
        number: "T-RL",
        name: "RepLibmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Reptile-ONLY Lv.4 (same line) — NOT a legal target (Q5680, JA reading: needs LIBERATOR).
    static REP_ONLY: CardDef = CardDef {
        number: "T-RO",
        name: "RepOnlymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::REPTILE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A helper whose [Main] suspends the Owen Dreadnought at iid 3 (the ＜Delay＞ trigger driver).
    static SUSP: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(3),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: play [Owen Dreadnought] (a Tamer) from the TRASH free, then place the Option.
    #[test]
    fn main_plays_owen_from_trash_and_places() {
        let reg = Registry::new(vec![&CARD, &OWEN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // red §4-22 field card
        g.players[0].hand = vec!["BT24-089".into()];
        g.players[0].trash = vec!["T-OWEN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OWEN")),
            "Owen Dreadnought played from the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-089")),
            "the Option placed in battle"
        );
    }

    // ＜Delay＞: your Owen Dreadnought suspends → trash the Option, digivolve the [Reptile] Digimon
    // into the (Reptile & LIBERATOR) hand card at cost 5-3=2; the Reptile-only card is NOT
    // offered (Q5680, JA reading).
    // A [Reptile] Lv.3 whose OWN box grants a line into [T-UNMET] — whose printed line wants a
    // BLUE Lv.3, which this red source is not.
    static GRANT_SRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "GrantElizamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::REPTILE],
        digivolve_grants: &[DigivolveGrant {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            into_name: "UnmetLibmon",
            into_pred: None,
            cost: 1,
            condition: |_| true,
        }],
        ..CardDef::EMPTY
    };
    static UNMET_LIB: CardDef = CardDef {
        number: "T-UNMET",
        name: "UnmetLibmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // This site queries and executes at `LineScope::PrintedRequirements`, so a line the SOURCE's
    // own box grants is not one it may use: the destination's printed line is unmet, the grant is
    // the only satisfied line, and nothing is offered. The test records the scope this site was
    // migrated with and endorses NEITHER reading — whether an effect digivolution may borrow a
    // granted line has no official ruling yet (`docs/rules-questions.md`).
    #[test]
    fn the_printed_requirements_do_not_reach_a_line_the_source_granted() {
        let reg = Registry::new(vec![&CARD, &GRANT_SRC, &UNMET_LIB, &OWEN, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-089"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-GSRC"]));
        g.players[0].battle.push(inst(3, &["T-OWEN"]));
        g.players[0].battle.push(inst(4, &["T-SUSP"]));
        g.players[0].hand = vec!["T-UNMET".into()];
        g.players[0].deck = vec!["T-UNMET".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            assert_ne!(
                e.decision().expect("d").prompt.label.as_ref(),
                Some(DELAY_TARGET.text()),
                "a granted line is out of this scope, so no target is offered"
            );
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-UNMET".to_string()],
            "the destination stayed in hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.stack() == ["T-GSRC"]),
            "the source did not digivolve"
        );
    }

    #[test]
    fn delay_digivolves_on_owen_suspend_liberator_bound() {
        for take in [true, false] {
            let reg = Registry::new(vec![&CARD, &ELIZA, &OWEN, &REP_LIB, &REP_ONLY, &SUSP]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &["BT24-089"]).with_effect_placement()); // placed a previous turn (lock clear)
            g.players[0].battle.push(inst(2, &["T-ELZ"])); // the [Reptile] source
            g.players[0].battle.push(inst(3, &["T-OWEN"])); // the Owen that will suspend
            g.players[0].battle.push(inst(4, &["T-SUSP"])); // the suspend driver
            g.players[0].hand = vec!["T-RO".into(), "T-RL".into()];
            g.players[0].deck = vec!["T-RO".into(); 3]; // the §8-1-3 digivolve draw
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 4 });
            let mut saw_benefit = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                if e.decision().expect("d").prompt.label.as_ref() == Some(DELAY_TARGET.text()) {
                    saw_benefit = true;
                    assert!(e.game().players[0].trash.iter().any(|x| x == "BT24-089"));
                    if !take {
                        r = e.answer_choice(Answer::Indices(vec![]));
                        continue;
                    }
                }
                let d = e.decision().expect("d");
                r = if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE)
                {
                    e.answer_choice(Answer::Bool(true))
                } else {
                    match d.kind.selection_kind().clone() {
                        DecisionKind::ChooseCards { options, .. } => {
                            assert_eq!(
                                options,
                                vec!["T-RL".to_string()],
                                "only the (Reptile & LIBERATOR) card is a target (JA Q5680)"
                            );
                            e.answer_choice(Answer::Indices(vec![0]))
                        }
                        DecisionKind::ChooseDigimon { .. } => {
                            e.answer_choice(Answer::Iids(vec![2]))
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        _ => e.answer_choice(Answer::Bool(true)),
                    }
                };
            }
            assert!(saw_benefit);
            assert_ne!(r, StepResult::AwaitDecision);
            let c = e.committed();
            if !take {
                assert_eq!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .expect("host")
                        .stack(),
                    vec!["T-ELZ".to_string()]
                );
                assert!(c.players[0].hand.iter().any(|x| x == "T-RL"));
                assert_eq!(c.memory, 5);
                act_scripted(
                    &mut e,
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 1,
                        target: 2,
                    },
                    &[],
                );
                assert_eq!(
                    e.committed().memory,
                    0,
                    "declining the benefit leaves no discount for a later evolution"
                );
                continue;
            }

            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 1),
                "the ＜Delay＞ trashed the Option"
            );
            let evolved = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("source");
            assert_eq!(
                evolved.stack_top().map(String::as_str),
                Some("T-RL"),
                "the source digivolved into the hand card"
            );
            assert_eq!(c.memory, 3, "cost 5 - 3 = 2 paid (5 → 3)");
        }
    }

    // §15-7-4/-5 + Q5680: only a Reptile-ONLY hand card (no [LIBERATOR]) → no legal target, yet
    // the gate is still offered; answering yes really trashes the Option and the digivolve is
    // simply skipped.
    #[test]
    fn the_delay_gate_is_offered_with_no_liberator_target() {
        let reg = Registry::new(vec![&CARD, &ELIZA, &OWEN, &REP_ONLY, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-089"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-ELZ"]));
        g.players[0].battle.push(inst(3, &["T-OWEN"]));
        g.players[0].battle.push(inst(4, &["T-SUSP"]));
        g.players[0].hand = vec!["T-RO".into()]; // Reptile only — excluded by Q5680
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate was offered with no legal target");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RO"),
            "the Reptile-only card stayed in hand (Q5680)"
        );
        assert_eq!(c.memory, 5, "no digivolve was paid for");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // The same-turn §16-17 lock: an Option placed THIS turn never opens the ＜Delay＞ gate.
    #[test]
    fn delay_locked_same_turn() {
        let reg = Registry::new(vec![&CARD, &ELIZA, &OWEN, &REP_LIB, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        let mut placed = inst(1, &["BT24-089"]).with_effect_placement();
        placed.entered_turn = 4; // placed THIS turn
        g.players[0].battle.push(placed);
        g.players[0].battle.push(inst(2, &["T-ELZ"]));
        g.players[0].battle.push(inst(3, &["T-OWEN"]));
        g.players[0].battle.push(inst(4, &["T-SUSP"]));
        g.players[0].hand = vec!["T-RL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&DELAY_GATE)
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_gate,
            "the §16-17 same-turn lock keeps the ＜Delay＞ closed"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed"
        );
    }

    // Box coverage: [Security] (effect[2], same body as [Main]) — the checked security
    // card plays [Owen Dreadnought] from the trash free, then places itself in battle.
    #[test]
    fn security_plays_owen_from_trash_and_places() {
        let reg = Registry::new(vec![&CARD, &OWEN, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT24-089".into()];
        g.players[0].trash = vec!["T-OWEN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OWEN")),
            "Owen Dreadnought played from the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-089")),
            "the Option placed in battle"
        );
    }
}
