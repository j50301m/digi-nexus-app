//! BT9-112 DeathXmon（デクスモン） — Purple/Black Digimon, Lv.7, DP 15000, play cost 20, Mega,
//! [Unanalyzable]/[X Program], Virus.
//! Digivolve: Purple/Black Lv.6: Cost 6.
//! Effect: When you would play this card, reduce its memory cost by 3 for each Digimon and Tamer your
//!           opponent has in play.
//!         [On Play][When Digivolving] ＜De-Digivolve 1＞ all of your opponent's Digimon. Then, delete
//!           all of your opponent's level 4 or lower Digimon.
//!         [End of Opponent's Turn][Once Per Turn] Delete all of your opponent's Digimon with the
//!           lowest play cost.
//! Inherited: (none)
//! Security: (none)
//!
use crate::cards::prelude::*;

/// Q1928: reduce the play cost by 3 for EACH opponent Digimon + Tamer in play (the total card count).
fn play_cost_reduction(c: &PersistentCtx) -> i32 {
    let opp = 1 - c.controller;
    let count = c
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(c.game, c.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .count();
    3 * count as i32
}

/// Shared `[On Play]` / `[When Digivolving]` body.
fn dedigivolve_all_then_delete_low(ctx: &Ctx) -> RunResult {
    // 1. ＜De-Digivolve 1＞ ALL of the opponent's Digimon (count 1 each).
    let ops = Simultaneous::DeDigivolve {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        max: 1,
    }
    .into_ops();
    if ops.is_empty() {
        return delete_all_le_lv4(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        delete_all_le_lv4(ctx)
    }))
}

