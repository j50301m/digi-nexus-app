//! BT18-101 Lucemon: Satan Mode（ルーチェモン：サタンモード） — Digimon / Purple / Lv.7 / DP 16000 / play cost 16 / Mega / Virus /
//!   [Demon God].
//! Digivolve: Purple Lv.6: Cost 6. Special: [Digivolve] [Lucemon: Chaos Mode]: Cost 6.
//! Effect: [Special Digivolution Condition] [Digivolve] [Lucemon: Chaos Mode]: Cost 6
//!         [When Digivolving] By playing 1 [Lucemon: Larva] from your trash to your empty breeding area
//!           without paying the cost, delete 1 of your opponent's Digimon or Tamers.
//!         [End of All Turns] [Once Per Turn] Trash your opponent's top security card. If this effect
//!           didn't trash, delete 1 of your opponent's Digimon and 1 of their Tamers.
//! Inherited: (none)   Security: (none)
//! Q&A: Q3053 — you MUST trash the opponent's top security card if possible (the [End of All Turns]
//!   delete branch is the "didn't trash" fallback, not a free choice).
//!
//! References: §15-7, §15-7-2.

use crate::card_query::catalog::bt18_101 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_101::DELETE_DIGIMON_PICK;
use crate::decision::prompt::catalog::bt18_101::DELETE_TAMER_PICK;

use crate::decision::prompt::catalog::bt18_101::DELETE_PICK;
use crate::decision::prompt::catalog::bt18_101::LARVA_GATE;
use crate::decision::prompt::catalog::bt18_101::LARVA_PICK;

/// effect[0] `[When Digivolving]`: "By playing 1 [Lucemon: Larva] from your trash to your empty
/// breeding area without paying the cost, delete 1 of your opponent's Digimon or Tamers."
/// (M7, : `Op::PlayTrashCardToBreeding`.) The §15-7 "by" cost is optional (yes/no gate);
/// unpayable (occupied breeding / no Larva in trash) ⇒ the whole effect silently skips.
static LARVA_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&LARVA_GATE),
    payment: CostPlan::One(CostPart::PlayOwnTrashToBreedingFree(CostTrashCard {
        accept: |d| d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d),
        prompt: &LARVA_PICK,
        auto_single: true,
    })),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        let mut ops: Vec<Op> = Vec::new();
        // "Digimon or Tamers" is a card-type OR the AND-only `Filter` can't express — explicit
        // battle scan (BT23-094 idiom).
        let targets: Vec<Iid> = ctx
            .game
            .battle(1 - p)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect();
        if let Some(target) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::Delete { iid: target });
        }
        Ok(ops_or_nothing(ops))
    }),
});

