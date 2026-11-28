//! EX9-052 Raremon（レアモン） — Black Digimon, Lv.4, DP 3000, play cost 3, Champion, Undead/DM/Ver.5, Virus.
//!   (Rule) Trait: Has [Cyborg] Type → "Cyborg" added to `traits`.
//! Digivolve: Black cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: [End of Your Turn] [Once Per Turn] By placing 3 Digimon cards with the [Ver.5] trait
//!         from your trash face down as this Digimon's bottom digivolution cards, it may digivolve
//!         into a Digimon card with the [Ver.5] trait in the hand or trash.
//!         (Rule) Trait: Has [Cyborg] Type.
//! Inherited: [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! Security: (none)
//!
//! - "(Rule) Trait: Has [Cyborg] Type" ⇒ "Cyborg" is part of this card's effective traits (a
//!   printed trait line, not an effect).
//!
//! References: Q4806, §15-7-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_052::PLACE_GATE;
use crate::decision::prompt::catalog::ex9_052::PLACE_PICK;

use crate::decision::prompt::catalog::ex9_052::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex9_052::DIGIVOLVE_PICK;

static END_OF_TURN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashFacedownUnderSelf {
        accept: |d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::ex9_052::TRAIT_EXACT_1.matches(&d)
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
            &crate::card_query::catalog::ex9_052::TRAIT_EXACT_1,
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
                        requirements: crate::effect_evolution::catalog::ex9_052::RESPECT.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }),
                    IntoSrc::Trash(k) => ops.push(Op::EffectDigivolveFromTrash {
                        controller: p,
                        target: me,
                        trash_index: k,
                        payment: Payment::PrintedCost { discount: 0 },
                        requirements: crate::effect_evolution::catalog::ex9_052::RESPECT.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }),
                }
            }
        }
        Ok(ops_or_nothing(ops))
    }),
});

/// Inherited `[On Deletion]`: ＜De-Digivolve 1＞ 1 of your opponent's Digimon (mandatory pick).
fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-052",
    name: "レアモン",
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
    // "(Rule) Trait: Has [Cyborg] Type" → Cyborg is a printed trait.
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    rule_traits: &["サイボーグ型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【消滅時】相手のデジモン1体を≪退化1≫。",
                "【消滅時】將對方1隻數碼寶貝《退化1》。",
                "【消灭时】将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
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
                "[End of Your Turn] [Once Per Turn] By placing 3 Digimon cards with the [Ver.5] trait from your trash face down as this Digimon's bottom digivolution cards, it may digivolve into a Digimon card with the [Ver.5] trait in the hand or trash.",
                "【自分のターン終了時】[ターンに1回]自分のトラッシュから、特徴に「Ver.5」を持つデジモンカード3枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンを手札/トラッシュの特徴に「Ver.5」を持つデジモンカードに進化できる。",
                "【我方回合結束時】［每回合1次］從我方廢卡區中，將3張擁有「Ver.5」特徵的數碼寶貝卡背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝可以進化成手牌/廢卡區中擁有「Ver.5」特徵的數碼寶貝卡。",
                "【我方的回合结束时】[每回合1次]可从我方的废弃区中，将3张拥有“Ver.5”特征的数码宝贝卡牌正面朝下置于此数码宝贝的进化源最下方，并可以将此数码宝贝进化成手牌/废弃区中拥有“Ver.5”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_TURN_STAGES,
            },
        ),
        // Inherited [On Deletion] ＜De-Digivolve 1＞ 1 opponent Digimon.
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

/// The EX9-028/049/050/052 `[End of Your Turn][OPT]` body, parameterised by `[Ver.X]` + labels.
/// Inlined per-card (only the 6 card files are authored — no shared helper). Pays the §15-7-3
/// all-or-nothing cost of placing EXACTLY 3 [Ver.X] trash Digimon cards face down (gate on ≥3 —
/// Q4806), then optionally self-digivolves into a hand/trash [Ver.X] Digimon card (full cost).

#[derive(Clone)]
enum IntoSrc {
    Hand(usize),
    Trash(usize),
}

