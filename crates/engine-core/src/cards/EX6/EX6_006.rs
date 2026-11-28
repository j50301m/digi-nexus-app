//! EX6-006 Gate of Deadly Sins（大罪の門） — Digi-Egg / Purple.
//! Digivolve: (none — a Digi-Egg has no printed digivolve line).
//! [Effect]
//!   [Breeding] [Start of Your Main Phase] Place the top card of your Digi-Egg deck as this Digimon's
//!     bottom digivolution card, and delete all of your Digimon. If this effect deleted, place 1 [Seven
//!     Great Demon Lords] trait card from your trash as this Digimon's bottom digivolution card.
//!   [Breeding] [End of Opponent's Turn] By deleting this Digimon with 7 or more digivolution cards with
//!     different names, you may play 1 [Ogudomon] from your trash without paying the cost.
//! [Inherited]
//!   [Breeding] [Your Turn] [Once Per Turn] When a [Seven Great Demon Lords] trait Digimon card would be
//!     played, you may reduce the play cost by 3. If this Digimon has 5 or more digivolution cards with
//!     different names, you may reduce the play cost by 4 instead.
//! [Security] (none)
//! Q&A: Q3694 — you must delete all of your Digimon for the [Start of Your Main Phase] effect EVEN with 0
//!   cards in the Digi-Egg deck (the egg-place no-ops, the delete still happens). Q3695 — [Leviamon] and
//!   [Leviamon (X Antibody)] ARE "cards with different names" (an X-Antibody in the name is part of it).
//!   Q3696 — [Gate of Deadly Sins] itself in the digivolution cards counts toward "5 or more … different
//!   names". Q3697 — multiple copies of this card's inherited effect OVERLAP (each fires). Q3698 — the
//!   inherited cost cut is OPTIONAL (you may decline). Q3699 — it also fires when a [SGDL] Digimon is
//!   played BY AN EFFECT (not only from hand). Q3700 — you may still reduce by 3 even with 5+ different
//!   names (i.e. −3 and −4 are two choices, not one forced −4).

use crate::card_query::catalog::ex6_006 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_006::COST_CUT_GATE;
use crate::decision::prompt::catalog::ex6_006::OGUDOMON_PICK;
use crate::decision::prompt::catalog::ex6_006::PLAY_OGUDOMON_GATE;
use crate::decision::prompt::catalog::ex6_006::REFILL_PICK;

/// The [Seven Great Demon Lords] trait predicate — the shared distinct-name / cost-cut gate reads it.
fn is_sgdl(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex6_006::TRAIT_EXACT_1.matches(&d)
}

/// `{Breeding}[Start of Your Main Phase]`: place the egg-deck top under self, delete all your Digimon,
/// then (if any were deleted) place 1 [SGDL] from trash under self.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::RevealEggDeckTopUnderHost { host: me.clone() }],
        move |ctx, _applied| {
            let deletes: Vec<Op> = Simultaneous::Delete {
                targets: ctx.all_digimons(Filter::your_digimon()),
            }
            .into_ops();
            if deletes.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::then_sequence(deletes, move |ctx, applied| {
                if applied.deleted_count() == 0 {
                    return Ok(Outcome::Nothing);
                }
                refill_sgdl_from_trash(ctx, me)
            }))
        },
    ))
}

/// Step 2 of `start_of_main`: place 1 [SGDL] card from the trash (as it now stands) as `me`'s bottom
/// digivolution card. Mandatory ("place 1", no "may"): forced when exactly one [SGDL] trash card
/// exists; nothing when none does.
fn refill_sgdl_from_trash(ctx: &Ctx, me: Iid) -> RunResult {
    let sgdl_trash: Vec<usize> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_sgdl))
        .map(|(i, _)| i)
        .collect();
    if sgdl_trash.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = sgdl_trash
        .iter()
        .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
        .collect();
    let Some(&chosen) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &REFILL_PICK)?
        .first()
        .and_then(|&j| sgdl_trash.get(j))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Choose,
        player: ctx.controller,
        host: me,
        indices: vec![chosen],
        below_top: false,
    }]))
}

