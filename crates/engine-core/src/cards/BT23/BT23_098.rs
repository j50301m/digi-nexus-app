//! BT23-098 Unique Emblem: Soul Banquet（ユニークエンブレム：霊魂の饗宴） — Option / Purple / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Main] You may play 1 [Ghostmon] or [Violet Inboots] from your hand or trash without paying the
//!     cost. Then, place this card in the battle area.
//!   [Your Turn] When any of your [Violet Inboots] suspend, ＜Delay＞.
//!     ・1 of your Digimon with the [Ghost] trait may digivolve into a Digimon card with the [Ghost]
//!       and [LIBERATOR] traits in the hand with the digivolution cost reduced by 3.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Activate this card's [Main] effects.
//! Q&A: Q5386 — the digivolve target must have BOTH the [Ghost] AND [LIBERATOR] traits (not either).

use crate::card_query::catalog::bt23_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_098::DELAY_GATE;
use crate::decision::prompt::catalog::bt23_098::DELAY_SOURCE;
use crate::decision::prompt::catalog::bt23_098::DELAY_TARGET;
use crate::decision::prompt::catalog::bt23_098::PLAY_GATE;

/// "1 [Ghostmon] or [Violet Inboots]" — the [Main] play target (any card type, exact names).
fn ghostmon_or_violet(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d) || query::PRINTED_1.matches(&d)
}

/// "1 of your Digimon with the [Ghost] trait" — the digivolve SOURCE predicate.
fn ghost_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt23_098::TRAIT_EXACT_1.matches(&d)
}

/// "a Digimon card with the [Ghost] and [LIBERATOR] traits" — the digivolve TARGET in hand
/// (BOTH traits, Q5386).
fn ghost_and_liberator(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt23_098::TRAIT_EXACT_1.matches(&d)
        && crate::card_query::catalog::bt23_098::TRAIT_EXACT_2.matches(&d)
}

/// effect[0] `[Main]` / effect[2] `[Security]`: optionally play 1 [Ghostmon]/[Violet Inboots] from
/// hand or trash for free, then place this Option in battle.
fn main_play_place(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        ghostmon_or_violet,
        &PLAY_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// The controller's [Ghost]-trait Digimon — the ＜Delay＞ digivolve sources.
fn ghost_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| top_card_def(ctx.game, ctx.registry, s).is_some_and(|d| ghost_digimon(&d)))
        .collect()
}

/// The hand slots `source` could digivolve into (Q5386: both traits).
fn delay_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt23_098::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| ghost_and_liberator(d),
    )
}

/// The hand slots SOME source could digivolve into, in hand order.
fn delay_hand_targets(ctx: &Ctx) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for s in ghost_sources(ctx) {
        for i in delay_slots(ctx, s) {
            if !out.contains(&i) {
                out.push(i);
            }
        }
    }
    out.sort_unstable();
    out
}