/// effect[1]/[2] `[End of All Turns][Once Per Turn]`: trash opp top-sec; if it didn't trash (no
/// security), delete 1 opp Digimon + 1 opp Tamer.
fn end_of_all_turns(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // Q3053: the trash is mandatory. "If this effect DIDN'T trash" is a question about what the
    // op did, so it is answered by the op's own report, not by the security count beforehand.
    Ok(Outcome::then_sequence(
        vec![Op::TrashSecurityTop { player: opp, n: 1 }],
        move |ctx, applied| {
            if applied.took_effect(0) {
                return Ok(Outcome::Nothing);
            }
            // "didn't trash" branch: delete 1 opponent Digimon AND 1 opponent Tamer (each
            // labeled, skip if no candidate of that kind).
            let mut ops: Vec<Op> = Vec::new();
            if let Some(iid) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_DIGIMON_PICK)?
            {
                ops.push(Op::Delete { iid });
            }
            // `Filter` (board) has no card-type switch — gather the opponent's TAMER iids directly.
            let opp_tamers: Vec<Iid> = ctx
                .game
                .battle(opp)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid())
                .collect();
            if let Some(iid) = ctx
                .pick_from_iids_prompt(opp_tamers, 1, 1, &DELETE_TAMER_PICK)?
                .into_iter()
                .next()
            {
                ops.push(Op::Delete { iid });
            }
            Ok(ops_or_nothing(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-101",
    name: "ルーチェモン：サタンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // The named special line: digivolve from a [Lucemon: Chaos Mode] for cost 6.
        DigivolveReq {
            cost: 6,
            name_exact: Some("ルーチェモン：フォールダウンモード"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DEMON_GOD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By playing 1 [Lucemon: Larva] from your trash to your empty breeding area without paying the cost, delete 1 of your opponent's Digimon or Tamers.",
                "【進化時】自分のトラッシュから、「ルーチェモン：ラルバ」1枚を空いている自分の育成エリアにコストを支払わずに登場させることで、相手のデジモン/テイマー1体を消滅させる。",
                "【進化時】從我方廢卡區中，1張「光明獸：幼蟲」不需耗費消耗值即可在我方育成區空位登場，並消滅對方1隻數碼寶貝/馴獸師。",
                "【进化时】可从我方的废弃区中，不支付费用将1张“光明兽：幼虫”登场到我方空闲的养成区中，并消灭对方的1只数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of All Turns] [Once Per Turn]",
                "【お互いのターン終了時】[ターンに1回]",
                "【雙方回合結束時】［每回合1次］",
                "【双方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of All Turns] [Once Per Turn] Trash your opponent's top security card. If this effect didn't trash, delete 1 of your opponent's Digimon and 1 of their Tamers.",
                "【お互いのターン終了時】[ターンに1回]相手のセキュリティを上から1枚破棄する。この効果で破棄しなかったなら、相手のデジモンとテイマー1体ずつを消滅させる。",
                "【雙方回合結束時】［每回合1次］從對方安全區最上面廢除1張卡片。若以此效果沒有廢除，消滅對方的數碼寶貝和馴獸師各1隻。",
                "【双方的回合结束时】[每回合1次]丢弃对方安防区最上方的1张卡牌。若通过此效果没有丢弃，则消灭对方的1只数码宝贝和1张驯兽师。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| end_of_all_turns(ctx),
        };
        &[
            Effect::staged(
                When::WhenDigivolving,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &LARVA_STAGES,
                },
            ),
            BOX_0.at(When::EndOfTurn),
            BOX_0.at(When::EndOfOpponentTurn),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_D: CardDef = CardDef {
        number: "T-OD",
        name: "OppDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP_T: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn named_chaos_mode_digivolve_line_present() {
        // The named [Lucemon: Chaos Mode] line exists and is single-colour purple + named.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ルーチェモン：フォールダウンモード") && r.cost == 6)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND multi-colour line"
        );
    }

    static LARVA: CardDef = CardDef {
        number: "T-LAR",
        name: "ルーチェモン：ラルバ",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static SRC6: CardDef = CardDef {
        number: "T-S6",
        name: "Source6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    // effect[0] [When Digivolving]: play a trashed [Lucemon: Larva] to the empty breeding area for
    // free, then delete 1 opponent Digimon.
    #[test]
    fn when_digivolving_plays_larva_and_deletes_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC6, &LARVA, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S6"])); // Lv.6 purple digivolve source
        g.players[0].hand = vec!["BT18-101".into()];
        g.players[0].deck = vec!["T-S6".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-LAR".into()]; // the [Lucemon: Larva] cost card
        g.players[1].battle.push(inst(20, &["T-OD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ), // accept the Larva-play cost gate
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LAR")),
            "[Lucemon: Larva] was played to the empty breeding area for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-LAR"),
            "it left the trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent Digimon was deleted"
        );
    }

    // effect[2] [End of All Turns] via EndOfOpponentTurn: p1's turn ends while p0 controls Lucemon: Satan
    // Mode → with opponent (p1) security present, the top is trashed.
    #[test]
    fn end_of_opponent_turn_trashes_opponent_security() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &OPP_T, &JUNK]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn ends → [End of All Turns] fires for p0's Lucemon too
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // p1's side
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-101"]));
        // p0 controls Lucemon: Satan Mode, so "your opponent" = p1 — p1's security is the target.
        g.players[1].security = vec!["T-JUNK".into(), "T-JUNK".into()];
        g.players[1].battle.push(inst(20, &["T-OD"]));
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "p1's (the opponent's) top security trashed at end of p1's turn"
        );
    }

    // [End of All Turns]: with opponent security, the top is trashed (no delete branch).
    #[test]
    fn end_of_turn_trashes_opponent_security() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &OPP_T, &JUNK]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn ends → EndOfTurn fires
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-101"]));
        g.players[1].security = vec!["T-JUNK".into(), "T-JUNK".into()];
        g.players[1].battle.push(inst(20, &["T-OD"]));
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        // Pass to end the controller's turn → [End of Your Turn] (an "End of All Turns" half).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "opponent top security trashed at end of turn"
        );
        // The Digimon survives (the delete branch only runs when no security was trashed).
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "opponent Digimon survives (sec trashed)"
        );
    }

    // "If this effect didn't trash" is answered by the trash op's own report: a batch that says
    // the security card really went withholds the deletes, one that says it did not runs them —
    // whatever the security stack looked like when the box started.
    #[test]
    fn the_delete_branch_reads_the_trash_report() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &OPP_T, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-101"]));
        g.players[1].security = vec!["T-JUNK".into()]; // a stack the old pre-op read would trust
        g.players[1].battle.push(inst(20, &["T-OD"]));
        g.players[1].battle.push(inst(21, &["T-OT"]));
        let answers = [Answer::Iids(vec![20]), Answer::Iids(vec![21])];
        let ctx = || {
            Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("BT18-101".into()),
                0,
                crate::LiveEvent::TurnEnded,
                When::EndOfTurn,
                None,
                None,
                None,
                &answers,
                0,
            )
        };
        let trashed = ctx();
        let crate::OutcomeData::ThenSequence { ops, then } =
            end_of_all_turns(&trashed).expect("no pause")
        else {
            panic!("expected the two-step trash-then-maybe-delete shape");
        };
        assert!(
            matches!(
                ops.as_slice(),
                [crate::OpData::TrashSecurityTop { player: 1, n: 1 }]
            ),
            "step 1 is the mandatory trash alone, got {ops:?}"
        );
        assert!(matches!(
            then(
                &trashed,
                &crate::AppliedData::test_from_reports(vec![crate::OpReportData::counted(
                    CountSubject::Cards,
                    1,
                    true
                )])
            )
            .expect("no pause"),
            crate::OutcomeData::Nothing
        ));
        let refused = ctx();
        let crate::OutcomeData::ThenSequence { then, .. } =
            end_of_all_turns(&refused).expect("no pause")
        else {
            panic!("expected the two-step shape");
        };
        let outcome = then(
            &refused,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Failed]),
        )
        .expect("no pause");
        assert!(
            matches!(outcome, crate::OutcomeData::Sequence(ref o) if matches!(&(o.as_slice()), [crate::OpData::Delete { iid: expected_instance_0 }, crate::OpData::Delete { iid: expected_instance_1 }] if expected_instance_0.eq(&ctx().game.test_reference(20)) && expected_instance_1.eq(&ctx().game.test_reference(21)))),
            "nothing trashed ⇒ both deletes, got {outcome:?}"
        );
    }

    // [End of All Turns]: with NO opponent security, delete 1 opponent Digimon + 1 Tamer.
    #[test]
    fn end_of_turn_deletes_when_no_security() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &OPP_T, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-101"]));
        // Opponent has NO security → the delete branch runs.
        g.players[1].battle.push(inst(20, &["T-OD"]));
        g.players[1].battle.push(inst(21, &["T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&21) => {
                    e.answer_choice(Answer::Iids(vec![21]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opponent Digimon deleted (no sec)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "opponent Tamer deleted (no sec)"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("ルーチェモン：フォールダウンモード"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 6);
    }

    #[test]
    fn falldown_mode_level_five_evolves_but_other_level_five_does_not() {
        let named = &crate::cards::card_bt18_082::CARD;
        let other = &crate::cards::card_bt18_080::CARD;
        let reg = Registry::new(vec![&CARD, named, other]);
        for (source, eligible) in [(named, true), (other, false)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[source.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![source.number.into(); 2];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action),
                eligible,
                "{} must follow the printed exact-name requirement",
                source.number,
            );
            if eligible {
                let mut engine = Engine::new(g, &reg);
                act_scripted(&mut engine, action, &[]);
                let committed = engine.committed();
                assert_eq!(
                    committed.players[0].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(CARD.number),
                );
                assert_eq!(committed.memory, 4);
                assert_eq!(committed.players[0].hand, vec![source.number.to_string()]);
            }
        }
    }
}
