//! BT16-098 DORU-Din（ドルディーン） — Option / Black / play cost 6 · [X Antibody]
//! [Effect]
//!   [Main] If you have a Digimon with [Dorugoramon] in its name, delete 1 of your opponent's Digimon
//!     or Tamers with a play cost of 4 or less. Then, delete all of your opponent's Digimon with the
//!     lowest play cost.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//! Q&A: Q2696 — you CAN activate the part after "then" even if you do NOT have a [Dorugoramon]-name
//!   Digimon (the "then" is unconditional; only the FIRST delete is gated by the [Dorugoramon] check).
//!
//! - Step 2 (unconditional, Q2696): "Then, delete all of your opponent's Digimon with the lowest play
//!   cost." Lowest = min CURRENT play cost among opponent Digimon, read after the first Delete
//!   completes. ALL current ties are deleted together; no ordinary OnDeletion resolves between steps.

use crate::card_query::catalog::bt16_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_098::FIRST_DELETE_PICK;

/// The CURRENT top-card play cost of a battle-area instance (on the board it is always
/// `Some` — a printed `None` reads as 0, the same yardstick as `Filter::max_play_cost`). Reused for
/// both the ≤4 gate and the "lowest play cost" pass.
fn current_play_cost(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    top_card_def(ctx.game, ctx.registry, iid).map_or(CardNumber::ABSENT, |d| d.play_cost())
}

fn main_doru_din(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // Step 1 — gated on a friendly [Dorugoramon]-name Digimon in play (§4-3-1 field Digimon incl egg).
    let has_dorugoramon = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| ctx.matches_name(&iid, &query::NAME_CONTAINS_DORUGORAMON));
    if has_dorugoramon {
        // "1 of your opponent's Digimon OR Tamers with a play cost of 4 or less" — a hand-built iid
        // list (Digimon/egg/Tamer), printed cost ≤4 (the §-cost scalar; ST17-08 idiom for the OR).
        let cands: Vec<Iid> = ctx
            .game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && d.is_play_cost_at_most(4))
            })
            .map(|i| i.iid())
            .collect();
        if !cands.is_empty()
            && let Some(victim) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &FIRST_DELETE_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Delete { iid: victim });
        }
    }
    if ops.is_empty() {
        return delete_fresh_lowest(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        delete_fresh_lowest(ctx)
    }))
}