/// "Then, delete all of your opponent's level 4 or lower Digimon" — the level is read AFTER the
/// ＜De-Digivolve 1＞s (§15-8-3-7, §16-12 confirms the state after each instance), so a Lv.5 the
/// first half peeled down to Lv.4 is deleted, and one whose peel was blocked is not.
fn delete_all_le_lv4(ctx: &Ctx) -> RunResult {
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: ctx.all_digimons(Filter::opponent_digimon().max_level(4)),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[End of Opponent's Turn][Once Per Turn]`: delete ALL opponent Digimon at the lowest play cost.
fn end_of_opponent_turn(ctx: &Ctx) -> RunResult {
    // [End of OPPONENT's Turn]: guard the bracket (the broadcast already targets the non-turn player).
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    // ADR-0012 operation 3 through its ONE home: a Digimon with no play cost is outside the
    // comparison (ruling 56), so it is never "the lowest play cost" and never drags it to 0.
    let ops = Simultaneous::Delete {
        targets: extreme_play_cost_iids(ctx, opps, Extreme::Lowest),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT9-112",
    name: "デクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(20),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNANALYZABLE, crate::TypeTrait::X_PROGRAM],
    play_cost_mods: &[PlayCostMod {
        reduction: play_cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn][Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn][Once Per Turn] Delete all of your opponent's Digimon with the lowest play cost.",
                "【相手のターン終了時】[ターンに1回]最も登場コストの低い相手のデジモン全てを消滅させる。",
                "【對方回合結束時】［每回合1次］消滅對方全數登場消耗值最低的數碼寶貝。",
                "【对方的回合结束时】[每回合1次]消灭对方所有登场费用最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] ＜De-Digivolve 1＞ all of your opponent’s Digimon. Then, delete all of your opponent’s level 4 or lower Digimon.",
                "【登場時】【進化時】相手のデジモン全てを≪退化1≫。その後、Lv.4以下の相手のデジモン全てを消滅させる。",
                "【登場時】【進化時】將對方全體數碼寶貝《退化1》。之後，消滅對方全數Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】将对方的所有数码宝贝《退化1》。此后，消灭对方所有等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve_all_then_delete_low(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve_all_then_delete_low(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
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

    // A purple/black Lv.6 source for the printed digivolve line.
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Digimon at play cost 5 (lowest) and 10 (higher), for the end-of-turn box.
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP10: CardDef = CardDef {
        number: "T-O10",
        name: "Opp10",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // play_cost_mods (Q1928): 2 opponent Digimon + 1 Tamer = 3 cards → −9 play cost (20 → 11). Verified
    // by playing the card and reading the memory spent (the ST14-09 test pattern).
    #[test]
    fn play_cost_reduced_by_three_per_opp_digimon_and_tamer() {
        let reg = Registry::new(vec![&CARD, &LV4, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11; // exactly the reduced cost (so memory lands at 0 after paying)
        g.next_iid = 30;
        g.players[0].hand = vec!["BT9-112".into()];
        g.players[1].battle.push(inst(10, &["T-LV4"])); // opp Digimon 1
        g.players[1].battle.push(inst(11, &["T-LV4"])); // opp Digimon 2
        g.players[1].battle.push(inst(12, &["T-TAM"])); // opp Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![])); // resolve the [On Play] (no memory effect)
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-112")),
            "DeathXmon was played"
        );
        // 20 − 3×(2 Digimon + 1 Tamer) = 11; memory 11 − 11 = 0. (The [On Play] deletes the opp Lv.4s
        // but does not touch memory.)
        assert_eq!(c.memory, 0, "paid the reduced cost (11), not the full 20");
    }

    // [On Play]: ＜De-Digivolve 1＞ all opp Digimon (LV5 over LV4 over EGG → trims to LV4), then delete
    // all opp level-4-or-lower — INCLUDING the one this effect's own first half just brought into
    // range. Reverting the two-step split leaves the delete reading the pre-peel levels, and iid 10
    // survives.
    #[test]
    fn on_play_dedigivolves_all_then_deletes_low_level() {
        let reg = Registry::new(vec![&CARD, &LV6, &EGG, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 20;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV6"])); // a source (so a play is legal context)
        g.players[0].hand = vec!["BT9-112".into()];
        // iid 10: 3-high (EGG/LV4/LV5) → ＜De-Digivolve 1＞ trims LV5 → top becomes LV4, which the
        //         "Then" reads and deletes.
        g.players[1]
            .battle
            .push(inst(10, &["T-EGG", "T-LV4", "T-LV5"]));
        // iid 11: a standalone LV4 → already in range, deleted too.
        g.players[1].battle.push(inst(11, &["T-LV4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // iid 10 was peeled LV5→LV4 by this effect's own first half, so the "Then" sees Lv.4.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 this effect de-digivolved into range was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the standalone Lv.4 was deleted"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-LV5"),
            "the peeled LV5 went to the trash"
        );
    }

    // effect[1] [When Digivolving]: the same de-digivolve-all-then-delete-low body, driven by a
    // real digivolve (not a fresh hand play).
    #[test]
    fn when_digivolving_dedigivolves_all_then_deletes_low_level() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV6"]));
        g.players[0].hand = vec!["BT9-112".into()];
        g.players[0].deck = vec!["T-LV4".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-LV4"])); // standalone Lv.4 → deleted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str)
                == Some("BT9-112"),
            "digivolved into DeathXmon"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[When Digivolving] deleted the standalone Lv.4"
        );
    }

    // [End of Opponent's Turn]: delete all opponent Digimon at the lowest play cost (cost 5), leaving
    // the cost-10 one. Driven at the opponent's turn end via AdvancePhase (memory 0 → no handover).
    #[test]
    fn end_of_opponent_turn_deletes_lowest_play_cost() {
        let reg = Registry::new(vec![&CARD, &LV6, &OPP5, &OPP10]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's (p1's) turn — its end fires [End of Opponent's Turn] for p0
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0; // turn does not end → no handover, isolates the box
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV6", "BT9-112"])); // p0's DeathXmon on field
        g.players[1].battle.push(inst(10, &["T-O5"])); // opp cost 5 (lowest) → deleted
        g.players[1].battle.push(inst(11, &["T-O5"])); // opp cost 5 (tie) → deleted
        g.players[1].battle.push(inst(12, &["T-O10"])); // opp cost 10 → survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-5 opp deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the tied cost-5 opp deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the cost-10 opp survives"
        );
    }

    // Regression: "the lowest play cost" compares CURRENT play costs (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). A printed-10 under a −7 buff costs 3 NOW: it
    // alone is the lowest and is deleted; the printed-5 survives. (The printed read deleted the 5.)
    #[test]
    fn end_of_opponent_turn_deletes_the_digimon_whose_current_cost_is_lowest() {
        let reg = Registry::new(vec![&CARD, &LV6, &OPP5, &OPP10]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV6", "BT9-112"]));
        g.players[1].battle.push(inst(10, &["T-O5"])); // printed 5
        let mut o10 = inst(12, &["T-O10"]); // printed 10
        o10.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-7),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(o10);
        let mut e = Engine::new(g, &reg);
        // Same drive as the test above: the opponent's turn ends via `AdvancePhase`.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "cost 10 − 7 = 3 NOW is the lowest ⇒ deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the printed-5 is no longer the lowest ⇒ survives"
        );
    }
}
