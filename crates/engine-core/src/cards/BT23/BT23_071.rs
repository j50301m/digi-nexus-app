//! BT23-071 Dullahamon（デュラハモン） — Digimon / Purple / Lv.7 / DP 14000 / play 14 / Mega / Data /
//!   [Ghost]/[LIBERATOR].
//! Digivolve: Purple Lv.6: Cost 4.
//! [Special Digivolution Condition]
//!   [Digivolve] While you have [Violet Inboots], [Phantomon]: Cost 6
//! [Effect]
//!   ＜Piercing＞ ＜Security A. +1＞ ＜Execute＞
//!   [When Digivolving] Delete 1 of your opponent's Digimon with the highest level. If this effect
//!     didn't delete, this Digimon gets +5000 DP for the turn.
//!   [On Deletion] You may play 1 level 6 or lower Digimon card with the [Ghost] trait from your
//!     trash without paying the cost.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q5343 — with an opponent Digimon on board the delete pick is MANDATORY (you can't decline
//!   to manufacture "didn't delete"). Q5344 — choosing a deletion-PREVENTING Digimon DOES satisfy
//!   "didn't delete" (the gate is judged by the ACTUAL leave, not by target existence).
//!
//! - ＜Piercing＞/＜Security A. +1＞/＜Execute＞ = printed `Property`s.
//!
//! References: §15-4-1.

use crate::card_query::catalog::bt23_071 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_071::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_071::PLAY_GATE;

/// N10 condition: "While you have [Violet Inboots]" — a face-up battle-area [Violet Inboots].
fn has_violet_inboots(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_1))
    })
}

/// The "+5000 DP for the turn" half of the [When Digivolving] box.
fn plus_5000(me: Iid) -> Vec<Op> {
    vec![Op::ModifyDp {
        iid: me,
        delta: 5000,
        duration: Duration::ThisTurn,
    }]
}

/// `[When Digivolving]`: delete 1 opponent highest-level Digimon (mandatory pick, Q5343); if the
/// deletion did NOT actually happen (Q5344 — the target was immune / prevented / redirected), this
/// Digimon gets +5000 DP for the turn. No leveled target at all ⇒ "didn't delete" ⇒ +5000 directly.
fn wd_delete_highest(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let max = CardNumber::highest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|i| {
                top_card_def(ctx.game, ctx.registry, i)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );

    if !max.exists() {
        // "If this effect didn't delete" — nothing deletable exists, the +5000 is immediate.
        return Ok(Outcome::Sequence(plus_5000(me)));
    };
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(max),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Sequence(plus_5000(me)));
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: t.clone() }],
        move |_ctx, applied| {
            Ok(if applied.deleted(t) {
                Outcome::Nothing
            } else {
                Outcome::Sequence(plus_5000(me))
            })
        },
    ))
}

/// A level 6 or lower Digimon card with the [Ghost] trait (the [On Deletion] trash play pool).
fn ghost_digimon_le6(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 6)
        && crate::card_query::catalog::bt23_071::TRAIT_EXACT_1.matches(&d)
}

