//! EX10-069 Unique Emblem: Gravel Hearts（ユニークエンブレム：砂漠の心核） — Option / Black / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Main] You may play 1 [Sunarizamon] or [Close] from your hand or trash without paying the cost.
//!     Then, place this card in the battle area.
//!   [Your Turn] When any of your [Close]s suspend, ＜Delay＞.
//!     ・1 of your [Mineral] or [Rock] trait Digimon may digivolve into a Digimon card with the
//!       [Mineral] and [LIBERATOR] traits in the hand with the digivolution cost reduced by 3.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Activate this card's [Main] effects.
//! Q&A:
//!   Q5183 — the ＜Delay＞ digivolve target must be a card with BOTH the [Mineral] AND [LIBERATOR]
//!     traits (not [Mineral] OR [LIBERATOR]) — an AND filter on the into-card.
//!
//! - effect[2] `[Security]`: "Activate this card's [Main] effects" — the same body as effect[0].
//!
//! References: §16-17, §4-13.

use crate::card_query::catalog::ex10_069 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_069::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex10_069::PLAY_GATE;
use crate::decision::prompt::catalog::ex10_069::SOURCE_PICK;
use crate::decision::prompt::catalog::ex10_069::TARGET_PICK;

/// "[Sunarizamon] or [Close]" — the `[Main]`/`[Security]` free-play candidate (by name, any card type).
fn sunarizamon_or_close(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d) || query::PRINTED_1.matches(&d)
}

/// A [Mineral] or [Rock] trait Digimon (the ＜Delay＞ digivolve SOURCE).
fn mineral_or_rock_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::ex10_069::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex10_069::TRAIT_EXACT_3.matches(&d))
}

/// A Digimon card with BOTH the [Mineral] and [LIBERATOR] traits (Q5183 — AND, not OR).
fn mineral_and_liberator_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex10_069::TRAIT_EXACT_1.matches(&d)
        && crate::card_query::catalog::ex10_069::TRAIT_EXACT_2.matches(&d)
}

/// The shared `[Main]`/`[Security]` body: a gated free play of 1 [Sunarizamon]/[Close] from hand/trash,
/// then place this Option in the battle area.
fn main_body(ctx: &ActivationCtx) -> RunResult {
    let play = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        sunarizamon_or_close,
        &PLAY_GATE,
    )?;
    Ok(match play {
        Some(op) => Outcome::then_sequence(vec![op], |_, _| {
            Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
        }),
        None => Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]),
    })
}

/// Hand [Mineral]∧[LIBERATOR] Digimon cards `source` can digivolve into (Q5183), by hand index.
fn hand_targets_for(ctx: &Ctx, source: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex10_069::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| mineral_and_liberator_digimon(d),
    )
    .into_iter()
    .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
    .collect()
}

/// Sources: your [Mineral]/[Rock] Digimon with ≥1 hand target.
fn digivolve_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| mineral_or_rock_digimon(&d))
                && !hand_targets_for(ctx, iid.clone()).is_empty()
        })
        .collect()
}

