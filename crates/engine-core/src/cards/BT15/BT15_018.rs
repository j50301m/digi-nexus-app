//! BT15-018 Cannondramon（キャノンドラモン） — Digimon / Red,Black / Lv.6 / DP 12000 / play 12 / digivolve Red,Black 4
//!   from Lv.5 / Mega / Data / [Cyborg].
//! Effect: [End of Your Turn][Once Per Turn] If your opponent has 4 or more memory, delete 1 of their
//!           Digimon with the lowest DP.
//!         [End of Opponent's Turn][Once Per Turn] If you have 4 or less memory, delete 1 of your
//!           opponent's Digimon with the highest play cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2502, Q2503.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_018::DELETE_HIGHEST_COST_PICK;
use crate::decision::prompt::catalog::bt15_018::DELETE_LOWEST_PICK;

/// `[End of Your Turn]`: opponent ≥4 memory → delete 1 of their Digimon with the lowest DP.
fn end_of_your_turn(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.memory_for(opp) < 4 {
        return Ok(Outcome::Nothing); // "if your opponent has 4 or more memory" (Q2502)
    }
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
    let Some(target) = ctx
        .pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[End of Opponent's Turn]`: you ≤4 memory → delete 1 of the opponent's Digimon with the highest
/// play cost.
fn end_of_opponent_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 4 {
        return Ok(Outcome::Nothing); // "if you have 4 or less memory" (Q2503)
    }
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "with the highest play cost" — each top card's CURRENT play cost (a
    // `Modifier::PlayCost` on the instance folds in).
    // Ruling 56 / Q6025: a Digimon with NO play cost is not in the comparison — it is never the
    // highest, and with only cost-less opponents there is no highest at all.
    let cost_of = |iid: &Iid| -> CardNumber<i32> {
        top_card_def(ctx.game, ctx.registry, iid).map_or(CardNumber::ABSENT, |d| d.play_cost())
    };
    let max_cost = CardNumber::highest(opps.iter().map(&cost_of));
    if !max_cost.exists() {
        return Ok(Outcome::Nothing);
    };
    let highest: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| cost_of(iid) == max_cost)
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(highest, 1, 1, &DELETE_HIGHEST_COST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-018",
    name: "キャノンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn] [Once Per Turn]",
                "【相手のターン終了時】［ターンに1回］",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] [Once Per Turn] If you have 4 or less memory, delete 1 of your opponent's Digimon with the highest play cost.",
                "【相手のターン終了時】［ターンに1回］メモリーが4以下なら、最も登場コストの高い相手のデジモン1体を消滅させる。",
                "【對方回合結束時】［每回合1次］若記憶體在4以下，消滅對方1隻登場消耗值最高的數碼寶貝。",
                "【对方的回合结束时】[每回合1次]若内存值不多于4，则消灭对方1只登场费用最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】［ターンに1回］",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] If your opponent has 4 or more memory, delete 1 of their Digimon with the lowest DP.",
                "【自分のターン終了時】［ターンに1回］メモリーが相手側の4以上なら、最もDPの低い相手のデジモン1体を消滅させる。",
                "【我方回合結束時】［每回合1次］若記憶體在對方的4以上，消滅對方1隻DP值最低的數碼寶貝。",
                "【我方的回合结束时】[每回合1次]若内存值为对方的4或更多，则消灭对方1只DP最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_opponent_turn(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LOW: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH_DP: CardDef = CardDef {
        number: "T-OHD",
        name: "OppHighDpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_HIGH_COST: CardDef = CardDef {
        number: "T-OHC",
        name: "OppHighCostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(13), // highest play cost
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [End of Your Turn]: opp ≥4 memory → delete the lowest-DP opponent. Drive a turn end with the
    // marker on the opponent's side.
    #[test]
    fn end_of_your_turn_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH_DP]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn ending → [End of Your Turn] for p0's Cannondramon
        g.phase = Phase::Main;
        g.turn_count = 9;
        // The marker already sits at 5 on the opponent's side (turn-end condition holds). Drive the
        // end with AdvancePhase, NOT Pass: a Pass would RESET the marker to 3-on-opponent (§6-5-1),
        // dropping opp memory below 4 before [End of Your Turn] reads it.
        g.memory = -5; // p0-signed: -5 = 5 on p1's (opponent) side → opp ≥4
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-018"]));
        g.players[1].battle.push(inst(10, &["T-OLO"])); // 2000 (lowest)
        g.players[1].battle.push(inst(11, &["T-OHD"])); // 10000
        let mut e = Engine::new(g, &reg);
        // AdvancePhase from Main hands the turn over → fires p0's [End of Your Turn] at memory -5.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the lowest-DP opponent offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-DP opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the high-DP opponent survives"
        );
    }

    // [End of Opponent's Turn]: you ≤4 memory → delete the highest-play-cost opponent.
    #[test]
    fn end_of_opponent_turn_deletes_highest_cost() {
        let reg = Registry::new(vec![&CARD, &OPP_HIGH_DP, &OPP_HIGH_COST]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn ending → [End of Opponent's Turn] for p0's Cannondramon
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 3; // p0-signed: 3 on p0's side → p0 (controller) ≤4
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-018"])); // p0's Cannondramon
        g.players[1].battle.push(inst(10, &["T-OHD"])); // cost 8
        g.players[1].battle.push(inst(11, &["T-OHC"])); // cost 13 (highest)
        let mut e = Engine::new(g, &reg);
        // p1 passes → turn hands back to p0, firing p0's [End of Opponent's Turn].
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![11], "only the highest-cost opponent offered");
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "highest-cost opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lower-cost opponent survives"
        );
    }

    // Regression: "the highest play cost" compares CURRENT play costs (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). The printed-8 under a +6 buff costs 14 NOW,
    // above the printed-13 — it alone is offered. (The printed read offered the 13.)
    #[test]
    fn end_of_opponent_turn_offers_the_highest_current_cost() {
        let reg = Registry::new(vec![&CARD, &OPP_HIGH_DP, &OPP_HIGH_COST]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-018"]));
        let mut ohd = inst(10, &["T-OHD"]); // printed 8
        ohd.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(6),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(ohd);
        g.players[1].battle.push(inst(11, &["T-OHC"])); // printed 13
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        let mut asked = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    asked = true;
                    assert_eq!(options, vec![10], "cost 8 + 6 = 14 NOW is the sole highest");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(asked, "the delete pick was offered");
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the current-highest was deleted"
        );
    }

    // [End of Your Turn] does NOT fire when the opponent has < 4 memory.
    #[test]
    fn end_of_your_turn_skips_when_opp_low_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 3; // opponent memory = -3 (< 4) → clause does not fire
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-018"]));
        g.players[1].battle.push(inst(10, &["T-OLO"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "opponent below 4 memory → no end-of-turn deletion"
        );
    }
}
