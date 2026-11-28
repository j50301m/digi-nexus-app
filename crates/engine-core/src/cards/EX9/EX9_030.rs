//! EX9-030 Andromon（アンドロモン） — Digimon / Yellow·Black / Lv.5 / DP 7000 / play cost 7 / Ultimate / Vaccine /
//!   [Cyborg]/[DM]/[Ver.3].
//! Digivolve: Yellow/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Machine] or w/[DM] trait: Cost 3.
//! [Effect]
//!   When this card would be played, by trashing 1 [Cyborg] or [Ver.3] trait card from your hand,
//!     reduce the play cost by 2.
//!   [On Play] [When Digivolving] By placing 1 Digimon card from your trash face down as this
//!     Digimon's bottom digivolution card, 1 of your opponent's Digimon gets -3000 DP until their turn
//!     ends. It further gets -2000 DP for each of this Digimon's face-down digivolution cards.
//! [Inherited] ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)
//! Q&A:
//!   Q4784 — the play-cost-reduce clause can be used even when this card is played without paying the
//!     cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_030::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex9_030::PLACE_DEBUFF_GATE;
use crate::decision::prompt::catalog::ex9_030::REDUCE_GATE;
use crate::decision::prompt::catalog::ex9_030::REDUCE_PICK;

const REDUCE_TRAITS: &[&crate::TraitRef] = &[
    &crate::card_query::catalog::ex9_030::TRAIT_EXACT_1,
    &crate::card_query::catalog::ex9_030::TRAIT_EXACT_2,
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

/// `[On Play]`/`[When Digivolving]`: place 1 trash Digimon face down, then 1 opponent Digimon gets
/// −(3000 + 2000 × face-down dvc) DP until their turn ends.
static ON_PLAY_WHEN_DIG_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_DEBUFF_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashFacedownUnderSelf {
            count: 1,
            accept: |d| d.printed_card_type() == CardType::Digimon,
            prompt: &PLACE_ONE_TRASH_DIGIMON_FACEDOWN,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            let n = facedown_digivolution_count(ctx.game, me);
            let opps = ctx.all_digimons(Filter::opponent_digimon());
            if opps.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(opps, 1, 1, &DEBUFF_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -(3000 + 2000 * n as i32),
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-030",
    name: "アンドロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Yellow/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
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
        // [Special Digivolution Condition] Lv.4 w/[Machine] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["マシーン型"],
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
        crate::TypeTrait::VER_3,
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
                "[On Play] [When Digivolving] By placing 1 Digimon card from your trash face down as this Digimon's bottom digivolution card, 1 of your opponent's Digimon gets -3000 DP until their turn ends. It further gets -2000 DP for each of this Digimon's face-down digivolution cards.",
                "【登場時】【進化時】自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、相手のデジモン1体をDP-3000。このデジモンの裏向きの進化元1枚ごとに、このDPマイナス効果の数値-2000。",
                "【登場時】【進化時】從我方廢卡區中，將1張數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，對方1隻數碼寶貝的DP值-3000。此數碼寶貝每有1張背面朝上的進化元卡，此DP值減少效果的數值-2000。",
                "【登场时】【进化时】可从我方的废弃区中，将1张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，直到对方的回合结束为止，对方1只数码宝贝的DP-3000。此数码宝贝每持有1张正面朝下的进化源，此DP减少效果的数值再-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by trashing 1 [Cyborg] or [Ver.3] trait card from your hand, reduce the play cost by 2.",
                "このカードが登場するとき、自分の手札から、特徴に「サイボーグ型」/「Ver.3」を持つカード1枚を破棄することで、支払う登場コスト-2。",
                "這張卡片登場時，從我方手牌中，廢除1張擁有「生化型」/「Ver.3」的卡片，耗費登場消耗值-2。",
                "当此卡牌将要登场时，可从我方的手牌中，丢弃1张拥有“改造型”/“Ver.3”特征的卡牌，并使需支付的登场费用-2。",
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
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CYBORG_HAND: CardDef = CardDef {
        number: "T-CYB",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
    static FOE: CardDef = CardDef {
        number: "T-F",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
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
        g.players[0].battle.push(inst(1, &["EX9-030"]));
        g.players[0].trash = vec!["T-TR".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-030".into()),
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
        g.players[0].hand = vec!["EX9-030".into(), "T-CYB".into()];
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

    // effect[1]: 1 pre-existing face-down dvc → N = 2 after placing → −(3000 + 2×2000) = −7000 DP.
    #[test]
    fn on_play_scaled_debuff() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-030"]);
        // Post-cost board: 1 pre-existing + the card the cost places ⇒ N = 2.
        me.set_facedown_digivolution(vec!["T-TR".into(), "T-TR".into()]);
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(10, &["T-F"])); // 8000 DP
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-030".into()),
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
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::ModifyDp {
                        iid: 10,
                        delta: -7000,
                        ..
                    }
                )),
                "−(3000 + 2×2000) = −7000 (2 face-down after placing), got {ops:?}"
            ),
            other => panic!("expected the debuff, got {other:?}"),
        }
    }

    // effect[1] with no face-down before placing → N = 1 → −(3000 + 2000) = −5000 DP.
    #[test]
    fn on_play_base_debuff_no_prior_facedown() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-030"]);
        // Post-cost board: the card the cost places ⇒ N = 1.
        me.set_facedown_digivolution(vec!["T-TR".into()]);
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(10, &["T-F"]));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-030".into()),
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
        match then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause")
        {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::ModifyDp {
                        iid: 10,
                        delta: -5000,
                        ..
                    }
                )),
                "−(3000 + 1×2000) = −5000 (1 face-down after placing), got {ops:?}"
            ),
            other => panic!("expected the debuff, got {other:?}"),
        }
    }

    // effect[2] `[When Digivolving]` end-to-end: the digivolve registration places the trash Digimon
    // face down and the opponent's 8000 DP Digimon reads 3000 (−(3000 + 1×2000)).
    #[test]
    fn when_digivolving_end_to_end_places_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &CYBORG_HAND, &TRASH_DGM, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-CYB"])); // Yellow Lv.4 ⇒ the sole matching cost-4 line
        g.players[0].hand = vec!["EX9-030".into()];
        g.players[0].trash = vec!["T-TR".into()];
        g.players[0].deck = vec!["T-TR".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-F"])); // 8000 DP
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![0]), // §15-7-4: accept the placement cost
                Answer::Indices(vec![0]), // place trash Digimon #0 face down (the cost)
                Answer::Iids(vec![10]),   // the debuff target
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("アンドロモン");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-030"));
        assert_eq!(
            me.facedown_digivolution(),
            vec!["T-TR".to_string()],
            "the trash Digimon paid the cost"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            8000 - 5000,
            "−(3000 + 1×2000) with the just-placed card counted"
        );
        assert_eq!(c.memory, 4 - 4, "the Yellow Lv.4 line cost 4");
    }

    // §15-7-4: placing the trash Digimon is the player's choice — declining ends the effect.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &FOE, &TRASH_DGM]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-030"]));
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(10, &["T-F"]));
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Indices(vec![0]))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-030".into()),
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
            "declined → nothing placed, no debuff"
        );
    }
    // effect[1] skips entirely with no Digimon in trash (unpayable cost).
    #[test]
    fn empty_trash_skips_the_effect() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-030"]));
        g.players[1].battle.push(inst(10, &["T-F"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-030".into()),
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

    #[test]
    fn inherited_grants_blocker() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-030", "T-HOST"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