/// effect[1] `[Your Turn]` ＜Delay＞ (`When::WhenSuspended`): when one of your [Close]s suspends, trash
/// this Option and (optionally) free-reduce-by-3 digivolve a [Mineral]/[Rock] Digimon into a hand
/// [Mineral]∧[LIBERATOR] Digimon.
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
        // §16-17 ＜Delay＞: can't activate the turn this Option entered the battle area.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        // ＜Delay＞ optional (the "may"); the Option is always trashed as the ＜Delay＞ cost once it fires.
        // §15-7-5: whether a digivolve source/target pair exists is not part of that cost, so it is read
        // in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: sources and hand are read on the post-cost board. A fallback here
            // returns `Nothing` — the ＜Delay＞ trash is the COST, already applied, and re-emitting it
            // would trash a second Option.
            let sources = digivolve_sources(ctx);
            if sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(sources, 0, 1, &SOURCE_PICK)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            // Re-scan hand candidates for THIS source (index them for the digivolve op).
            let cands = hand_targets_for(ctx, source.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 3 },
                requirements: crate::effect_evolution::catalog::ex10_069::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-069",
    name: "ユニークエンブレム：砂漠の心核",
    card_type: CardType::Option,
    colors: &[Color::Black],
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
                "[Main] You may play 1 [Sunarizamon] or [Close] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「スナリザモン」/「クローズ」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「沙蜥蝪獸」/「克洛茲」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“沙蜥蜴兽”/“克洛兹”。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When any of your [Close]s suspend, ＜Delay＞.・1 of your [Mineral] or [Rock] trait Digimon may digivolve into a Digimon card with the [Mineral] and [LIBERATOR] traits in the hand with the digivolution cost reduced by 3.",
                "【自分のターン】自分の「クローズ」がレストしたとき、≪ディレイ≫。・「鉱物型」/「鉱石型」を持つ自分のデジモン1体を手札の特徴に「鉱物型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化できる。",
                "【我方回合】我方「克洛茲」休息時，《延遲》。・我方1隻擁有「礦物型」/「礦石型」特徵的數碼寶貝可以耗費進化消耗值-3進化成手牌中擁有「礦物型」和「界放者」特徵的數碼寶貝卡。",
                "【我方的回合】当我方的“克洛兹”转换为休息状态时，《延迟》。\n·可以将我方1只拥有“矿物型”/“矿石型”特征的数码宝贝以需支付的进化费用-3进化成手牌中拥有“矿物型”和“界放者”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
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
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Close] Tamer (the ＜Delay＞ trigger's suspend subject).
    static CLOSE: CardDef = CardDef {
        number: "T-CLOSE",
        name: "クローズ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A [Mineral] Lv.3 Digimon (the digivolve SOURCE).
    static SUNARI: CardDef = CardDef {
        number: "T-SUNARI",
        name: "スナリザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A hand [Mineral]∧[LIBERATOR] Lv.4 Digimon (the digivolve TARGET), line accepts a Lv.3.
    static LANDRA: CardDef = CardDef {
        number: "T-LANDRA",
        name: "ランドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A hand [Mineral]-ONLY Lv.4 (missing [LIBERATOR]) — Q5183 must reject it as a target.
    static MINONLY: CardDef = CardDef {
        number: "T-MINONLY",
        name: "Minonlymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.card_type, CardType::Option);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"リベレイター")
        );
        assert_eq!(CARD.play_cost, 3);
        assert_eq!(CARD.effects.len(), 3);
        assert!(CARD.effects.iter().any(|e| e.when == When::WhenSuspended));
    }

    // [Main]: play a [Sunarizamon] from hand for free, then place the Option in the battle area.
    #[test]
    fn main_plays_sunarizamon_and_places() {
        let reg = Registry::new(vec![&CARD, &SUNARI, &CLOSE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        // A black field card so the §4-22 colour requirement is met for the Option.
        g.players[0].battle.push(inst(1, &["T-SUNARI"]));
        g.players[0].hand = vec!["EX10-069".into(), "T-SUNARI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-069")),
            "the Option landed in the battle area"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-SUNARI"))
                .count(),
            2,
            "a second Sunarizamon was played for free"
        );
        // The Option's own use cost (play cost 3) was paid; the [Sunarizamon] itself was free.
        assert_eq!(
            c.memory,
            5 - 3,
            "only the Option's play cost was paid; the [Sunarizamon] was free"
        );
    }

    #[test]
    fn main_decline_still_places_after_the_optional_play() {
        let reg = Registry::new(vec![&CARD, &SUNARI, &CLOSE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec!["T-SUNARI".into()];
        let answers = [Answer::Optional(None)];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX10-069".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 0 },
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(matches!(
            main_body(&ctx).expect("no pause"),
            crate::OutcomeData::Sequence(ref ops) if matches!(ops.as_slice(), [crate::OpData::PlaceThisOptionInBattle])
        ));
    }

    // box #2 [Security] (real drive): a security check runs the same [Main] body — the free play plus
    // the §16-17 place-in-battle, so the checked Option is NOT trashed.
    #[test]
    fn security_runs_the_main_body_and_places_the_option() {
        let reg = Registry::new(vec![&CARD, &SUNARI, &CLOSE]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 acts on p1's turn
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-SUNARI"])); // the attacker
        g.players[0].hand = vec!["T-SUNARI".into()]; // the free-play candidate
        g.players[0].security = vec!["EX10-069".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-069")),
            "§16-17: the checked Option was placed in the battle area instead of trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SUNARI")),
            "the [Sunarizamon] was played from hand for free"
        );
        assert!(c.players[0].hand.is_empty(), "it left the hand");
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX10-069"),
            "the Option did not go to the trash"
        );
    }

    // [Your Turn] ＜Delay＞: a [Close] Tamer suspends → trash the Option, digivolve the [Mineral]
    // Digimon into the hand [Mineral]∧[LIBERATOR] Digimon at cost 3−3 = 0.
    #[test]
    fn delay_digivolves_on_close_suspend() {
        // A p0 card whose [Main] suspends iid 2 (the [Close] Tamer) → drives When::WhenSuspended.
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CLOSE, &SUNARI, &LANDRA, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SUNARI"])); // the [Mineral] digivolve source
        g.players[0].battle.push(inst(2, &["T-CLOSE"])); // the [Close] Tamer (suspend subject)
        g.players[0].battle.push(inst(3, &["T-SUS"])); // drives the suspend
        let mut opt = inst(4, &["EX10-069"]).with_effect_placement();
        opt.entered_turn = 3; // entered a prior turn → ＜Delay＞ is unlocked
        g.players[0].battle.push(opt);
        g.players[0].hand = vec!["T-LANDRA".into()]; // the digivolve target
        g.players[0].deck = vec!["T-SUNARI".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 4),
            "the ＜Delay＞ Option was trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-LANDRA"),
            "the [Mineral] source digivolved into the hand [Mineral]+[LIBERATOR] Digimon"
        );
        assert_eq!(c.memory, 5, "digivolution cost 3 reduced by 3 → 0 paid");
    }

    // Q5183 + §15-7-5: with only a [Mineral]-ONLY hand card (no [LIBERATOR]) there is no legal
    // digivolve target — the ＜Delay＞ is still offered, and paying it really trashes the Option while
    // the source stays put.
    #[test]
    fn delay_rejects_mineral_only_target() {
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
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
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CLOSE, &SUNARI, &MINONLY, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SUNARI"]));
        g.players[0].battle.push(inst(2, &["T-CLOSE"]));
        g.players[0].battle.push(inst(3, &["T-SUS"]));
        let mut opt = inst(4, &["EX10-069"]).with_effect_placement();
        opt.entered_turn = 3;
        g.players[0].battle.push(opt);
        g.players[0].hand = vec!["T-MINONLY".into()]; // [Mineral] but NOT [LIBERATOR]
        g.players[0].deck = vec!["T-SUNARI".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(saw_gate, "§15-7-5: the ＜Delay＞ gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 4),
            "the ＜Delay＞ cost really was paid — the Option was trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-SUNARI"),
            "the [Mineral] source did not digivolve (no [Mineral]+[LIBERATOR] target, Q5183)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
