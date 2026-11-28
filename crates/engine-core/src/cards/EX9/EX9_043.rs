//! EX9-043 MetalTyrannomon（メタルティラノモン） — digimon / green·black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Cyborg]·[DM]·[Ver.5].
//! Digivolve: colors green·black; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕名称に「ティラノモン」を含むLv.4/特徴に「DM」を持つLv.4:コスト3
//! このカードが登場するとき、自分の手札から、特徴に「サイボーグ型」/「Ver.5」を持つカード1枚を破棄することで、支払う登場コスト-2。【登場時】【進化時】自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体をこのデジモンの裏向きの進化元1枚ごとに、≪退化1≫。その後、DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: ≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_043::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex9_043::DELETE_PICK;
use crate::decision::prompt::catalog::ex9_043::PLACE_DEDIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex9_043::REDUCE_GATE;
use crate::decision::prompt::catalog::ex9_043::REDUCE_PICK;

const REDUCE_TRAITS: &[&crate::TraitRef] = &[
    &crate::card_query::catalog::ex9_043::TRAIT_EXACT_1,
    &crate::card_query::catalog::ex9_043::TRAIT_EXACT_2,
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

/// `[On Play]`/`[When Digivolving]`: place 1 trash Digimon face down, ＜De-Digivolve N＞ to 1 opponent
/// Digimon, then delete 1 opponent Digimon with DP ≤ 3000.
static ON_PLAY_WHEN_DIG_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_DEDIGIVOLVE_GATE),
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
            let mut ops: Vec<Op> = Vec::new();

            // ＜De-Digivolve N＞ to 1 chosen opponent Digimon (mandatory "to 1 of your opponent's Digimon").
            let dd_cands = ctx.all_digimons(Filter::opponent_digimon());
            if !dd_cands.is_empty()
                && let Some(target) = ctx
                    .pick_from_iids_prompt(dd_cands, 1, 1, &DEDIGIVOLVE_PICK)?
                    .first()
                    .cloned()
            {
                // Q5628: N INDEPENDENT ＜De-Digivolve 1＞ activations — never one ＜De-Digivolve N＞
                // (§16-12: separate instances are processed separately, with the target's state
                // confirmed after each, so an immunity gained part-way stops the later ones).
                for _ in 0..u8::try_from(n).unwrap_or(u8::MAX) {
                    ops.push(Op::DeDigivolve {
                        iid: target.clone(),
                        max: 1,
                    });
                }
            }

            if ops.is_empty() {
                delete_low_dp(ctx)
            } else {
                Ok(Outcome::then_sequence(ops, |ctx, _| delete_low_dp(ctx)))
            }
        }),
    }),
};