/// effect[1] `[Your Turn]` triggered ＜Delay＞: when your [Violet Inboots] suspends, trash this
/// Option then digivolve 1 of your [Ghost] Digimon into a [Ghost]&[LIBERATOR] hand card, cost -3.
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

            // §15-7-2 / §15-8-3-7: the sources and hand targets are read, and chosen, on the board
            // this Option's own trash left behind.
            let cands = delay_hand_targets(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&hand_index) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DELAY_TARGET)?
                .first()
                .and_then(|&j| cands.get(j))
            else {
                return Ok(Outcome::Nothing);
            };
            let valid_sources: Vec<Iid> = ghost_sources(ctx)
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

            // §2-3-5-2: the −3 belongs to THIS digivolution's cost; it rides the operation and
            // cannot leak to a later digivolution when this one is barred.
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 3 },
                requirements: crate::effect_evolution::catalog::bt23_098::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-098",
    name: "ユニークエンブレム：霊魂の饗宴",
    card_type: CardType::Option,
    colors: &[Color::Purple],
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
                "[Main] You may play 1 [Ghostmon] or [Violet Inboots] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「ゴースモン」/「ヴァイオレット・インブーツ」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「幽靈獸」/「紫靴」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“幽灵兽”/“薇奥莱特·因卜兹”。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When any of your [Violet Inboots] suspend, ＜Delay＞.・1 of your Digimon with the [Ghost] trait may digivolve into a Digimon card with the [Ghost] and [LIBERATOR] traits in the hand with the digivolution cost reduced by 3.",
                "【自分のターン】自分の「ヴァイオレット・インブーツ」がレストしたとき、≪ディレイ≫。・特徴に「ゴースト型」を持つ自分のデジモン1体を手札の特徴に「ゴースト型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化できる。",
                "【我方回合】我方的「紫靴」休息時，《延遲》。・我方1隻擁有「幽靈型」特徵的數碼寶貝可以耗費進化消耗值-3進化成手牌中擁有「幽靈型」和「界放者」特徵的數碼寶貝卡。",
                "【我方的回合】当我方的“薇奥莱特·因卜兹”转换为休息状态时，《延迟》。\n·可以将我方1只拥有“幽灵型”特征的数码宝贝以需支付的进化费用-3进化成手牌中拥有“幽灵型”和“界放者”特征的数码宝贝卡牌。",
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

    static GHOSTMON: CardDef = CardDef {
        number: "T-GHO",
        name: "ゴースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static VIOLET: CardDef = CardDef {
        number: "T-VIO",
        name: "ヴァイオレット・インブーツ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A hand [Ghost]&[LIBERATOR] Lv.4 target (digivolves from a Lv.3 purple, cost 5).
    static GHOST_LIB: CardDef = CardDef {
        number: "T-GL",
        name: "GhostLibmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Ghost-ONLY Lv.4 (same line) — Q5386: NOT a legal digivolve target.
    static GHOST_ONLY: CardDef = CardDef {
        number: "T-GO",
        name: "GhostOnlymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::GHOST],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: play [Ghostmon] from the TRASH for free, then place the Option in battle.
    #[test]
    fn main_plays_ghostmon_from_trash_and_places() {
        let reg = Registry::new(vec![&CARD, &GHOSTMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // purple §4-22 field card
        g.players[0].hand = vec!["BT23-098".into()];
        g.players[0].trash = vec!["T-GHO".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GHO")),
            "Ghostmon played from the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-098")),
            "the Option placed in battle"
        );
    }

    // [Your Turn] ＜Delay＞: your Violet Inboots (Tamer) suspends → trash the Option, digivolve a
    // [Ghost] Digimon into the [Ghost]&[LIBERATOR] hand card with cost -3 (5 - 3 = 2 paid); the
    // Ghost-only hand card is NOT offered (Q5386).
    #[test]
    fn delay_digivolves_on_violet_suspend_both_traits_only() {
        for accept in [true, false] {
            // A helper whose [Main] suspends the Violet Inboots at iid 3.
            static SUSP: CardDef = CardDef {
                number: "T-SUSP",
                name: "Suspmon",
                card_type: CardType::Digimon,
                colors: &[Color::Purple],
                level: CardNumber::new(3),
                dp: CardNumber::new(3000),
                play_cost: CardNumber::new(0),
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
            let reg = Registry::new(vec![
                &CARD,
                &GHOSTMON,
                &VIOLET,
                &GHOST_LIB,
                &GHOST_ONLY,
                &SUSP,
                &FILLER,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &["BT23-098"]).with_effect_placement()); // placed a previous turn (lock clear)
            g.players[0].battle.push(inst(2, &["T-GHO"])); // the [Ghost] source (Lv.3)
            g.players[0].battle.push(inst(3, &["T-VIO"])); // Violet Inboots (a Tamer)
            g.players[0].battle.push(inst(7, &["T-SUSP"])); // the suspender
            g.players[0].hand = vec!["T-GL".into(), "T-GO".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
            let mut e = Engine::new(g, &reg);
            let mut saw_benefit = false;
            let mut r = e.act(Action::ActivateMain { iid: 7 });
            let mut saw_gate = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let d = e.decision().expect("d");
                if crate::card_test_choices::has_offered_selection(&e)
                    && (d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE))
                {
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
                        saw_gate = true;
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards {
                        options, min, max, ..
                    } => {
                        saw_benefit = true;
                        assert_eq!((min, max), (0, 1));
                        assert!(e.game().players[0].trash.iter().any(|x| x == "BT23-098"));
                        // Q5386: only the BOTH-traits card is a candidate.
                        assert_eq!(options.len(), 1, "the Ghost-only card is excluded (Q5386)");
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert!(
                saw_gate,
                "the ＜Delay＞ gate was offered on the Violet Inboots suspend"
            );
            assert_eq!(r, StepResult::Idle);
            assert!(
                saw_benefit,
                "the optional benefit was offered after payment"
            );
            let c = e.committed();
            assert!(c.players[0].trash.iter().any(|x| x == "BT23-098"));
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            if accept {
                let src = c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("source survives");
                assert_eq!(
                    src.stack_top().map(String::as_str),
                    Some("T-GL"),
                    "digivolved into the [Ghost]&[LIBERATOR] card"
                );
                assert_eq!(
                    c.memory,
                    10 - (5 - 3),
                    "digivolve cost 5 reduced by 3 → 2 paid"
                );
                assert!(
                    !c.players[0].battle.iter().any(|i| i.iid == 1),
                    "the ＜Delay＞ trashed the Option"
                );
            } else {
                assert_eq!(
                    c.players[0].hand,
                    vec!["T-GL".to_string(), "T-GO".to_string()]
                );
                assert_eq!(c.players[0].deck.len(), 3);
                assert_eq!(c.memory, 10);
                assert_eq!(c.next_digivolve_discount, 0);
                assert_eq!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .stack(),
                    vec!["T-GHO".to_string()]
                );
            }
        }
    }

    // §15-7-4/-5 + Q5386: only a Ghost-ONLY card is in hand, so the digivolve has no candidate —
    // the gate is still offered; answering yes really trashes the Option and the clause is skipped.
    #[test]
    fn the_delay_gate_is_offered_with_no_both_traits_target() {
        // A helper whose [Main] suspends the Violet Inboots at iid 3.
        static SUSP: CardDef = CardDef {
            number: "T-SUSP2",
            name: "Susp2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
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
        let reg = Registry::new(vec![&CARD, &GHOSTMON, &VIOLET, &GHOST_ONLY, &SUSP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-098"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-GHO"])); // the [Ghost] source
        g.players[0].battle.push(inst(3, &["T-VIO"]));
        g.players[0].battle.push(inst(7, &["T-SUSP2"]));
        g.players[0].hand = vec!["T-GO".into()]; // Ghost only — excluded by Q5386
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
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
        assert!(saw_gate, "the gate was offered with no legal digivolve");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GO"),
            "the Ghost-only card stayed in hand (Q5386)"
        );
        assert_eq!(c.memory, 10, "no digivolve was paid for");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security]: "Activate this card's [Main] effects" — play [Ghostmon] free, then place.
    #[test]
    fn security_plays_ghostmon_and_places() {
        let reg = Registry::new(vec![&CARD, &GHOSTMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-GHO"]));
        g.players[0].trash = vec!["T-GHO".into()];
        g.players[0].security = vec!["BT23-098".into()];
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GHO")),
            "Ghostmon played from the trash for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-098")),
            "the Option was placed in the battle area"
        );
    }
}