/// Hand + trash [Ver.X] DIGIMON cards `me` can digivolve into. Trash cost cards are excluded
/// (they are being placed face down).
fn into_candidates(ctx: &Ctx, me: Iid, verx: &crate::TraitRef) -> Vec<(IntoSrc, CardId)> {
    let is_verx = |d: LiveCard<'_>| d.printed_card_type() == CardType::Digimon && verx.matches(&d);
    let mut out: Vec<(IntoSrc, CardId)> = Vec::new();
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex9_052::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &is_verx,
    ) {
        if let Some(c) = ctx.game.own_hand().get(i) {
            out.push((IntoSrc::Hand(i), c.clone()));
        }
    }
    for i in ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::ex9_052::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &is_verx,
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

    // A [Ver.5] Lv.5 Digimon whose printed line accepts a Lv.4 black host (cost 4) — the target.
    static VER5_5: CardDef = CardDef {
        number: "T-V55",
        name: "Ver5five",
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
        traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::VER_5],
        ..CardDef::EMPTY
    };
    // A plain [Ver.5] Digimon used only as a trash cost card.
    static VER5_COST: CardDef = CardDef {
        number: "T-V5C",
        name: "Ver5cost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VER_5],
        ..CardDef::EMPTY
    };
    // An opponent Digimon (with a digivolution card so ＜De-Digivolve 1＞ has something to trash).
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

    // [End of Your Turn]: place 3 [Ver.5] trash cards, then digivolve into the trash [Ver.5] Lv.5.
    #[test]
    fn places_three_then_digivolves_from_trash() {
        let reg = Registry::new(vec![&CARD, &VER5_5, &VER5_COST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-052"]));
        g.players[0].trash = vec![
            "T-V5C".into(),
            "T-V5C".into(),
            "T-V5C".into(),
            "T-V55".into(),
        ];
        g.players[0].deck = vec!["T-V5C".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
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
            Some("T-V55"),
            "digivolved into the trash [Ver.5] Digimon"
        );
        assert_eq!(
            me.facedown_digivolution().len(),
            3,
            "3 cost cards placed face down"
        );
    }

    // Q4806: only 2 [Ver.5] cards in trash → the cost is unpayable → box skipped.
    #[test]
    fn not_offered_with_only_two_ver5_in_trash() {
        let reg = Registry::new(vec![&CARD, &VER5_5, &VER5_COST]);
        let answers = [Answer::Bool(true)];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-052"]));
        g.players[0].trash = vec!["T-V5C".into(), "T-V5C".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-052".into()),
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
            "fewer than 3 [Ver.5] trash cards → unpayable, box skipped"
        );
    }

    // effect[1] inherited `[On Deletion]` end-to-end: the carrier attacks into a bigger Digimon and
    // dies, and the buried Raremon ＜De-Digivolve 1＞s a bystander (not the one it battled).
    #[test]
    fn inherited_on_deletion_de_digivolves_end_to_end() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-052", "T-OPP"])); // 4000, Raremon buried
        let mut killer = inst(10, &["T-OPP"]);
        killer.suspended = true; // §11-2: only a suspended Digimon may be attacked
        killer.buffs_mut().push(Buff::rule(
            BuffKind::Dp(4000), // 8000 — the 4000 carrier loses and is deleted
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(killer);
        g.players[1].battle.push(inst(11, &["T-UNDER", "T-OPP"])); // the ＜De-Digivolve＞ bystander
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier lost the battle — that deletion is the trigger"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-UNDER".to_string()]),
            "＜De-Digivolve 1＞ peeled the bystander's top card"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-OPP"));
    }

    // Inherited [On Deletion]: ＜De-Digivolve 1＞ trashes the top digivolution card of a chosen
    // opponent Digimon.
    #[test]
    fn inherited_on_deletion_de_digivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let answers = [Answer::Iids(vec![10])];
        let mut g = Game::new();
        g.turn = 1; // opponent's turn is irrelevant; [On Deletion] fires on the carrier's death
        g.players[0].battle.push(inst(1, &["EX9-052", "T-OPP"])); // carrier below a host top
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-OPP"])); // 1 digivolution card to trash
        // The handler ignores the event (it just picks an opponent Digimon), so a placeholder
        // `Event::TurnEnded` drives the pure box; only `When::OnDeletion` matters for the box.
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-052".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        match inherited_on_deletion(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::DeDigivolve {
                        iid: expected_instance_0,
                        max: 1
                    } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                "＜De-Digivolve 1＞ on the chosen opponent Digimon"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }
}
