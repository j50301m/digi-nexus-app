//! EX9-018 MetalMamemon（メタルマメモン） — Digimon / Blue·Black / Lv.5 / DP 7000 / play cost 7 / Ultimate / Data /
//!   [Cyborg]/[DM]/[Ver.2].
//! Digivolve: Blue/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Mamemon]: Cost 1 / Lv.4 w/[DM] trait: Cost 3.
//! [Effect]
//!   When this card would be played, by trashing 1 [Cyborg] or [Ver.2] trait card from your hand,
//!     reduce the play cost by 2.
//!   [On Play] [When Digivolving] By placing 1 Digimon card from your trash face down as this
//!     Digimon's bottom digivolution card, from 1 of your opponent's Digimon, trash any 1 digivolution
//!     card for each of this Digimon's face-down digivolution cards. Then, return 1 of their Digimon
//!     with no digivolution cards to the bottom of the deck.
//! [Inherited] [End of Your Turn] [Once Per Turn] 1 of your Digimon unsuspends.
//! [Security] (none)
//! Q&A:
//!   Q4759 — the play-cost-reduce clause can be used even when this card is played without paying the
//!     cost.
//!   Q4760 — the trash-digivolution part trashes cards from ONLY ONE chosen opponent Digimon (you
//!     choose 1 Digimon, then choose ITS digivolution cards) — NOT spread across multiple.
//!   Q4761 — the "Then, return …" part CANNOT process if the "by placing …" cost isn't met; with no
//!     Digimon in trash to place, the WHOLE effect (trash + return) is skipped.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_018::PLACE_TRASH_GATE;
use crate::decision::prompt::catalog::ex9_018::REDUCE_GATE;
use crate::decision::prompt::catalog::ex9_018::REDUCE_PICK;
use crate::decision::prompt::catalog::ex9_018::RETURN_PICK;
use crate::decision::prompt::catalog::ex9_018::TARGET_PICK;

const REDUCE_TRAITS: &[&crate::TraitRef] = &[
    &crate::card_query::catalog::ex9_018::TRAIT_EXACT_1,
    &crate::card_query::catalog::ex9_018::TRAIT_EXACT_2,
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

/// `[On Play]`/`[When Digivolving]`: place 1 trash Digimon face down, then from 1 chosen opponent
/// Digimon (Q4760) trash N of its dv cards, then return 1 no-dv opponent Digimon to the deck bottom.
static ON_PLAY_WHEN_DIG_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_TRASH_GATE),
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

            // "from 1 of your opponent's Digimon, trash any 1 digivolution card for each face-down dvc"
            // — a SINGLE chosen opponent Digimon (Q4760). Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
            let with_dv: Vec<Iid> = ctx
                .all_digimons(Filter::opponent_digimon())
                .into_iter()
                .collect();
            if !with_dv.is_empty()
                && let Some(target) = ctx
                    .pick_from_iids_prompt(with_dv, 1, 1, &TARGET_PICK)?
                    .first()
                    .cloned()
            {
                // One card per face-down card of this Digimon; the engine caps the pick at what
                // the target holds and forces it when the whole pile must go.
                if n > 0 {
                    ops.push(Op::TrashChosenDigivolution {
                        iid: target,
                        count: Declared::Fixed(u8::try_from(n).unwrap_or(u8::MAX)),
                        digiburst: false,
                        selected: None,
                    });
                }
            }

            if ops.is_empty() {
                // Nothing trashed: the return is judged on the board as it stands.
                return then_return_a_bare_one(ctx);
            }
            Ok(Outcome::then_sequence(ops, |ctx, _applied| {
                then_return_a_bare_one(ctx)
            }))
        }),
    }),
};

/// "Then, return 1 of their Digimon with no digivolution cards to the bottom of the deck." — the
/// pool is read on the POST-trash board (§15-8-3-7): a Digimon step 1 really emptied qualifies, one
/// whose trash was blocked keeps its cards and does not.
fn then_return_a_bare_one(ctx: &Ctx) -> RunResult {
    let no_dv = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    if no_dv.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx
            .pick_from_iids_prompt(no_dv, 1, 1, &RETURN_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                iid: iid.clone(),
                top: false,
            }]),
            None => Outcome::Nothing,
        },
    )
}

use crate::decision::prompt::catalog::ex9_018::INH_UNSUSPEND;

