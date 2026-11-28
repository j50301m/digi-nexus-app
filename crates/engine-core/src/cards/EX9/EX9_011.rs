//! EX9-011 MetalGreymon（メタルグレイモン） — digimon / red·black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Cyborg]·[DM]·[Ver.1].
//! Digivolve: colors red·black; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕名称に「グレイモン」を含むLv.4/特徴に「DM」を持つLv.4:コスト3
//! このカードが登場するとき、自分の手札から、特徴に「サイボーグ型」/「Ver.1」を持つカード1枚を破棄することで、支払う登場コスト-2。【登場時】【進化時】自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、DP合計5000まで、相手のデジモンを消滅させる。このデジモンの裏向きの進化元1枚ごとに、この効果のDP上限+2000。
//! Inherited: ≪Sアタック+1≫（このデジモンがチェックする枚数+1）
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_011::DELETE_PICK;
use crate::decision::prompt::catalog::ex9_011::PLACE_DELETE_GATE;
use crate::decision::prompt::catalog::ex9_011::REDUCE_GATE;
use crate::decision::prompt::catalog::ex9_011::REDUCE_PICK;

/// The `[Cyborg]`-or-`[Ver.1]` hand card indices eligible as the reduction cost.
const REDUCE_TRAITS: &[&crate::TraitRef] = &[
    &crate::card_query::catalog::ex9_011::TRAIT_EXACT_1,
    &crate::card_query::catalog::ex9_011::TRAIT_EXACT_2,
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

/// `[On Play]`/`[When Digivolving]`: place 1 trash Digimon face down, then delete up to (5000 + 2000 ×
/// face-down dvc) total DP of the opponent's Digimon.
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

            let n = facedown_digivolution_count(ctx.game, me);
            let cap = CardNumber::new(5000_i32).plus(CardNumber::new(n as i32).times(2000));
            let targets = ctx.pick_digimons_sum_capped_prompt(
                Filter::opponent_digimon(),
                cap.plus(ctx.dp_deletion_cap_bonus()),
                &DELETE_PICK,
            )?;
            Ok(Outcome::Sequence(
                Simultaneous::Delete { targets }.into_ops(),
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-011",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Red/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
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
        // [Special Digivolution Condition] Lv.4 w/[Greymon] in name: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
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
        crate::TypeTrait::VER_1,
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
                "[On Play] [When Digivolving] By placing 1 Digimon card from your trash face down as this Digimon's bottom digivolution card, delete up to 5000 DP total worth of your opponent's Digimon. For each of this Digimon's face-down digivolution cards, add 2000 to this effect's DP maximum.",
                "【登場時】【進化時】自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、DP合計5000まで、相手のデジモンを消滅させる。このデジモンの裏向きの進化元1枚ごとに、この効果のDP上限+2000。",
                "【登場時】【進化時】從我方廢卡區中，將1張數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，消滅對方合計在DP值5000以內的數碼寶貝。此數碼寶貝每有1張背面朝上的進化元卡，此效果的DP上限+2000。",
                "【登场时】【进化时】可从我方的废弃区中，将1张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并消灭对方DP合计最高为5000的数码宝贝。此数码宝贝每持有1张正面朝下的进化源，此效果的DP上限+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by trashing 1 [Cyborg] or [Ver.1] trait card from your hand, reduce the play cost by 2.",
                "このカードが登場するとき、自分の手札から、特徴に「サイボーグ型」/「Ver.1」を持つカード1枚を破棄することで、支払う登場コスト-2。",
                "這張卡片登場時，從我方手牌中，廢除1張擁有「生化型」/「Ver.1」的卡片，耗費登場消耗值-2。",
                "当此卡牌将要登场时，可从我方的手牌中，丢弃1张拥有“改造型”/“Ver.1”特征的卡牌，并使需支付的登场费用-2。",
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
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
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
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A trash Digimon to place face down (the §15-7-2 cost).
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
    static FOE_3000: CardDef = CardDef {
        number: "T-F3",
        name: "Foethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_6000: CardDef = CardDef {
        number: "T-F6",
        name: "Foesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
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
        g.players[0].battle.push(inst(1, &["EX9-011"]));
        g.players[0].trash = vec!["T-TR".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-011".into()),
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
        g.players[0].hand = vec!["EX9-011".into(), "T-CYB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&REDUCE_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the reduce gate was offered");
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), -5, "7 − 2 = 5 paid");
        // The [Cyborg] card was trashed as the reduction cost, so it left the hand. (The subsequent
        // mandatory [On Play] "place 1 Digimon from trash face down" may then relocate that same card
        // from trash to a face-down digivolution card — so assert only that it left the HAND here; the
        // pure-handler tests cover the on-play place/delete path in isolation.)
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-CYB"),
            "the [Cyborg] card left the hand (trashed as cost)"
        );
    }

    // effect[1] cap: with the just-placed face-down card (1 dvc) the cap = 5000 + 2000 = 7000, so a
    // 3000 + 3000 = 6000 pair is deletable, but the 6000 DP foe alone is 6000 ≤ 7000 too. Verify the
    // cap by driving the pure handler: with cap 7000, a single 6000 foe is deletable.
    #[test]
    fn on_play_deletes_within_scaled_cap() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &FOE_3000, &FOE_6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-011"]);
        me.set_facedown_digivolution(vec!["T-TR".into()]); // the post-cost face-down card
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-TR".into()]; // a trash Digimon to place (the cost)
        g.players[1].battle.push(inst(10, &["T-F3"])); // 3000
        g.players[1].battle.push(inst(11, &["T-F6"])); // 6000
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10, 11]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-011".into()),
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
        // 9000 > cap 7000 → the sum-capped pick rejects the invalid answer and pauses again.
        assert!(
            then(
                &ctx,
                &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
            )
            .is_err(),
            "an over-cap subset is rejected (pauses for a valid pick)"
        );
    }

    // effect[1]: place the trash Digimon, then delete a single foe within the cap.
    #[test]
    fn on_play_places_facedown_and_deletes() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &FOE_6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-011"]);
        // Post-cost board: the card the cost places ⇒ cap 5000 + 2000.
        me.set_facedown_digivolution(vec!["T-TR".into()]);
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(11, &["T-F6"])); // 6000 ≤ cap 7000
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![11]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-011".into()),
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
        match CARD.effects[1].test_run(&ctx).expect("no pause") {
            crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
                cost, then, ..
            }) => {
                assert!(
                    matches!(
                        cost.as_slice(),
                        [crate::OpData::PlaceFacedownAsDigivolution { .. }]
                    ),
                    "the place-trash-facedown cost is its own batch, got {cost:?}"
                );
                let bought = then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
                )
                .expect("no pause");
                assert!(
                    matches!(bought, crate::OutcomeData::Sequence(ref ops)
                        if matches!(ops.as_slice(), [crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets })] if targets == &[11])),
                    "deletes the 6000 foe"
                );
            }
            other => panic!("expected a paid cost, got {other:?}"),
        }
    }

    // effect[2] `[When Digivolving]` end-to-end: the digivolve registration runs the same body
    // through the Engine — the trash Digimon becomes a face-down digivolution card and a foe
    // within the (5000 + 2000 × 1) cap is deleted.
    #[test]
    fn when_digivolving_end_to_end_places_and_deletes() {
        let reg = Registry::new(vec![&CARD, &CYBORG_HAND, &TRASH_DGM, &FOE_6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-CYB"])); // Red Lv.4 → the sole matching cost-4 line
        g.players[0].hand = vec!["EX9-011".into()];
        g.players[0].trash = vec!["T-TR".into()];
        g.players[0].deck = vec!["T-F3".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(11, &["T-F6"])); // 6000 ≤ cap 7000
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
                Answer::Indices(vec![0]), // place trash Digimon #0 face down (the §15-7-2 cost)
                Answer::Iids(vec![11]),   // delete the 6000 DP foe
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("メタルグレイモン");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-011"));
        assert_eq!(
            me.facedown_digivolution(),
            vec!["T-TR".to_string()],
            "the trash Digimon was placed face down as the bottom digivolution card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 6000 DP foe (≤ the 7000 cap) was deleted"
        );
        assert_eq!(c.memory, 4 - 4, "the Red Lv.4 line cost 4");
    }

    // §15-7-4: placing the trash Digimon is the player's choice — declining ends the effect.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &FOE_6000]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-011"]));
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(11, &["T-F6"]));
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Indices(vec![0]))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-011".into()),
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
            "declined → nothing is placed and nothing is deleted"
        );
    }
    // effect[1] skips entirely with no Digimon in trash (unpayable cost).
    #[test]
    fn empty_trash_skips_the_effect() {
        let reg = Registry::new(vec![&CARD, &FOE_6000]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-011"]));
        g.players[1].battle.push(inst(11, &["T-F6"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-011".into()),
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
    fn inherited_grants_security_attack() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-011", "T-HOST"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }
}