/// `{Breeding}[End of Opponent's Turn]`: §15-7 "by deleting this Digimon with 7+ distinct-named
/// digivolution cards, you may play 1 [Ogudomon] from trash free".
static END_OF_OPPONENT_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid.clone().is_some_and(|me| {
            crate::cards::common::distinct_named_dv_count(ctx.game, ctx.registry, me, |_| true) >= 7
        })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_OGUDOMON_GATE),
        payment: CostPlan::One(CostPart::TrashBreeding {
            host: CostPlacementHost::This,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let cands: Vec<usize> = ctx
                .game
                .trash(ctx.controller)
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    ctx.registry
                        .get(c)
                        .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
                })
                .map(|(i, _)| i)
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
                .collect();
            let Some(index) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &OGUDOMON_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j))
                .copied()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Trash,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

// Q3698: each inherited copy may be activated independently.
fn inherited_cost_cut(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller
        || !own_play_matches(ctx, None, |d| {
            d.printed_card_type() == CardType::Digimon && is_sgdl(d)
        })
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q3698: optional — a labeled yes/no gate (declining leaves the play at full cost).
    ctx.activate_selection(&COST_CUT_GATE, |ctx| {
        // Q3696 / Q3700: Gate counts; five names permit either reduction.
        let n = if distinct_named_dv_count(ctx.game, ctx.registry, me, |_| true) >= 5 {
            use crate::decision::prompt::catalog::ex6_006::FOUR;
            use crate::decision::prompt::catalog::ex6_006::PICK;
            use crate::decision::prompt::catalog::ex6_006::THREE;
            if ctx.pick_mode_prompt(&[&THREE, &FOUR], &PICK)? == 0 {
                3
            } else {
                4
            }
        } else {
            3
        };
        Ok(Outcome::replace(Replace::ReducePlayCost(n)))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-006",
    name: "大罪の門",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Breeding] [Start of Your Main Phase]",
                "{育成}【自分のメインフェイズ開始時】",
                "［育成］【我方主要階段開始時】",
                "[养成]【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Breeding] [Start of Your Main Phase] Place the top card of your Digi-Egg deck as this Digimon's bottom digivolution card, and delete all of your Digimon. If this effect deleted, place 1 [Seven Great Demon Lords] trait card from your trash as this Digimon's bottom digivolution card.",
                "{育成}【自分のメインフェイズ開始時】自分のデジタマデッキの上から1枚をこのデジモンの進化元の下に置き、自分のデジモン全てを消滅させる。この効果で消滅したなら、自分のトラッシュから、特徴に「七大魔王」を持つカード1枚をこのデジモンの進化元の下に置く。",
                "［育成］【我方主要階段開始時】從我方數碼蛋卡組上面將1張卡片放置在此數碼寶貝的進化元下面，消滅我方全數數碼寶貝。若以此效果消滅，從我方廢卡區中，將1張擁有「七大魔王」特徵的卡片放置在此數碼寶貝的進化元下面。",
                "[养成]【我方的主要阶段开始时】将我方数码蛋卡组最上方的1张卡牌置于此数码宝贝的进化源最下方，并消灭我方所有的数码宝贝。若通过此效果完成了消灭，则从我方的废弃区中，将1张拥有“七大魔王”特征的卡牌置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Breeding] [End of Opponent’s Turn]",
                "{育成}【相手のターン終了時】",
                "［育成］【對方回合結束時】",
                "[养成]【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[Breeding] [End of Opponent’s Turn] By deleting this Digimon with 7 or more digivolution cards with different names, you may play 1 [Ogudomon] from your trash without paying the cost.",
                "{育成}【相手のターン終了時】進化元に名称の異なるカードが7枚以上あるこのデジモンを消滅させることで、自分のトラッシュから、「オグドモン」1枚をコストを支払わずに登場できる。",
                "［育成］【對方回合結束時】消滅進化元中名稱不同的卡片有7張以上的此數碼寶貝，從我方廢卡區中，1張「奧古杜獸」不需耗費消耗值即可登場。",
                "[养成]【对方的回合结束时】可消灭进化源中存在7张或更多名称不同的卡牌的此数码宝贝，并可以从我方的废弃区中，不支付费用登场1张“奥古杜兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Breeding] [Your Turn] [Once Per Turn]",
                "{育成}【自分のターン】[ターンに1回]",
                "［育成］【我方回合】［每回合1次］",
                "[养成]【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Breeding] [Your Turn] [Once Per Turn] When a [Seven Great Demon Lords] trait Digimon card would be played, you may reduce the play cost by 3. If this Digimon has 5 or more digivolution cards with different names, you may reduce the play cost by 4 instead.",
                "{育成}【自分のターン】[ターンに1回]特徴に「七大魔王」を持つデジモンカードが登場するとき、支払う登場コスト-3できる。このデジモンの進化元に名称の異なるカードが5枚以上あるなら、代わりに支払う登場コスト-4できる。",
                "［育成］【我方回合】［每回合1次］擁有「七大魔王」特徵的數碼寶貝卡登場時，可以耗費登場消耗值-3。若此數碼寶貝的進化元中名稱不同的卡片有5張以上，則替換成可以耗費登場消耗值-4。",
                "[养成]【我方的回合】[每回合1次]当拥有“七大魔王”特征的数码宝贝卡牌将要登场时，可以使需支付的登场费用-3。若此数码宝贝的进化源中存在5张或更多名称不同的卡牌，则可以改为使需支付的登场费用-4。",
            ),
        },
    ],
    effects: &[
        // Printed `[Effect]` boxes: live only off the breeding stack's TOP card (§4-3-3).
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::BreedingTop,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::BreedingTop,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_OPPONENT_TURN_STAGES,
            },
        ),
        Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Breeding,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_cost_cut(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [SGDL] Digimon (for the cost-cut play pool + a distinct dv-card name).
    static LEVIAMON: CardDef = CardDef {
        number: "T-LEVI",
        name: "リヴァイアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[
            crate::TypeTrait::DEMON_LORD,
            crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        ],
        ..CardDef::EMPTY
    };
    static LILITHMON: CardDef = CardDef {
        number: "T-LILI",
        name: "リリスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::DEMON_LORD,
            crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        ],
        ..CardDef::EMPTY
    };
    // An [Ogudomon] to free-play from trash.
    static OGUDOMON: CardDef = CardDef {
        number: "T-OGU",
        name: "オグドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(16),
        traits: &[
            crate::TypeTrait::DEMON_LORD,
            crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        ],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // 7 distinctly-named dummy Digimon (for the "N digivolution cards with different names" gates).
    macro_rules! dummy {
        ($id:ident, $num:literal, $name:literal) => {
            static $id: CardDef = CardDef {
                number: $num,
                name: $name,
                card_type: CardType::Digimon,
                colors: &[Color::Purple],
                level: CardNumber::new(3),
                dp: CardNumber::new(3000),
                play_cost: CardNumber::new(3),
                ..CardDef::EMPTY
            };
        };
    }
    dummy!(D_A, "D-A", "DummyA");
    dummy!(D_B, "D-B", "DummyB");
    dummy!(D_C, "D-C", "DummyC");
    dummy!(D_D, "D-D", "DummyD");
    dummy!(D_E, "D-E", "DummyE");
    dummy!(D_F, "D-F", "DummyF");
    dummy!(D_G, "D-G", "DummyG");

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: place the egg-deck top as a bottom dv card, delete all your Digimon,
    // then (since a Digimon was deleted) place 1 [SGDL] from trash as a bottom dv card.
    #[test]
    fn start_of_main_places_egg_deletes_all_then_refills_from_trash() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON, &LILITHMON, &PLAIN]);
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.next_iid = 30;
        // The Gate egg in breeding + two of your battle Digimon to delete; egg-deck top proves placement.
        g2.players[0].breeding.push(inst(1, &["EX6-006"]));
        g2.players[0].battle.push(inst(2, &["T-PLAIN"]));
        g2.players[0].battle.push(inst(3, &["T-LEVI"]));
        g2.players[0].egg_deck = vec!["T-PLAIN".into()];
        g2.players[0].trash = vec!["T-PLAIN".into(), "T-LILI".into()];
        let answers = [Answer::Indices(vec![0])]; // pick the [SGDL] Lilithmon (index 0 in the SGDL subset)
        let ctx = Ctx::test_new(
            &g2,
            &reg,
            Some(1),
            Some("EX6-006".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = start_of_main(&ctx).expect("no pause")
        else {
            panic!("expected the two-step start-of-main effect");
        };
        assert!(
            matches!(&(ops.first()), Some(crate::OpData::RevealEggDeckTopUnderHost {
                    host: expected_instance_0
                }) if expected_instance_0.eq(&ctx.game.test_reference(1))),
            "the egg-deck top is placed as the bottom digivolution card"
        );
        let egg_applied = crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]);
        let crate::OutcomeData::ThenSequence {
            ops: delete_ops,
            then: refill,
        } = then(&ctx, &egg_applied).expect("no pause")
        else {
            panic!("the fresh post-egg board must delete both Digimon");
        };
        assert!(matches!(delete_ops.as_slice(),
            [crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets })] if targets == &[ctx.game.test_reference(2), ctx.game.test_reference(3)]
        ));
        // Step 2 over the post-delete board: both deletes took, the trash now also holds the two
        // deleted cards ⇒ the [SGDL] refill is placed (this effect deleted).
        let mut post = g2.clone();
        post.players[0].battle.clear();
        post.players[0].trash.push("T-PLAIN".into());
        post.players[0].trash.push("T-LEVI".into());
        let ctx2 = Ctx::test_new(
            &post,
            &reg,
            Some(1),
            Some("EX6-006".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &answers,
            0,
        );
        let applied = crate::AppliedData::test_from_reports(vec![
            crate::OpReportData::Took,
            crate::OpReportData::Deleted(ctx2.game.test_reference(2)),
            crate::OpReportData::Deleted(ctx2.game.test_reference(3)),
        ]);
        match refill(&ctx2, &applied).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(&(ops.as_slice()), [crate::OpData::PlaceTrashCardsUnder {
                        host: expected_instance_0,
                        below_top: false,
                        ..
                    }] if expected_instance_0.eq(&ctx2.game.test_reference(1))),
                "a [SGDL] card is placed from the trash (this effect deleted), got {ops:?}"
            ),
            _ => panic!("expected the [SGDL] refill"),
        }
    }

    // REVERT-PROOF: with NO battle Digimon to delete, the refill-from-trash does NOT fire ("if this
    // effect deleted"), even though a [SGDL] sits in the trash.
    #[test]
    fn no_refill_when_nothing_deleted() {
        let reg = Registry::new(vec![&CARD, &LILITHMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].breeding.push(inst(1, &["EX6-006"]));
        // No battle Digimon at all.
        g.players[0].trash = vec!["T-LILI".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-006".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &[],
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = start_of_main(&ctx).expect("no pause")
        else {
            panic!("expected the two-step start-of-main effect (egg place only in step 1)");
        };
        assert!(
            matches!(&(ops.as_slice()), [crate::OpData::RevealEggDeckTopUnderHost {
                host: expected_instance_0
            }] if expected_instance_0.eq(&ctx.game.test_reference(1)))
        );
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "the fresh post-egg board has no Digimon to delete or refill from trash"
        );
    }

    // The just-deleted Digimon and its sources must be available for the refill.
    #[test]
    fn just_deleted_sgdl_is_a_refill_candidate() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON, &LILITHMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent passes ⇒ p0's Main opens
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].breeding.push(inst(1, &["EX6-006"]));
        // Leviamon over a Lilithmon digivolution card — both [SGDL]; the trash has NO [SGDL] yet.
        g.players[0].battle.push(inst(3, &["T-LILI", "T-LEVI"]));
        g.players[0].egg_deck = vec!["T-PLAIN".into()];
        g.players[0].trash = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[0].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].security = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut refill_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    refill_options = Some(options.clone());
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let opts = refill_options.expect("the [SGDL] refill pick was asked");
        assert_eq!(
            opts,
            vec!["T-LILI".to_string(), "T-LEVI".to_string()],
            "the just-deleted stack's two [SGDL] cards are the (only) candidates"
        );
        let c = e.committed();
        let egg = c.players[0]
            .breeding
            .first()
            .expect("the Gate is still hatching");
        assert_eq!(
            egg.stack_bottom().map(String::as_str),
            Some("T-LILI"),
            "the just-trashed [SGDL] card went under the Gate"
        );
        assert!(c.players[0].battle.is_empty(), "the Leviamon was deleted");
    }

    // §B-1a: your only Digimon has ＜Evade＞ and you evade — nothing was REALLY deleted, so
    // "if this effect deleted" is NOT met and no [SGDL] refill is asked, even though a [SGDL] sits
    // in the trash — full engine.
    #[test]
    fn evaded_deletion_means_no_refill() {
        static EVADER: CardDef = CardDef {
            number: "T-EVA",
            name: "Evademon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Evade],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EVADER, &LILITHMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].breeding.push(inst(1, &["EX6-006"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].egg_deck = vec!["T-PLAIN".into()];
        g.players[0].trash = vec!["T-LILI".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[0].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].security = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut asked_refill = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    asked_refill = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // The ＜Evade＞ yes/no (and any reaction menu): evade.
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let evader = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the evader survived");
        assert!(evader.suspended, "…by suspending (＜Evade＞)");
        assert!(!asked_refill, "nothing was deleted ⇒ no [SGDL] refill pick");
        assert_eq!(
            c.players[0].trash,
            vec!["T-LILI".to_string()],
            "the [SGDL] stayed in the trash"
        );
        assert_eq!(
            c.players[0].breeding.first().map(|i| i.stack().len()),
            Some(2),
            "only the egg-deck top went under the Gate"
        );
    }

    // [End of Opponent's Turn]: with 7 DISTINCT-named digivolution cards, deleting self plays [Ogudomon]
    // from the trash for free.
    #[test]
    fn end_of_opponent_turn_deletes_self_plays_ogudomon() {
        let reg = Registry::new(vec![
            &CARD, &OGUDOMON, &D_A, &D_B, &D_C, &D_D, &D_E, &D_F, &D_G,
        ]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p0 is the non-turn Gate controller)
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 30;
        // A Gate egg with 7 DISTINCT-named digivolution cards under its own top (8 stacked = 7 dv + top).
        g.players[0].breeding.push(inst(
            1,
            &["D-A", "D-B", "D-C", "D-D", "D-E", "D-F", "D-G", "EX6-006"],
        ));
        g.players[0].trash = vec!["T-OGU".into()];
        // Drive the pure handler directly (the End-of-Opponent-Turn trigger path is exercised by the
        // engine tests; here we assert the card's decision + ops precisely).
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-006".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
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
                        [crate::OpData::TrashBreedingDigimon { iid: 1 }]
                    ),
                    "the cost is deleting this breeding Digimon, alone in its batch"
                );
                let applied =
                    crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]);
                match then(&ctx, &applied).expect("no pause") {
                    crate::OutcomeData::Sequence(ops) => assert!(
                        ops.iter().any(|o| matches!(
                            o,
                            crate::OpData::PlayCardFromZone {
                                payment: Payment::WithoutPaying,
                                ..
                            }
                        )),
                        "[Ogudomon] is played from the trash for free, got {ops:?}"
                    ),
                    other => panic!("expected the free play, got {other:?}"),
                }
            }
            other => panic!("expected the paid delete-self → play-Ogudomon, got {other:?}"),
        }
    }

    // §15-7-5: an empty trash does not hide the gate — the cost is payable, so the offer stands, and
    // paying it simply plays nothing.
    #[test]
    fn the_gate_is_offered_with_no_ogudomon_in_trash() {
        let reg = Registry::new(vec![
            &CARD, &OGUDOMON, &D_A, &D_B, &D_C, &D_D, &D_E, &D_F, &D_G,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        g.players[0].breeding.push(inst(
            1,
            &["D-A", "D-B", "D-C", "D-D", "D-E", "D-F", "D-G", "EX6-006"],
        ));
        // No [Ogudomon] anywhere in the trash.
        let no_answers: [Answer; 0] = [];
        let unanswered = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-006".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &no_answers,
            0,
        ))
        .test_activation();
        assert!(
            CARD.effects[1].test_run(&unanswered).is_err(),
            "the gate is still asked with nothing to play"
        );
        let yes = [Answer::Optional(Some(Box::new(Answer::Bool(true))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-006".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &yes,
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
                        [crate::OpData::TrashBreedingDigimon { iid: 1 }]
                    ),
                    "the cost is still paid"
                );
                let applied =
                    crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]);
                assert!(
                    matches!(
                        then(&ctx, &applied).expect("no pause"),
                        crate::OutcomeData::Nothing
                    ),
                    "…and buys nothing"
                );
            }
            other => panic!("expected the paid cost with an empty benefit, got {other:?}"),
        }
    }

    // REVERT-PROOF: with only 6 DISTINCT-named digivolution cards, the [End of Opponent's Turn] effect
    // does NOT fire (7+ different names required).
    #[test]
    fn no_ogudomon_below_seven_distinct() {
        let reg = Registry::new(vec![&CARD, &OGUDOMON, &D_A, &D_B, &D_C, &D_D, &D_E, &D_F]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.next_iid = 30;
        // 6 distinctly-named digivolution cards + the Gate top = only 6 distinct names (< 7).
        g.players[0].breeding.push(inst(
            1,
            &["D-A", "D-B", "D-C", "D-D", "D-E", "D-F", "EX6-006"],
        ));
        g.players[0].trash = vec!["T-OGU".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-006".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "6 distinct names (< 7) → the [End of Opponent's Turn] effect does not fire"
        );
    }

    #[test]
    fn inherited_cost_cut_by_three_only_in_breeding() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON, &PLAIN]);
        for breeding in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 3;
            g.next_iid = 30;
            if breeding {
                g.players[0].breeding.push(inst(1, &["EX6-006", "T-PLAIN"]));
            } else {
                g.players[0].battle.push(inst(1, &["EX6-006", "T-PLAIN"]));
            }
            g.players[0].hand = vec!["T-LEVI".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                if breeding {
                    StepResult::AwaitDecision
                } else {
                    StepResult::Idle
                }
            );
            if breeding {
                assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
            }
            assert_eq!(
                crate::memory_from(e.committed(), 0),
                if breeding { -7 } else { -10 }
            );
        }
    }

    #[test]
    fn five_distinct_names_allow_either_reduction_after_restore() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON, &PLAIN, &D_A, &D_B, &D_C, &D_D]);
        for choice in [0, 1] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 3;
            g.next_iid = 30;
            g.players[0]
                .breeding
                .push(inst(1, &["D-A", "D-B", "D-C", "D-D", "EX6-006", "T-PLAIN"]));
            g.players[0].hand = vec!["T-LEVI".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );

            e = Engine::restore(
                serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap(),
                &reg,
            );
            assert_eq!(e.answer_choice(Answer::Number(choice)), StepResult::Idle);
            assert_eq!(
                crate::memory_from(e.committed(), 0),
                if choice == 0 { -7 } else { -6 }
            );
        }
    }

    // effect[0] END-TO-END: the `{Breeding}[Start of Your Main Phase]` box, reached the way the game
    // reaches it — the opponent passes, the turn hands over, and p0's Main phase opens with the Gate
    // sitting in the breeding area. The direct-`Ctx` tests above never prove the breeding responder
    // sweep finds this box at all.
    #[test]
    fn start_of_main_fires_when_the_turn_opens() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON, &LILITHMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — passing hands over to p0 and opens their Main
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // §16-16: the memory sits on the TURN player's (p1's) side
        g.next_iid = 30;
        g.players[0].breeding.push(inst(1, &["EX6-006"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        g.players[0].battle.push(inst(3, &["T-LEVI"]));
        g.players[0].egg_deck = vec!["T-PLAIN".into()];
        g.players[0].trash = vec!["T-LILI".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[0].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].security = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Indices(vec![0])], // the mandatory [SGDL] trash pick (Lilithmon)
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "every one of your battle Digimon was deleted"
        );
        let egg = c.players[0]
            .breeding
            .first()
            .expect("the Gate is still hatching");
        assert_eq!(
            egg.stack(),
            vec![
                "T-LILI".to_string(),  // the [SGDL] trash refill (placed at the bottom LAST)
                "T-PLAIN".to_string(), // the Digi-Egg deck top
                "EX6-006".to_string(),
            ],
            "egg-deck top then the [SGDL] refill both went UNDER the Gate"
        );
        assert!(
            c.players[0].egg_deck.is_empty(),
            "the Digi-Egg deck top was consumed"
        );
    }

    // effect[1] END-TO-END: the `{Breeding}[End of Opponent's Turn]` box fires off the real turn-end
    // emit (`emit_non_turn_player_trigger`) when the opponent passes — deleting the 7-distinct-name
    // Gate to free-play [Ogudomon] out of the trash.
    #[test]
    fn end_of_opponent_turn_fires_on_the_real_turn_end() {
        let reg = Registry::new(vec![
            &CARD, &OGUDOMON, &PLAIN, &D_A, &D_B, &D_C, &D_D, &D_E, &D_F, &D_G,
        ]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; p0 is the reacting non-turn player
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -3; // §16-16: the memory sits on the TURN player's (p1's) side
        g.next_iid = 30;
        g.players[0].breeding.push(inst(
            1,
            &["D-A", "D-B", "D-C", "D-D", "D-E", "D-F", "D-G", "EX6-006"],
        ));
        g.players[0].trash = vec!["T-OGU".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[0].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        g.players[1].security = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Bool(true),
                Answer::Bool(true),
                Answer::Indices(vec![0]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].breeding.is_empty(),
            "the Gate paid its own deletion as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OGU")),
            "[Ogudomon] was played from the trash"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OGU".to_string()),
            "…and left the trash"
        );
    }

    #[test]
    fn equal_numbered_breeding_sources_keep_their_effect_box_in_the_menu() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0]
            .breeding
            .push(inst(1, &["EX6-006", "EX6-006", "EX6-006"]));
        g.players[0].hand = vec!["T-LEVI".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseReaction { options } = e.decision().unwrap().kind.selection_kind()
        else {
            panic!("expected two independently usable inherited effects");
        };
        assert_eq!(options.len(), 2);
        assert_ne!(options[0].copy_position, options[1].copy_position);
        for option in options {
            assert_eq!(option.inherited_from.as_deref(), Some("EX6-006"));
        }
    }

    #[test]
    fn equal_numbered_breeding_sources_keep_their_effect_box_in_the_log() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0]
            .breeding
            .push(inst(1, &["EX6-006", "EX6-006", "EX6-006"]));
        g.players[0].hand = vec!["T-LEVI".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let lines: Vec<_> = e
            .events()
            .iter()
            .filter_map(|event| match event {
                crate::ClientEvent::EffectActivated {
                    source,
                    inherited_from,
                    ..
                } if source.card.as_deref() == Some("EX6-006") => Some(inherited_from),
                _ => None,
            })
            .collect();
        assert_eq!(lines.len(), 2);
        assert!(
            lines
                .iter()
                .all(|source| source.as_ref().and_then(|c| c.card.as_deref()) == Some("EX6-006"))
        );
        assert_eq!(crate::memory_from(e.committed(), 0), -4);
    }
}