/// Inherited `[End of Your Turn][OPT]`: 1 of your Digimon unsuspends.
fn inherited_unsuspend(ctx: &Ctx) -> RunResult {
    // §1-3-3: already-active Digimon remain legal targets.
    let cands = ctx.all_digimons(Filter::your_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &INH_UNSUSPEND)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-018",
    name: "メタルマメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Blue/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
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
        // [Special Digivolution Condition] [Mamemon]: Cost 1 (no colour gate).
        DigivolveReq {
            name_exact: Some("マメモン"),
            cost: 1,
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
        crate::TypeTrait::VER_2,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】［每回合1次］",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon unsuspends.",
                "【自分のターン終了時】[ターンに1回]自分のデジモン1体をアクティブにする。",
                "【我方回合結束時】［每回合1次］將我方1隻數碼寶貝置為活動狀態。",
                "【我方的回合结束时】［每回合1次］将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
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
                "[On Play] [When Digivolving] By placing 1 Digimon card from your trash face down as this Digimon's bottom digivolution card, from 1 of your opponent's Digimon, trash any 1 digivolution card for each of this Digimon's face-down digivolution cards. Then, return 1 of their Digimon with no digivolution cards to the bottom of the deck.",
                "【登場時】【進化時】自分のトラッシュから、デジモンカード1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体の進化元をこのデジモンの裏向きの進化元1枚ごとに、選んで1枚破棄する。その後、進化元を持たない相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】從我方廢卡區中，將1張數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝每有1張背面朝上的進化元卡，選擇並廢除1張對方1隻數碼寶貝的進化元卡。之後，將對方1隻未持有進化元的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】可从我方的废弃区中，将1张数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并选择对方的1只数码宝贝，此数码宝贝每持有1张正面朝下的进化源，丢弃被选中数码宝贝的1张进化源。此后，将对方1只没有进化源的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by trashing 1 [Cyborg] or [Ver.2] trait card from your hand, reduce the play cost by 2.",
                "このカードが登場するとき、自分の手札から、特徴に「サイボーグ型」/「Ver.2」を持つカード1枚を破棄することで、支払う登場コスト-2。",
                "這張卡片登場時，從我方手牌中，廢除1張擁有「生化型」/「Ver.2」的卡片，耗費登場消耗值-2。",
                "当此卡牌将要登场时，可从我方的手牌中，丢弃1张拥有“改造型”/“Ver.2”特征的卡牌，并使需支付的登场费用-2。",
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
        // [End of Your Turn] = `When::EndOfTurn` (fires at the controller's OWN turn end, §-mapped
        // from `Event::TurnEnded`); no extra gate needed.
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_unsuspend(ctx),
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
        colors: &[Color::Blue],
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
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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
        g.players[0].battle.push(inst(1, &["EX9-018"]));
        g.players[0].trash = vec!["T-TR".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-018".into()),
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
        g.players[0].hand = vec!["EX9-018".into(), "T-CYB".into()];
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
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), -5, "7 − 2 = 5 paid");
    }

    // effect[1] (Q4760): with 1 face-down dvc placed (count becomes 2), trash 2 dv cards from the ONE
    // chosen opponent Digimon; then a no-dv opponent Digimon returns to the deck bottom.
    #[test]
    fn on_play_single_target_trash_then_return() {
        let reg = Registry::new(vec![&CARD, &TRASH_DGM, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-018"]);
        // Post-cost board: 1 pre-existing + the card the cost places ⇒ N = 2.
        me.set_facedown_digivolution(vec!["T-UNDER".into(), "T-UNDER".into()]);
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-TR".into()]; // a trash Digimon to place (the cost)
        // Target: opp Digimon (iid 10) with 2 under-cards → both trashed → becomes no-dv.
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER", "T-UNDER", "T-OPP"]));
        // A separate opponent Digimon already with NO dv cards (a return candidate).
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10]),
            Answer::Iids(vec![11]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-018".into()),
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
        assert!(
            matches!(
                cost.as_slice(),
                [crate::OpData::PlaceFacedownAsDigivolution { .. }]
            ),
            "the placement is the whole cost batch, got {cost:?}"
        );
        let crate::OutcomeData::ThenSequence { ops, then } = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause") else {
            panic!("expected a two-step effect after the cost");
        };
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::TrashChosenDigivolution {
                    iid: 10,
                    count: Declared::Fixed(2),
                    digiburst: false,
                    ..
                }
            )),
            "trashes 2 dv cards from the ONE chosen Digimon (Q4760), got {ops:?}"
        );
        // On this board only iid 11 is bare, so that is what the return offers.
        let applied = crate::AppliedData::test_from_reports(vec![
            crate::OpReportData::Took,
            crate::OpReportData::Took,
        ]);
        match then(&ctx, &applied).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::ReturnToDeckBottom { iid: 11, .. })),
                "returns a no-dv opponent Digimon to the deck bottom, got {ops:?}"
            ),
            other => panic!("expected the return, got {other:?}"),
        }
    }

    // effect[2] `[When Digivolving]`, end-to-end: the digivolve registration pays the place cost, the
    // sole under-card of the opponent's only Digimon is trashed (want == pool, so no dv pick), and the
    // now dv-less Digimon returns to the bottom of the deck.
    #[test]
    fn when_digivolving_end_to_end_trashes_then_returns() {
        let reg = Registry::new(vec![&CARD, &CYBORG_HAND, &TRASH_DGM, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-CYB"])); // Blue Lv.4 ⇒ the sole matching cost-4 line
        g.players[0].hand = vec!["EX9-018".into()];
        g.players[0].trash = vec!["T-TR".into()];
        g.players[0].deck = vec!["T-TR".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-OPP"]));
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
                Answer::Iids(vec![10]),   // the single chosen opponent Digimon (Q4760)
                Answer::Iids(vec![10]),   // …now dv-less, so it is also the return target
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("メタルマメモン");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-018"));
        assert_eq!(
            me.facedown_digivolution(),
            vec!["T-TR".to_string()],
            "the trash Digimon paid the cost"
        );
        assert!(
            c.players[1].battle.is_empty(),
            "the opponent's Digimon was returned to the deck"
        );
        assert_eq!(
            c.players[1].deck,
            vec!["T-OPP".to_string()],
            "…to the BOTTOM (index 0; draws pop the tail)"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UNDER"),
            "its lone digivolution card was trashed first"
        );
    }

    // effect[3] inherited `[End of Your Turn][OPT]`, end-to-end: passing the turn unsuspends the
    // carrier. p1's unsuspend phase never touches p0's board, so this is readable on the committed
    // game.
    #[test]
    fn inherited_unsuspend_end_to_end_on_pass() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        let mut susp = inst(2, &["EX9-018", "T-OPP"]); // EX9-018 buried supplies the inherited box
        susp.suspended = true;
        g.players[0].battle.push(susp);
        g.players[1].deck = vec!["T-OPP".into(); 3]; // p1's turn-start draw
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[Answer::Iids(vec![2])]);
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("carrier");
        assert!(
            !carrier.suspended,
            "[End of Your Turn] unsuspended it before the turn changed hands"
        );
    }

    // §15-7-4: placing the trash Digimon is the player's choice — declining ends the whole box,
    // so the no-digivolution-card opponent is not returned either (Q4761).
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &TRASH_DGM]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-018"]));
        g.players[0].trash = vec!["T-TR".into()];
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Indices(vec![0]))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-018".into()),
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
            "declined → no placement, no trash, no return"
        );
    }
    // Q4761: with NO Digimon in trash to place, the whole effect (trash + return) is skipped.
    #[test]
    fn empty_trash_skips_whole_effect() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-018"]));
        g.players[1].battle.push(inst(11, &["T-OPP"])); // a no-dv Digimon that must NOT be returned
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-018".into()),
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

    // inherited [End of Your Turn][OPT]: a suspended own Digimon unsuspends.
    #[test]
    fn inherited_unsuspends_own_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        let mut susp = inst(2, &["T-OPP", "EX9-018"]); // EX9-018 buried supplies the inherited box
        susp.suspended = true;
        g.players[0].battle.push(susp);
        let answers = [Answer::Iids(vec![2])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(2),
            Some("EX9-018".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers,
            0,
        );
        match inherited_unsuspend(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(ops.iter().any(|o| matches!(&(o), crate::OpData::Unsuspend {
                        iid: expected_instance_0
                    } if expected_instance_0.eq(&ctx.game.test_reference(2)))))
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    #[test]
    fn selection_b_mandatory_end_turn_keeps_active_target() {
        let plain = &crate::cards::card_st1_03::CARD;
        let registry = Registry::new(vec![&CARD, plain]);
        for chosen in [2, 3] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number, plain.number], false),
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[1].deck = vec![plain.number.into(); 3];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            let records = selection_b_drive(&mut engine, &registry, Action::Pass, |d, _| {
                if d.prompt.label.as_ref() == Some(INH_UNSUSPEND.text()) {
                    saw = true;
                    selection_b_options(d, &[1, 2, 3]);
                    Answer::Iids(vec![chosen])
                } else {
                    selection_b_default(d)
                }
            });
            assert!(saw);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != 3))
            );
            assert!(
                !records.is_empty(),
                "capture turn-ending completion before any idle restoration"
            );
        }
    }
}
