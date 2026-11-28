//! EX9-064 Megadramon（メガドラモン） — Digimon / Purple·Black / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Cyborg]/[DM]/[Ver.4].
//! Digivolve: Purple/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Cyborg] or w/[DM] trait: Cost 3.
//! [Effect]
//!   When this card would be played, by trashing 1 [Cyborg] or [Ver.4] trait card from your hand,
//!     reduce the play cost by 2.
//!   [On Play] [When Digivolving] By placing 1 Digimon card from your trash face down as this
//!     Digimon's bottom digivolution card, delete 2 of your opponent's play cost 4 or lower Digimon.
//!     For each of this Digimon's face-down digivolution cards, add 1 to this effect's play cost
//!     maximum.
//! [Inherited] [End of Attack] [Once Per Turn] By unsuspending this Digimon, delete 1 of your Digimon
//!   with the lowest level.
//! [Security] (none)
//! Q&A:
//!   Q4823 — the play-cost-reduce clause can be used even when this card is played without paying the
//!     cost.
//!   Q4824 — the inherited [End of Attack] delete interacts normally with the deleted Digimon's own
//!     leave-prevention effects; nothing card-specific here.
//!
//! - digivolve: §4-24 printed Purple/Black Lv.4 line = two single-colour OR lines; the special lines =
//!   Lv.4 w/[Cyborg] trait (Cost 3) + Lv.4 w/[DM] trait (Cost 3), no colour gate ("[Cyborg]/[DM]" is
//!   OR — two separate trait-scoped lines).
//!
//! - inherited `[End of Attack][OPT]`: pay "unsuspend THIS Digimon" (§15-7-2 cost — unpayable if the
//!   carrier is already unsuspended), then delete 1 of YOUR Digimon with the lowest level (min printed
//!   level among your levelled Digimon; a tie is a real pick).
//!
//! References: §1-3-2, §15-1-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_064::DELETE_PICK;
use crate::decision::prompt::catalog::ex9_064::INH_DELETE;
use crate::decision::prompt::catalog::ex9_064::INH_UNSUSPEND_GATE;
use crate::decision::prompt::catalog::ex9_064::PLACE_DELETE_GATE;
use crate::decision::prompt::catalog::ex9_064::REDUCE_GATE;
use crate::decision::prompt::catalog::ex9_064::REDUCE_PICK;

const REDUCE_TRAITS: &[&crate::TraitRef] = &[
    &crate::card_query::catalog::ex9_064::TRAIT_EXACT_1,
    &crate::card_query::catalog::ex9_064::TRAIT_EXACT_2,
];

static WOULD_PLAY_DISCOUNT_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&REDUCE_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| REDUCE_TRAITS.iter().any(|query| query.matches(&d)),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &REDUCE_PICK,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(2)),
});

/// `[On Play]`/`[When Digivolving]`: place 1 trash Digimon face down, then delete 2 opponent
/// Digimon each with effective play cost ≤ (4 + face-down dvc) — a PER-TARGET cap, not a sum.
static ON_PLAY_WHEN_DIG_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_DELETE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashFacedownUnderSelf {
            count: 1,
            accept: |d| d.printed_card_type() == CardType::Digimon,
            prompt: &PLACE_ONE_TRASH_DIGIMON_FACEDOWN,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            let cap = 4 + facedown_digivolution_count(ctx.game, me) as i32;
            // Per-target cap: each candidate individually has effective play cost ≤ cap.
            let pool = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(cap));
            if pool.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // "delete 2 … Digimon" carries no "may": §15-1-5 mandatory, §1-3-2 as many as possible —
            // forced at 2, fewer only when fewer are in range.
            let n = pool.len().min(2) as u8;
            let picks = ctx.pick_from_iids_prompt(pool, n, n, &DELETE_PICK)?;
            Ok(Outcome::Sequence(
                Simultaneous::Delete { targets: picks }.into_ops(),
            ))
        }),
    }),
};