fn delete_low_dp(ctx: &Ctx) -> RunResult {
    let del_cands = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    let Some(victim) = ctx
        .pick_from_iids_prompt(del_cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-043",
    name: "メタルティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Green/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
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
        // [Special Digivolution Condition] Lv.4 w/[Tyrannomon] in name: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("ティラノモン"),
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
        crate::TypeTrait::VER_5,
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
                "[On Play] [When Digivolving] By placing 1 Digimon card from your trash face down as this Digimon's bottom digivolution card, to 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for each of this Digimon's face-down digivolution cards. Then, delete 1 of your opponent's 3000 DP or lower Digimon.",
                "【登場時】【進化時】自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体をこのデジモンの裏向きの進化元1枚ごとに、≪退化1≫。その後、DP3000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】從我方廢卡區中，將1張數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝每有1張背面朝上的進化元卡，將對方1隻數碼寶貝《退化1》。之後，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【登场时】【进化时】可从我方的废弃区中，将1张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，且此数码宝贝每持有1张正面朝下的进化源，将对方的1只数码宝贝《退化1》。此后，消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by trashing 1 [Cyborg] or [Ver.5] trait card from your hand, reduce the play cost by 2.",
                "このカードが登場するとき、自分の手札から、特徴に「サイボーグ型」/「Ver.5」を持つカード1枚を破棄することで、支払う登場コスト-2。",
                "這張卡片登場時，從我方手牌中，廢除1張擁有「生化型」/「Ver.5」的卡片，耗費登場消耗值-2。",
                "当此卡牌将要登场时，可从我方的手牌中，丢弃1张拥有“改造型”/“Ver.5”特征的卡牌，并使需支付的登场费用-2。",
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
            grants: &[Modifier::Keyword(Property::Piercing)],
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
        colors: &[Color::Green],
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
    // A stacked opponent Digimon (has an under-card to De-Digivolve).
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-W",
        name: "Weakmon",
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

    #[test]
    fn the_placement_is_the_cost_and_the_rest_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-043"]));
        g.players[0].trash = vec!["T-TR".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-043".into()),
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
        g.players[0].hand = vec!["EX9-043".into(), "T-CYB".into()];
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

    // effect[1]: place trash Digimon (N = 1), ＜De-Digivolve 1＞ the stacked foe, delete the 3000 foe.
    #[test]
    fn on_play_dedigivolve_then_delete() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &OPP5, &UNDER, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-043"]);
        // Post-cost board: the card the cost places ⇒ N = 1.
        me.set_facedown_digivolution(vec!["T-TR".into()]);
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-O5"])); // stacked 8000 DP
        g.players[1].battle.push(inst(11, &["T-W"])); // 3000 DP → deletable
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10]),
            Answer::Iids(vec![11]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-043".into()),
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
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert_eq!(
                    ops.iter()
                        .filter(|o| matches!(o, crate::OpData::DeDigivolve { iid: 10, max: 1 }))
                        .count(),
                    1,
                    "1 ＜De-Digivolve 1＞ instance (1 face-down after placing), got {ops:?}"
                );
            }
            other => panic!("expected the bought steps, got {other:?}"),
        }
    }

    // effect[1] De-Digivolve scales: 1 pre-existing face-down → N = 2 → ＜De-Digivolve 2＞.
    #[test]
    fn dedigivolve_scales_with_facedown() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &OPP5, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-043"]);
        // Post-cost board: 1 pre-existing + the card the cost places ⇒ N = 2.
        me.set_facedown_digivolution(vec!["T-TR".into(), "T-TR".into()]);
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER", "T-UNDER", "T-O5"]));
        // No ≤3000 foe → the delete step finds no candidate and is skipped.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-043".into()),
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
            crate::OutcomeData::ThenSequence { ops, .. } => assert_eq!(
                ops.iter()
                    .filter(|o| matches!(o, crate::OpData::DeDigivolve { iid: 10, max: 1 }))
                    .count(),
                2,
                "Q5628: 2 SEPARATE ＜De-Digivolve 1＞ instances (2 face-down after placing), \
                 got {ops:?}"
            ),
            other => panic!("expected the bought steps, got {other:?}"),
        }
    }

    // effect[2] `[When Digivolving]` end-to-end: the digivolve registration pays the place cost,
    // ＜De-Digivolve 1＞s the stacked opponent and deletes the 3000 DP one.
    #[test]
    fn when_digivolving_end_to_end_dedigivolves_then_deletes() {
        let reg = Registry::new(vec![&CARD, &CYBORG_HAND, &TRASH_DGM, &OPP5, &UNDER, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-CYB"])); // Green Lv.4 ⇒ the sole matching cost-4 line
        g.players[0].hand = vec!["EX9-043".into()];
        g.players[0].trash = vec!["T-TR".into()];
        g.players[0].deck = vec!["T-TR".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-O5"])); // the only ＜De-Digivolve＞ target
        g.players[1].battle.push(inst(11, &["T-W"])); // 3000 DP — the only delete target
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
                Answer::Iids(vec![10]),   // ＜De-Digivolve 1＞
                Answer::Iids(vec![11]),   // delete the 3000 DP Digimon
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("メタルティラノモン");
        assert_eq!(me.facedown_digivolution(), vec!["T-TR".to_string()]);
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-UNDER".to_string()]),
            "1 face-down card ⇒ ＜De-Digivolve 1＞"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 3000 DP Digimon was deleted"
        );
        assert_eq!(c.memory, 4 - 4, "the Green Lv.4 line cost 4");
    }

    // §15-7-4: placing the trash Digimon is the player's choice — declining ends the whole box, so
    // the 3000 DP foe is not deleted either (Q4797).
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &WEAK, &TRASH_DGM]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-043"]));
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(11, &["T-W"]));
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Indices(vec![0]))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-043".into()),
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
            "declined → no placement, no ＜De-Digivolve＞, no delete"
        );
    }
    // Q4797: with no Digimon in trash to place, the whole effect (De-Digivolve + delete) is skipped.
    #[test]
    fn empty_trash_skips_whole_effect() {
        let reg = Registry::new(vec![&CARD, &WEAK]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-043"]));
        g.players[1].battle.push(inst(11, &["T-W"])); // a 3000 foe that must NOT be deleted
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-043".into()),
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
    fn inherited_grants_piercing() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-043", "T-HOST"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }
}
