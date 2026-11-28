//! EX9-028 Nanimon（ナニモン） — Yellow Digimon, Lv.4, DP 3000, play cost 3, Champion, Invader/DM/Ver.4, Virus.
//! Digivolve: Yellow cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: [End of Your Turn] [Once Per Turn] By placing 3 Digimon cards with the [Ver.4] trait
//!         from your trash face down as this Digimon's bottom digivolution cards, it may digivolve
//!         into a Digimon card with the [Ver.4] trait in the hand or trash.
//! Inherited: [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! Security: (none)
//!
//! - inherited `[Your Turn]` "opponent's Security Digimon get -3000 DP" = a `SecuritySide::Opponents`
//!   `SecurityMod` (the EX9-022 idiom, §13-1-7). A face-down Security card has no instance, so a
//!   `SecurityMod` (not a `Persistent`) is the continuous Security-Digimon DP modifier.
//!
//! References: Q4782, §15-7-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_028::PLACE_GATE;
use crate::decision::prompt::catalog::ex9_028::PLACE_PICK;

use crate::decision::prompt::catalog::ex9_028::DIGIVOLVE_PICK;

static END_OF_TURN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashFacedownUnderSelf {
        accept: |d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::ex9_028::TRAIT_EXACT_1.matches(&d)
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
        // "it MAY digivolve into a [Ver.X] Digimon card in the hand OR trash" (requirement-
        // respecting, full cost), read on the trash the cost left — the 3 cards it placed face
        // down are gone from it and every remaining index is the live one.
        let into = into_candidates(
            ctx,
            me.clone(),
            &crate::card_query::catalog::ex9_028::TRAIT_EXACT_1,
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
                        requirements: crate::effect_evolution::catalog::ex9_028::RESPECT.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }),
                    IntoSrc::Trash(k) => ops.push(Op::EffectDigivolveFromTrash {
                        controller: p,
                        target: me,
                        trash_index: k,
                        payment: Payment::PrintedCost { discount: 0 },
                        requirements: crate::effect_evolution::catalog::ex9_028::RESPECT.mode(),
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
    number: "EX9-028",
    name: "ナニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        crate::TypeTrait::INVADER,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_4,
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
            "[End of Your Turn] [Once Per Turn] By placing 3 Digimon cards with the [Ver.4] trait from your trash face down as this Digimon's bottom digivolution cards, it may digivolve into a Digimon card with the [Ver.4] trait in the hand or trash.",
            "【自分のターン終了時】[ターンに1回]自分のトラッシュから、特徴に「Ver.4」を持つデジモンカード3枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンを手札/トラッシュの特徴に「Ver.4」を持つデジモンカードに進化できる。",
            "【我方回合結束時】［每回合1次］從我方廢卡區中，將3張擁有「Ver.4」特徵的數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝可以進化成手牌/廢卡區中擁有「Ver.4」特徵的數碼寶貝卡。",
            "【我方的回合结束时】[每回合1次]可从我方的废弃区中，将3张拥有“Ver.4”特征的数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并可以将此数码宝贝进化成手牌/废弃区中拥有“Ver.4”特征的数码宝贝卡牌。",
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
    // [Inherited] [Your Turn] the opponent's Security Digimon get -3000 DP.
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

/// Where a digivolve into-card sits.
#[derive(Clone)]
enum IntoSrc {
    Hand(usize),
    Trash(usize),
}

/// Hand + trash [Ver.X] DIGIMON cards `me` can digivolve into. Each zone asks on the axes its own
/// op declares.
fn into_candidates(ctx: &Ctx, me: Iid, verx: &crate::TraitRef) -> Vec<(IntoSrc, CardId)> {
    let accept = |d: LiveCard<'_>| d.printed_card_type() == CardType::Digimon && verx.matches(&d);
    let mut out: Vec<(IntoSrc, CardId)> = Vec::new();
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex9_028::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &accept,
    ) {
        if let Some(c) = ctx.game.own_hand().get(i) {
            out.push((IntoSrc::Hand(i), c.clone()));
        }
    }
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex9_028::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &accept,
    ) {
        if let Some(c) = ctx.game.trash(ctx.controller).get(i) {
            out.push((IntoSrc::Trash(i), c.clone()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // A [Ver.4] Lv.5 Digimon whose printed line accepts a Lv.4 yellow host (cost 4) — the digivolve
    // target.
    static VER4_5: CardDef = CardDef {
        number: "T-V45",
        name: "Ver4five",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::INVADER, crate::TypeTrait::VER_4],
        ..CardDef::EMPTY
    };
    // A plain [Ver.4] Digimon used only as a trash cost card (no digivolve line accepts a Lv.4 host).
    static VER4_COST: CardDef = CardDef {
        number: "T-V4C",
        name: "Ver4cost",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VER_4],
        ..CardDef::EMPTY
    };
    static SEC5000: CardDef = CardDef {
        number: "T-S5",
        name: "Sec5000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [End of Your Turn]: place 3 [Ver.4] trash cards face down, then digivolve into the trash
    // [Ver.4] Lv.5 Digimon (its line accepts the Lv.4 yellow host). Driven via Action::Pass.
    #[test]
    fn places_three_then_digivolves_from_trash() {
        let reg = Registry::new(vec![&CARD, &VER4_5, &VER4_COST, &SEC5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-028"]));
        // trash: 3 cost [Ver.4] Digimon (idx 0,1,2) + the into-target VER4_5 (idx 3).
        g.players[0].trash = vec![
            "T-V4C".into(),
            "T-V4C".into(),
            "T-V4C".into(),
            "T-V45".into(),
        ];
        g.players[0].deck = vec!["T-V4C".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                // The 3-card cost pick (min==3) → indices 0,1,2; the into-card pick → index 0.
                DecisionKind::ChooseCards { min: 3, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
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
            Some("T-V45"),
            "digivolved into the trash [Ver.4] Digimon"
        );
        assert_eq!(
            me.facedown_digivolution().len(),
            3,
            "3 cost cards placed face down"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-V45"),
            "the target left the trash"
        );
    }

    // Q4782: only 2 [Ver.4] cards in trash → the cost can't be paid → the box does not fire (no gate).
    #[test]
    fn not_offered_with_only_two_ver4_in_trash() {
        let reg = Registry::new(vec![&CARD, &VER4_5, &VER4_COST]);
        let answers = [Answer::Bool(true)];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-028"]));
        g.players[0].trash = vec!["T-V4C".into(), "T-V4C".into()]; // only 2
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-028".into()),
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
            "fewer than 3 [Ver.4] trash cards → the cost is unpayable, box skipped"
        );
    }
}