/// `[On Deletion]`: you may play 1 Lv.≤6 [Ghost] Digimon card from your trash for free.
fn on_deletion_play_ghost(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], ghost_digimon_le6, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT23-071",
    name: "デュラハモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(6),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("ファントモン"),
        from_name_contains: None,
        from_pred: None,
        cost: 6,
        condition: has_violet_inboots,
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    properties: &[
        Property::Piercing,
        Property::SecurityAttack(1),
        Property::Execute,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 6 or lower Digimon card with the [Ghost] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「ゴースト型」を持つLv.6以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「幽靈型」特徵Lv.6以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.6的数码宝贝卡牌。",
            ),
        },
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with the highest level. If this effect didn't delete, this Digimon gets +5000 DP for the turn.",
                "【進化時】最もLv.の高い相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、ターン終了まで、このデジモンをDP+5000。",
                "【進化時】消滅對方1隻Lv.最高的數碼寶貝。若以此效果沒有消滅，在回合結束前，此數碼寶貝的DP值+5000。",
                "【进化时】消灭对方1只Lv.数值最高的数码宝贝。若通过此效果没有消灭，则直到回合结束为止，此数码宝贝的DP+5000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| wd_delete_highest(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_ghost(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PHANTO: CardDef = CardDef {
        number: "T-PHA",
        name: "ファントモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static VIB: CardDef = CardDef {
        number: "T-VIB",
        name: "ヴァイオレット・インブーツ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Oppsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static GHOST5: CardDef = CardDef {
        number: "T-GH5",
        name: "Ghostfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    // The conditional [Phantomon] line is live only while you have [Violet Inboots]: a full-engine
    // digivolve for cost 6 that deletes the opponent's highest-level Digimon (no +5000).
    #[test]
    fn phantomon_line_digivolves_and_deletes_highest() {
        let reg = Registry::new(vec![&CARD, &PHANTO, &VIB, &OPP4, &OPP6, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PHA"]));
        g.players[0].battle.push(inst(2, &["T-VIB"]));
        g.players[0].hand = vec!["BT23-071".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        g.players[1].battle.push(inst(11, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The mandatory highest-level pick (Q5343): only the Lv.6 is offered.
                    assert_eq!(
                        options,
                        vec![11],
                        "only the highest-level Digimon is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT23-071")),
            "Dullahamon digivolved from the Phantomon"
        );
        assert_eq!(c.memory, 0, "the conditional line costs 6 (6 − 6 = 0)");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the highest-level Digimon was deleted"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            14000,
            "the delete resolved, so NO +5000"
        );
    }

    // Without [Violet Inboots] the [Phantomon] line is dead.
    #[test]
    fn phantomon_line_dead_without_violet_inboots() {
        let reg = Registry::new(vec![&CARD, &PHANTO, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PHA"]));
        g.players[0].hand = vec!["BT23-071".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-PHA")),
            "the Phantomon is unchanged — no legal line"
        );
        assert_eq!(c.memory, 6, "no cost paid");
    }

    // No opponent Digimon at all ⇒ "this effect didn't delete" ⇒ +5000 (full-engine).
    #[test]
    fn no_target_gains_5000() {
        let reg = Registry::new(vec![&CARD, &PHANTO, &VIB, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PHA"]));
        g.players[0].battle.push(inst(2, &["T-VIB"]));
        g.players[0].hand = vec!["BT23-071".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            19000,
            "didn't delete (no target) ⇒ +5000 for the turn"
        );
    }

    // Full engine: the delete target has printed ＜Scapegoat＞ and the target's controller pays it
    // (deletes another own Digimon instead) — the deletion is PREVENTED (Q5344), so the
    // continuation reads `applied.deleted(target) == false` and grants Dullahamon +5000 DP for
    // the turn. (the sacrificed fodder is deleted by ＜Scapegoat＞'s own effect, not by
    // this one — Q3302/Q3169 — so it never counts either.)
    #[test]
    fn wd_dp_if_not_deleted_fires_when_deletion_prevented() {
        static SRC6: CardDef = CardDef {
            number: "T-SRC6",
            name: "Src6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static SCAPE6: CardDef = CardDef {
            number: "T-SCAPE6",
            name: "Scapesixmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(12),
            properties: &[Property::Scapegoat],
            ..CardDef::EMPTY
        };
        static FODDER: CardDef = CardDef {
            number: "T-FOD",
            name: "Foddermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC6, &SCAPE6, &FODDER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC6"]));
        g.players[0].hand = vec!["BT23-071".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-SCAPE6"])); // the sole highest-level target
        g.players[1].battle.push(inst(11, &["T-FOD"])); // the Scapegoat sacrifice
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&10) {
                        e.answer_choice(Answer::Iids(vec![10])) // the mandatory highest-level pick
                    } else {
                        e.answer_choice(Answer::Iids(vec![11])) // the Scapegoat sacrifice pick
                    }
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the Scapegoat
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "＜Scapegoat＞ prevented the deletion — the target survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the fodder was sacrificed instead"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            14000 + 5000,
            "the continuation read `deleted(target) == false` and granted +5000"
        );
    }

    // effect[1] full engine: Dullahamon itself is deleted → plays the ≤Lv.6 [Ghost] from the trash
    // for free.
    #[test]
    fn on_deletion_box_plays_ghost_from_trash_full_engine() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GHOST5, &DELETER]);
        let mut g = base();
        g.turn = 1; // the deleter's controller (p1) acts
        g.turn_count = 9;
        g.players[0].battle.push(inst(1, &["BT23-071"]));
        g.players[0].trash = vec!["T-GH5".into()];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Dullahamon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH5")),
            "the [Ghost] was played from the trash for free"
        );
    }

    // Pure: with a highest-level target the run is a two-step effect whose step 1 is the delete
    // alone (no marker), and whose continuation reads the report — `deleted(11)` ⇒ nothing,
    // not deleted (prevented / immune / redirected) ⇒ +5000.
    #[test]
    fn wd_deletes_then_reads_the_report() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP6]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-071"]));
        g.players[1].battle.push(inst(10, &["T-O4"]));
        g.players[1].battle.push(inst(11, &["T-O6"]));
        let answers = [Answer::Iids(vec![11])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT23-071".into()),
            0,
            crate::LiveEvent::Digivolved {
                by_effect: false,
                iid: 1,
                dna: false,
                from_trash: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            wd_delete_highest(&ctx).expect("no pause")
        else {
            panic!("expected a two-step effect");
        };
        assert!(
            matches!(&(ops.as_slice()), [crate::OpData::Delete {
                    iid: expected_instance_0
                }] if expected_instance_0.eq(&ctx.game.test_reference(11))),
            "step 1 is the delete alone, got {ops:?}"
        );
        // The deletion resolved ⇒ nothing more.
        let deleted = crate::AppliedData::test_from_reports(vec![crate::OpReportData::Deleted(
            ctx.game.test_reference(11),
        )]);
        assert!(matches!(
            then(&ctx, &deleted).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
        // Re-run (a fresh answer cursor) for a fresh continuation: the deletion was prevented ⇒
        // +5000 (Q5344).
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT23-071".into()),
            0,
            crate::LiveEvent::Digivolved {
                by_effect: false,
                iid: 1,
                dna: false,
                from_trash: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { then, .. } =
            wd_delete_highest(&ctx).expect("no pause")
        else {
            panic!("expected a two-step effect");
        };
        let prevented = crate::AppliedData::test_from_reports(vec![crate::OpReportData::Failed]);
        match then(&ctx, &prevented).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(&(ops.as_slice()), [crate::OpData::ModifyDp {
                        iid: expected_instance_0,
                        delta: 5000,
                        ..
                    }] if expected_instance_0.eq(&ctx.game.test_reference(1))),
                "prevented deletion ⇒ +5000, got {ops:?}"
            ),
            _ => panic!("expected the +5000"),
        }
    }

    // [On Deletion]: gate yes → play a Lv.≤6 [Ghost] Digimon from the trash for free (the Lv.5
    // Phantomon-line Ghost qualifies; a non-Ghost filler does not appear).
    #[test]
    fn on_deletion_plays_ghost_from_trash() {
        let reg = Registry::new(vec![&CARD, &GHOST5, &FILLER]);
        let mut g = base();
        g.players[0].trash = vec!["T-FILL".into(), "T-GH5".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT23-071".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    top: "BT23-071".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_deletion_play_ghost(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(
                    ops.as_slice(),
                    [crate::OpData::PlayCardFromZone {
                        zone: Zone::Trash,
                        index: 1,
                        payment: Payment::WithoutPaying,
                        ..
                    }]
                ),
                "plays the trash [Ghost] for free, got {ops:?}"
            ),
            _ => panic!("expected a play op"),
        }
    }
}