fn delete_fresh_lowest(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Step 2 (unconditional, Q2696): "delete all of your opponent's Digimon with the lowest play cost."
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    let min_cost = CardNumber::lowest(
        opp_digimon
            .iter()
            .map(|iid| current_play_cost(ctx, iid.clone())),
    );
    if min_cost.exists() {
        let mut batch_targets = Vec::new();
        for iid in &opp_digimon {
            if current_play_cost(ctx, iid.clone()) == min_cost {
                batch_targets.push(iid.clone());
            }
        }
        ops.extend(
            Simultaneous::Delete {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT16-098",
    name: "ドルディーン",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If you have a Digimon with [Dorugoramon] in its name, delete 1 of your opponent's Digimon or Tamers with a play cost of 4 or less. Then, delete all of your opponent's Digimon with the lowest play cost.",
                "【メイン】名称に「ドルゴラモン」を含む自分のデジモンがいるなら、登場コスト4以下の相手のデジモン/テイマー1体を消滅させる。その後、最も登場コストの低い相手のデジモン全てを消滅させる。",
                "【主要】若場上存在我方名稱包含「多路戰龍獸」的數碼寶貝，消滅對方1隻登場消耗值4以下的數碼寶貝/馴獸師。之後，消滅對方全數登場消耗值最低的數碼寶貝。",
                "【主要】若我方场上存在名称中包含“多路战龙兽”的数码宝贝，则消灭对方1只登场费用不高于4的数码宝贝/驯兽师。此后，消灭对方所有登场费用最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_doru_din(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_doru_din(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DORUGORAMON: CardDef = CardDef {
        number: "T-DORU",
        name: "ドルゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_CHEAP: CardDef = CardDef {
        number: "T-OC",
        name: "OppCheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2), // lowest play cost
        ..CardDef::EMPTY
    };
    static OPP_MID: CardDef = CardDef {
        number: "T-OM",
        name: "OppMidmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3), // ≤4 → a legal step-1 target
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &DORUGORAMON,
            &BLACK3,
            &OPP_CHEAP,
            &OPP_MID,
            &OPP_TAMER,
        ])
    }

    // [Main] WITH [Dorugoramon] in play: delete 1 ≤cost-4 opp Tamer + delete all lowest-cost opp Digimon.
    #[test]
    fn main_with_dorugoramon_deletes_tamer_and_lowest_cost() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-DORU")); // a [Dorugoramon] in play (black §4-22)
        g.players[0].hand = vec!["BT16-098".into()];
        g.players[1].battle.push(inst(10, "T-OC")); // opp Digimon cost 2 (the lowest)
        g.players[1].battle.push(inst(11, "T-OM")); // opp Digimon cost 4
        g.players[1].battle.push(inst(12, "T-OT")); // opp Tamer cost 3 (≤4 → step-1 target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // step-1 pick: the Tamer (iid 12)
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![12])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the ≤4-cost Tamer deleted (step 1)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-cost Digimon deleted (step 2)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-4 Digimon (not lowest) survives"
        );
    }

    // Q2696: WITHOUT [Dorugoramon], step 1 is skipped but the "then" lowest-cost delete STILL runs.
    #[test]
    fn main_without_dorugoramon_still_deletes_lowest_cost() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-B3")); // NO [Dorugoramon] (black §4-22)
        g.players[0].hand = vec!["BT16-098".into()];
        g.players[1].battle.push(inst(10, "T-OC")); // cost 2 (lowest)
        g.players[1].battle.push(inst(11, "T-OM")); // cost 4
        g.players[1].battle.push(inst(12, "T-OT")); // a Tamer that would be a step-1 target IF gated open
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Tamer survives (step 1 skipped, Q2696)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-cost Digimon still deleted (the 'then')"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-4 Digimon survives"
        );
    }

    // Regression (step 1): "a play cost of 4 or less" is the target's CURRENT play cost
    // (N2, Q2647 — a `Modifier::PlayCost` on the instance folds in). The printed-3 Tamer under a
    // +2 buff costs 5 NOW and drops out of the candidates; only the printed-4 Digimon remains.
    // (The printed read still offered the Tamer.)
    #[test]
    fn step1_candidates_are_judged_by_current_play_cost() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-DORU"));
        g.players[0].hand = vec!["BT16-098".into()];
        g.players[1].battle.push(inst(11, "T-OM")); // printed 4 — a candidate either way
        let mut tamer = inst(12, "T-OT"); // printed 3
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(2),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(tamer);
        let mut e = Engine::new(g, &reg);
        let mut asked = false;
        act_scripted_with(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![11])],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    asked = true;
                    assert_eq!(options, &vec![11], "the Tamer costs 3 + 2 = 5 NOW ⇒ not ≤4");
                }
            },
        );
        assert!(asked, "the step-1 pick was offered");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 12),
            "the Tamer survived: over the cap NOW"
        );
    }

    // Regression (step 2): "the lowest play cost" compares CURRENT play costs. The
    // printed-4 under a −3 buff costs 1 NOW: it alone is the lowest and is deleted; the printed-2
    // survives. (The printed read deleted the 2.)
    #[test]
    fn step2_deletes_the_digimon_whose_current_cost_is_lowest() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-B3")); // no [Dorugoramon] → step 1 skipped (Q2696)
        g.players[0].hand = vec!["BT16-098".into()];
        g.players[1].battle.push(inst(10, "T-OC")); // printed 2
        let mut mid = inst(11, "T-OM"); // printed 4
        mid.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-3),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(mid);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost 4 − 3 = 1 NOW is the lowest ⇒ deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the printed-2 is no longer the lowest ⇒ survives"
        );
    }

    // box1 [Security]: revealed off an attack on p1, "your opponent" reads as the ATTACKER (p0) — the
    // attacking side's lowest-play-cost Digimon is deleted (the "then" runs regardless of Dorugoramon).
    #[test]
    fn security_deletes_attacking_sides_lowest_cost() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-DORU")); // the attacker (cost 13, survives — not lowest)
        g.players[0].battle.push(inst(2, "T-B3")); // p0's cost-3 Digimon (the lowest → deleted)
        g.players[1].security = vec!["BT16-098".into()]; // p1 has no [Dorugoramon] → step 1 skipped
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker (cost 13, not lowest) survives"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the attacking side's lowest-cost Digimon was deleted"
        );
        assert!(c.players[1].security.is_empty(), "checked");
    }
    #[test]
    fn first_delete_recomputes_all_lowest_ties() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, DORUGORAMON.number));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![
            inst(10, OPP_CHEAP.number),
            inst(11, OPP_MID.number),
            inst(12, OPP_MID.number),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(FIRST_DELETE_PICK.text())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(
            e.committed().players[1].battle.is_empty(),
            "first cost2 left; both current cost4 ties must be deleted"
        );
        assert_eq!(e.committed().players[1].trash.len(), 3);
    }
}
