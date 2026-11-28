//! EX9-050 Numemon（ヌメモン） — Black Digimon, Lv.4, DP 3000, play cost 3, Champion, Mollusk/DM/Ver.1, Virus.
//! Digivolve: Black cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: [End of Your Turn] [Once Per Turn] By placing 3 Digimon cards with the [Ver.1] trait
//!         from your trash face down as this Digimon's bottom digivolution cards, it may digivolve
//!         into a Digimon card with the [Ver.1] trait in the hand or trash.
//! Inherited: ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! Security: (none)
//!
//! Q&A references: Q4805.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_050::PLACE_GATE;
use crate::decision::prompt::catalog::ex9_050::PLACE_PICK;

use crate::decision::prompt::catalog::ex9_050::DIGIVOLVE_PICK;

static END_OF_TURN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashFacedownUnderSelf {
        accept: |d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::ex9_050::TRAIT_EXACT_1.matches(&d)
        },
        count: 3,
        prompt: &PLACE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let p = ctx.controller;

        let mut ops: Vec<Op> = Vec::new();
        // Read on the trash the cost left — the 3 cards it placed face down are gone from it
        // and every remaining index is the live one.
        let into = into_candidates(
            ctx,
            me.clone(),
            &crate::card_query::catalog::ex9_050::TRAIT_EXACT_1,
        );
        if !into.is_empty() {
            let opts: Vec<CardId> = into.iter().map(|(_, c)| c.clone()).collect();
            if let Some((src, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
                .first()
                .and_then(|&j| into.get(j).cloned())
            {
                match src {
                    IntoSrc::Hand(j) => ops.push(Op::EffectDigivolveFromHand {
                        controller: p,
                        target: me,
                        hand_index: j,
                        payment: Payment::FULL,
                        requirements: crate::effect_evolution::catalog::ex9_050::RESPECT.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }),
                    IntoSrc::Trash(k) => ops.push(Op::EffectDigivolveFromTrash {
                        controller: p,
                        target: me,
                        trash_index: k,
                        payment: Payment::PrintedCost { discount: 0 },
                        requirements: crate::effect_evolution::catalog::ex9_050::RESPECT.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }),
                }
            }
        }
        Ok(ops_or_nothing(ops))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX9-050",
    name: "ヌメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MOLLUSK,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_1,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[End of Your Turn] [Once Per Turn]",
            "【自分のターン終了時】[ターンに1回]",
            "【我方回合結束時】［每回合1次］",
            "【我方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Your Turn] [Once Per Turn] By placing 3 Digimon cards with the [Ver.1] trait from your trash face down as this Digimon's bottom digivolution cards, it may digivolve into a Digimon card with the [Ver.1] trait in the hand or trash.",
            "【自分のターン終了時】[ターンに1回]自分のトラッシュから、特徴に「Ver.1」を持つデジモンカード3枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンを手札/トラッシュの特徴に「Ver.1」を持つデジモンカードに進化できる。",
            "【我方回合結束時】［每回合1次］從我方廢卡區中，將3張擁有「Ver.1」特徵的數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝可以進化成手牌/廢卡區中擁有「Ver.1」特徵的數碼寶貝卡。",
            "【我方的回合结束时】[每回合1次]可从我方的废弃区中，将3张拥有“Ver.1”特征的数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并可以将此数码宝贝进化成手牌/废弃区中拥有“Ver.1”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::EndOfTurn,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &END_OF_TURN_STAGES,
        },
    )],
    // Inherited ＜Blocker＞.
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

/// The EX9-028/049/050/052 `[End of Your Turn][OPT]` body, parameterised by `[Ver.X]` + labels.
/// Inlined per-card (only the 6 card files are authored — no shared helper). Pays the §15-7-3
/// all-or-nothing cost of placing EXACTLY 3 [Ver.X] trash Digimon cards face down (gate on ≥3 —
/// Q4805), then optionally self-digivolves into a hand/trash [Ver.X] Digimon card (full cost).

#[derive(Clone)]
enum IntoSrc {
    Hand(usize),
    Trash(usize),
}

/// The hand + trash [Ver.X] DIGIMON cards `me` could digivolve into, on each zone's own axes.
/// Trash cost cards are excluded (they are being placed face down).
fn into_candidates(ctx: &Ctx, me: Iid, verx: &crate::TraitRef) -> Vec<(IntoSrc, CardId)> {
    let is_target =
        |d: LiveCard<'_>| d.printed_card_type() == CardType::Digimon && verx.matches(&d);
    let mut out: Vec<(IntoSrc, CardId)> = Vec::new();
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex9_050::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &is_target,
    ) {
        if let Some(c) = ctx.game.own_hand().get(i).cloned() {
            out.push((IntoSrc::Hand(i), c));
        }
    }
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex9_050::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &is_target,
    ) {
        if let Some(c) = ctx.game.trash(ctx.controller).get(i).cloned() {
            out.push((IntoSrc::Trash(i), c));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // A [Ver.1] Lv.5 Digimon whose printed line accepts a Lv.4 black host (cost 4) — the target.
    static VER1_5: CardDef = CardDef {
        number: "T-V15",
        name: "Ver1five",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::VER_1],
        ..CardDef::EMPTY
    };
    // A plain [Ver.1] Digimon used only as a trash cost card.
    static VER1_COST: CardDef = CardDef {
        number: "T-V1C",
        name: "Ver1cost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VER_1],
        ..CardDef::EMPTY
    };
    // A host that sits ON TOP of Numemon so the INHERITED ＜Blocker＞ is live.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [End of Your Turn]: place 3 [Ver.1] trash cards, then digivolve into the trash [Ver.1] Lv.5.
    // Here the into-target sits at trash index 0 (BELOW the 3 cost cards at 1,2,3) — the post-removal
    // shift is 0, exercising the index-prediction path with a below-cost target.
    #[test]
    fn places_three_then_digivolves_from_trash() {
        let reg = Registry::new(vec![&CARD, &VER1_5, &VER1_COST, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-050"]));
        // into-target at idx 0; the 3 cost cards at idx 1,2,3.
        g.players[0].trash = vec![
            "T-V15".into(),
            "T-V1C".into(),
            "T-V1C".into(),
            "T-V1C".into(),
        ];
        g.players[0].deck = vec!["T-V1C".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                // cost pick: the 3 [Ver.1] cost cards are candidate indices 1,2,3 (VER1_5 at 0 is
                // also a candidate, but we pick the three plain ones).
                DecisionKind::ChooseCards { min: 3, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![1, 2, 3]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-V15"),
            "digivolved into the below-cost trash [Ver.1] Digimon (shift 0)"
        );
        assert_eq!(
            me.facedown_digivolution().len(),
            3,
            "3 cost cards placed face down"
        );
    }

    // Q4805: only 2 [Ver.1] cards in trash → the cost is unpayable → box skipped.
    #[test]
    fn not_offered_with_only_two_ver1_in_trash() {
        let reg = Registry::new(vec![&CARD, &VER1_5, &VER1_COST]);
        let answers = [Answer::Bool(true)];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-050"]));
        g.players[0].trash = vec!["T-V1C".into(), "T-V1C".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-050".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[0].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "fewer than 3 [Ver.1] trash cards → unpayable, box skipped"
        );
    }

    // Inherited ＜Blocker＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-050", "T-HOST"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