/// Inherited `[End of Attack][OPT]`: by unsuspending THIS Digimon (cost), delete 1 of YOUR Digimon
/// with the lowest level.
const INHERITED_UNSUSPEND_DELETE_LOWEST_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost "by unsuspending this Digimon": unpayable if the carrier isn't suspended.
        let is_suspended = crate::find_instance(ctx.game, me)
            .and_then(|(p, ix)| ctx.game.battle(p).nth(ix))
            .is_some_and(|i| i.suspended());
        // §15-7-4: paying the unsuspend is the player's choice — the gate is the run's first question.
        if !is_suspended {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&INH_UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::UnsuspendSelf),
        benefit: &EffectStage::Process(|ctx, _input| {
            // A level-less Digimon (§2-9) can't be "lowest level"; a tie is a real pick.
            let min_level =
                CardNumber::lowest(ctx.all_digimons(Filter::your_digimon()).into_iter().map(
                    |iid| {
                        top_card_def(ctx.game, ctx.registry, iid)
                            .map_or(CardNumber::ABSENT, |d| d.effective_level())
                    },
                ));
            let lvl = min_level;
            if !lvl.exists() {
                return Ok(Outcome::Nothing); // no levelled own Digimon — the delete has no target
            };
            let Some(victim) = ctx.pick_digimon_prompt(
                Filter::your_digimon().min_level(lvl).max_level(lvl),
                false,
                &INH_DELETE,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-064",
    name: "メガドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Purple/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Cyborg] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["サイボーグ型"],
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DM] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_4,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 Digimon card from your trash face down as this Digimon's bottom digivolution card, delete 2 of your opponent's play cost 4 or lower Digimon. For each of this Digimon's face-down digivolution cards, add 1 to this effect's play cost maximum.",
                "【登場時】【進化時】自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、登場コスト4以下の相手のデジモン2体を消滅させる。このデジモンの裏向きの進化元1枚ごとに、この効果の登場コスト上限+1。",
                "【登場時】【進化時】從我方廢卡區中，將1張數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，消滅對方2隻登場消耗值4以下的數碼寶貝。此數碼寶貝每有1張背面朝上的進化元卡，此效果的登場消耗值上限+1。",
                "【登场时】【进化时】可从我方的废弃区中，将1张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并消灭对方2只登场费用不高于4的数码宝贝。此数码宝贝每持有1张正面朝下的进化源，此效果的登场费用上限+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】［每回合1次］",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] By unsuspending this Digimon, delete 1 of your Digimon with the lowest level.",
                "【アタック終了時】[ターンに1回]このデジモンをアクティブにすることで、最もLv.の低い自分のデジモン1体を消滅させる。",
                "【攻擊結束時】［每回合1次］將此數碼寶貝置為活動狀態，並消滅我方1隻Lv.最低的數碼寶貝。",
                "【攻击结束时】［每回合1次］可将此数码宝贝转换为活跃状态，并消灭我方1只Lv.数值最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by trashing 1 [Cyborg] or [Ver.4] trait card from your hand, reduce the play cost by 2.",
                "このカードが登場するとき、自分の手札から、特徴に「サイボーグ型」/「Ver.4」を持つカード1枚を破棄することで、支払う登場コスト-2。",
                "這張卡片登場時，從我方手牌中，廢除1張擁有「生化型」/「Ver.4」的卡片，耗費登場消耗值-2。",
                "当此卡牌将要登场时，可从我方的手牌中，丢弃1张拥有“改造型”/“Ver.4”特征的卡牌，并使需支付的登场费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_PLAY_DISCOUNT_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIG_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIG_STAGES,
            },
        ),
        // Inherited [End of Attack][OPT].
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_UNSUSPEND_DELETE_LOWEST_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CYBORG_HAND: CardDef = CardDef {
        number: "T-CYB",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static TRASH_DGM: CardDef = CardDef {
        number: "T-TR",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Digimon at various play costs.
    static FOE_C4: CardDef = CardDef {
        number: "T-C4",
        name: "Cost4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_C5: CardDef = CardDef {
        number: "T-C5",
        name: "Cost5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_C6: CardDef = CardDef {
        number: "T-C6",
        name: "Cost6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn the_placement_is_the_cost_and_the_rest_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-064"]));
        g.players[0].trash = vec!["T-TR".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-064".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("the face-down placement must gate the rest of the box (§15-7-2)");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [crate::OpData::PlaceFacedownAsDigivolution {
                    source: FacedownSource::Trash { .. },
                    ..
                }]
            ),
            "the cost batch holds the placement and nothing else: {cost:?}"
        );
    }

    // effect[0]: trashing a [Cyborg] hand card reduces play cost 7 → 5.
    #[test]
    fn would_be_played_reduces_cost_by_2() {
        let reg = Registry::new(vec![&CARD, &CYBORG_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX9-064".into(), "T-CYB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(crate::memory_from(e.committed(), 0), -5, "7 − 2 = 5 paid");
    }

    // effect[1] PER-TARGET cap: with N = 1 (no prior face-down), cap = 4 + 1 = 5. Two cost-5 foes are
    // EACH within the cap → both deletable (this is NOT a sum cap: 5 + 5 = 10 would be over a sum cap).
    #[test]
    fn on_play_per_target_cap_deletes_two() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &FOE_C5, &FOE_C6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-064"]);
        // Post-cost board: the card the cost places ⇒ N = 1, cap 5.
        me.set_facedown_digivolution(vec!["T-TR".into()]);
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(10, &["T-C5"])); // cost 5 ≤ cap 5 → deletable
        g.players[1].battle.push(inst(11, &["T-C5"])); // cost 5 ≤ cap 5 → deletable
        g.players[1].battle.push(inst(12, &["T-C6"])); // cost 6 > cap 5 → NOT a candidate
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10, 11]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-064".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, then, .. }) =
            CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("expected a paid cost");
        };
        assert!(matches!(
            cost.as_slice(),
            [crate::OpData::PlaceFacedownAsDigivolution { .. }]
        ));
        match then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause")
        {
            crate::OutcomeData::Sequence(ops) => {
                assert!(ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&10))));
                assert!(ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&11))));
                assert!(
                    !ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&12))),
                    "the cost-6 foe is over the per-target cap of 5"
                );
            }
            other => panic!("expected the deletes, got {other:?}"),
        }
    }

    // effect[1] cap scales: 1 pre-existing face-down → N = 2 → cap = 6, so a cost-6 foe joins the pool.
    #[test]
    fn on_play_cap_scales_with_facedown() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &FOE_C6]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-064"]);
        // Post-cost board: 1 pre-existing + the card the cost places ⇒ N = 2, cap 6.
        me.set_facedown_digivolution(vec!["T-TR".into(), "T-TR".into()]);
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(12, &["T-C6"])); // cost 6 ≤ cap 6
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![12]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-064".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { then, .. }) =
            CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("expected a paid cost");
        };
        match then(&ctx, &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&12))),
                "cap 4 + 2 = 6 makes the cost-6 foe deletable, got {ops:?}"
            ),
            other => panic!("expected the delete, got {other:?}"),
        }
    }

    // A Purple Lv.4 body with NO [Cyborg]/[DM] trait, so exactly one digivolve line matches and the
    // engine asks no cost choice.
    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // effect[2] `[When Digivolving]` end-to-end: the per-target cap of 4 + 1 lets BOTH cost-5 foes go
    // in one activation while the cost-6 one is never a candidate.
    #[test]
    fn when_digivolving_end_to_end_deletes_two_within_the_cap() {
        let reg = Registry::new(vec![&CARD, &SRC4, &TRASH_DGM, &FOE_C5, &FOE_C6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["EX9-064".into()];
        g.players[0].trash = vec!["T-TR".into()];
        g.players[0].deck = vec!["T-TR".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-C5"])); // cost 5 ≤ cap 5
        g.players[1].battle.push(inst(11, &["T-C5"])); // cost 5 ≤ cap 5
        g.players[1].battle.push(inst(12, &["T-C6"])); // cost 6 > cap 5
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![0]),   // §15-7-4: accept the placement cost
                Answer::Indices(vec![0]),   // place trash Digimon #0 face down (the cost)
                Answer::Iids(vec![10, 11]), // per-target cap, not a sum cap
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.facedown_digivolution().to_vec()),
            Some(vec!["T-TR".to_string()])
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![12],
            "both cost-5 foes went; the cost-6 one was never offered"
        );
        assert_eq!(c.memory, 4 - 4, "the Purple Lv.4 line cost 4");
    }

    // effect[3] inherited `[End of Attack][OPT]` end-to-end: the carrier attacks (so it is suspended
    // when the attack ends, making the cost payable), unsuspends itself, and deletes your
    // lowest-level Digimon.
    #[test]
    fn inherited_unsuspend_deletes_own_lowest_end_to_end() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &FOE_C4, &FOE_C5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-064", "T-C5"])); // Lv.5 top, Megadramon buried
        g.players[0].battle.push(inst(2, &["T-C4"])); // Lv.4 = your lowest
        g.players[1].security = vec!["T-TR".into()]; // 2000 DP — the attacker survives it
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the carrier survived");
        assert!(
            !carrier.suspended,
            "the unsuspend cost is visible: attacking suspended it, the box turned it back"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "your lowest-level Digimon was deleted"
        );
    }

    // §15-7-4: placing the trash Digimon is the player's choice — declining ends the box.
    #[test]
    fn declining_the_place_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &FOE_C4, &TRASH_DGM]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-064"]));
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(10, &["T-C4"]));
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Indices(vec![0]))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-064".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "declined → nothing placed, nothing deleted"
        );
    }

    // §15-7-4: the inherited unsuspend cost is the player's choice too — declining keeps the carrier
    // suspended and spares your lowest-level Digimon.
    #[test]
    fn declining_the_inherited_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        let mut carrier = inst(1, &["T-TR", "EX9-064"]);
        carrier.suspended = true;
        g.players[0].battle.push(carrier);
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-064".into()),
            0,
            crate::LiveEvent::AttackEnded { attacker: 1 },
            When::EndOfAttack,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[3].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "declined → no unsuspend, no delete"
        );
    }
    // effect[1] skips entirely with no Digimon in trash (unpayable cost).
    #[test]
    fn empty_trash_skips_the_effect() {
        let reg = Registry::new(vec![&CARD, &FOE_C4]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-064"]));
        g.players[1].battle.push(inst(10, &["T-C4"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-064".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[1].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // inherited [End of Attack][OPT]: unsuspend (cost) then delete YOUR lowest-level Digimon.
    #[test]
    fn inherited_unsuspend_deletes_own_lowest() {
        static LV4: CardDef = CardDef {
            number: "T-L4",
            name: "Lv4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV4, &TRASH_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        // The carrier (a suspended Megadramon over an under-card) supplies the inherited box.
        let mut carrier = inst(1, &["T-TR", "EX9-064"]);
        carrier.suspended = true;
        g.players[0].battle.push(carrier); // level 5 (EX9-064 top)
        g.players[0].battle.push(inst(2, &["T-L4"])); // level 4 = your lowest
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Iids(vec![2]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-064".into()),
            0,
            crate::LiveEvent::AttackEnded { attacker: 1 },
            When::EndOfAttack,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, then, .. }) =
            CARD.effects[3].test_run(&ctx).expect("no pause")
        else {
            panic!("expected a paid cost");
        };
        assert!(
            matches!(cost.as_slice(), [crate::OpData::Unsuspend { iid: 1 }]),
            "the unsuspend is the whole cost batch, got {cost:?}"
        );
        match then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause")
        {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::Delete { iid: 2 })),
                "deletes your lowest-level (Lv.4)"
            ),
            other => panic!("expected the delete, got {other:?}"),
        }
    }

    // inherited box does NOT fire when the carrier is already unsuspended (unpayable cost).
    #[test]
    fn inherited_inert_when_not_suspended() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["T-TR", "EX9-064"])); // unsuspended
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-064".into()),
            0,
            crate::LiveEvent::AttackEnded { attacker: 1 },
            When::EndOfAttack,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[3].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }
}
