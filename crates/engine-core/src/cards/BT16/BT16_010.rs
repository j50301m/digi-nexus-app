//! BT16-010 Helloogarmon（ヘルガルモン） — Digimon / Red,Purple / Lv.5 / DP 8000 / play 7 / Ultimate / Virus /
//!   [Dark Animal]/[X Antibody]/[SoC].
//! Digivolve: Red,Purple Lv.4: Cost 4 (a 2-color card = two single-color OR lines).
//! Special Digivolution Condition: [Digivolve] Lv.4 w/[SoC] trait: Cost 3.
//! Effect: ＜Retaliation＞
//!         [End of Opponent's Turn] By deleting this Digimon, delete 1 of your opponent's Digimon with
//!           the lowest DP.
//!         [On Deletion] You may play 1 [Loogamon] or [Eiji Nagasumi] from your trash without paying
//!           the cost.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2605 — the [End of Opponent's Turn] effect deletes THIS Digimon (the §15-7 cost) even when
//!   the opponent has no Digimon (the cost may be paid; the "delete 1 opponent" benefit simply has
//!   no target). The cost remains optional and is not gated on an opponent target existing.
//!
//! References: §16-13.

use crate::card_query::catalog::bt16_010 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_010::DELETE_LOWEST_PICK;
use crate::decision::prompt::catalog::bt16_010::DELETE_SELF_GATE;
use crate::decision::prompt::catalog::bt16_010::PLAY_GATE;

/// "1 [Loogamon] or [Eiji Nagasumi]" — a Digimon named [Loogamon] or a Tamer named [Eiji Nagasumi]
/// (both name-CONTAINS, §2-3-1-3).
fn loogamon_or_eiji(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_LOOGAMON.matches(&d) || query::NAME_EXACT_2.matches(&d)
}

static END_OF_OPPONENT_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELETE_SELF_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // "delete 1 of your opponent's Digimon with the lowest DP" — effective-DP minimum on
            // the post-cost board, ties → pick.
            let opps = ctx.all_digimons(Filter::opponent_digimon());
            if opps.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP, so it
            // neither sets nor ties the extreme — and with no DP-bearing opponent there is no
            // lowest DP at all, so nothing is deleted. `unwrap_or(0)` was a sentinel for that
            // case, not a DP.
            let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
            if !min_dp.exists() {
                return Ok(Outcome::Nothing);
            }
            let lowest: Vec<Iid> = opps
                .into_iter()
                .filter(|iid| ctx.dp(iid) == min_dp)
                .collect();
            Ok(
                match ctx
                    .pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_PICK)?
                    .first()
                {
                    Some(target) => Outcome::Sequence(vec![Op::Delete {
                        iid: target.clone(),
                    }]),
                    None => Outcome::Nothing,
                },
            )
        }),
    }),
};

fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], loogamon_or_eiji, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT16-010",
    name: "ヘルガルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[SoC] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["SoC"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    properties: &[Property::Retaliation],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] By deleting this Digimon, delete 1 of your opponent's Digimon with the lowest DP.",
                "【相手のターン終了時】このデジモンを消滅させることで、最もDPの低い相手のデジモン1体を消滅させる。",
                "【對方回合結束時】消滅此數碼寶貝，並消滅對方1隻DP值最低的數碼寶貝。",
                "【对方的回合结束时】可消灭此数码宝贝，并消灭对方1只DP最低的数码宝贝。",
            ),
        },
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
                "[On Deletion] You may play 1 [Loogamon] or [Eiji Nagasumi] from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「ルガモン」/「永住瑛士」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張「魔狼獸」/「永住瑛士」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“小狼兽”/“永住瑛士”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_OPPONENT_TURN_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LOOGAMON: CardDef = CardDef {
        number: "T-LOOG",
        name: "ルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn has_retaliation_icon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-010"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    // [End of Opponent's Turn]: self-deletes, deletes the lowest-DP opponent (2000), then On Deletion
    // plays [Loogamon] from trash free.
    // §15-7-2: Helloogarmon can't be deleted by effects ⇒ the "by deleting this Digimon"
    // cost was not executed ⇒ NO opponent Digimon is deleted (no target is even asked).
    #[test]
    fn an_undeletable_self_withholds_the_lowest_dp_deletion() {
        let reg = Registry::new(vec![&CARD, &LOOGAMON, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -2;
        g.next_iid = 30;
        let mut me = inst(1, &["BT16-010"], false);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-OS"], false));
        g.players[1].battle.push(inst(11, &["T-OB"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    panic!("no target may be asked when the cost went unpaid: {options:?}")
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 25, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the self-delete cost was blocked"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the lowest-DP opponent survives"
        );
    }

    #[test]
    fn end_of_opp_turn_self_deletes_and_kills_lowest_then_plays_loogamon() {
        let reg = Registry::new(vec![&CARD, &LOOGAMON, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → its end fires [End of Opponent's Turn] for p0
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-010"], false));
        g.players[0].trash = vec!["T-LOOG".into()]; // a [Loogamon] to replay
        g.players[1].battle.push(inst(10, &["T-OS"], false)); // 2000 (lowest)
        g.players[1].battle.push(inst(11, &["T-OB"], false)); // 12000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // end the opponent's turn
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the lowest-DP opponent offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt to replay [Loogamon]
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
            "Helloogarmon self-deleted (the cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP opponent (2000) deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 opponent survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LOOG")),
            "[Loogamon] replayed from trash on deletion"
        );
    }

    // Q2605: accepting the cost still deletes this Digimon with no opponent target.
    #[test]
    fn self_deletes_even_with_no_opponent_digimon() {
        for pay in [false, true] {
            let reg = Registry::new(vec![&CARD]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = -2;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT16-010"], false));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(pay)); // accept or decline the optional self-delete cost
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(
                e.committed().players[0].battle.iter().any(|i| i.iid == 1),
                !pay
            );
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == "BT16-010"),
                pay
            );
        }
    }
}
