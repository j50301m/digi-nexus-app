//! BT13-053 Mihiramon（ミヒラモン） — Green Digimon / Lv.5 / DP 7000 / play 7 / digivolve: Green Lv.4 cost 3.
//! Traits: Holy Beast/Deva · Form Ultimate · Attribute Data.
//! [Effect] [On Play] Suspend 1 of your opponent's Digimon with 7000 DP or less. Then, until the end
//!   of your opponent's turn, 1 of your opponent's Digimon doesn't unsuspend.
//! [Inherited] [Your Turn][Once Per Turn] When this Digimon would digivolve, reduce the digivolution
//!   cost by 1.
//! [Security] (none)
//! Q&A: Q2295 — the suspend target and the don't-unsuspend target MAY differ. Q2296 — the
//!   don't-unsuspend target may be an UNsuspended Digimon (the effect only prevents unsuspending; it
//!   does NOT suspend it). Q2297 — the don't-unsuspend target need NOT have 7000 DP or less (that cap
//!   applies only to the suspend half). So the two picks have independent candidate pools.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_053::LOCK_PICK;
use crate::decision::prompt::catalog::bt13_053::SUSPEND_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(7000),
        false,
        &SUSPEND_PICK,
    )? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid: target }],
            |ctx, _| lock_opponent(ctx),
        ));
    }
    lock_opponent(ctx)
}

fn lock_opponent(ctx: &Ctx) -> RunResult {
    // Q2295–2297: this independent target has no DP or suspended-state restriction.
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: Duration::UntilEndOfOpponentsNextTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// Inherited `[Your Turn][Once Per Turn]` `When::WouldDigivolve` flat −1 reducer (the BT11-061 idiom
/// for an inherited under-card reduction).
fn inherited_would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-053",
    name: "ミヒラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Suspend 1 of your opponent's Digimon with 7000 DP or less. Then, until the end of your opponent's turn, 1 of your opponent's Digimon doesn't unsuspend.",
                "【登場時】DP7000以下の相手のデジモン1体をレストさせる。その後、次の相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【登場時】使對方1隻DP值7000以下的數碼寶貝休息。之後，在下一個對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【登场时】将对方1只DP不高于7000的数码宝贝转换为休息状态。此后，直到下个对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon would digivolve, reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]このデジモンが進化するとき、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化時，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化时，需支付的费用-1。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_would_digivolve_reduce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static STRONG: CardDef = CardDef {
        number: "T-STR",
        name: "Strongmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000), // > 7000 → not a suspend target, but a legal lock target (Q2297)
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A Lv.5 target with Mihiramon under it for the inherited cost-cut.
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: suspend a ≤7000 opp Digimon (the weak one), then lock a DIFFERENT (strong, >7000)
    // opponent Digimon from unsuspending (Q2295/2297).
    #[test]
    fn on_play_suspends_weak_then_locks_strong() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &WEAK, &STRONG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        // Enough memory to stay on p0's side after the play-7 cost (10 → 3) — otherwise the turn
        // would pass to p1, whose unsuspend phase would immediately re-unsuspend the suspend target.
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-G4"], false)); // a digivolve source (unused here)
        g.players[0].hand = vec!["BT13-053".into()];
        g.players[1].battle.push(inst(10, &["T-WEAK"], false)); // 5000 ≤ 7000 → suspend target
        g.players[1].battle.push(inst(11, &["T-STR"], false)); // 12000 > 7000 → lock-only (Q2297)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut first = true;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let k = e.decision().expect("d").kind.selection_kind().clone();
            r = match k {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if first {
                        first = false;
                        // suspend pick — only the weak (≤7000) one is offered.
                        assert!(
                            options.contains(&10) && !options.contains(&11),
                            "only ≤7000 suspendable"
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .unwrap()
                                .suspended
                        );
                        // lock pick — the strong (>7000) one is a legal target (Q2297).
                        assert!(
                            options.contains(&11),
                            "the >7000 Digimon is a legal lock target"
                        );
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(r, StepResult::Idle);
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "weak suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "strong locked from unsuspending"
        );
    }

    // Inherited [Your Turn] flat −1: digivolving a Mihiramon-carrying source costs 1 less (4 → 3).
    #[test]
    fn inherited_flat_minus_one() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &GREEN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT13-053", "T-G4"], false));
        g.players[0].hand = vec!["T-G5".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            7,
            "Green5 line cost 4 − 1 = 3 (10 → 7)"
        );
    }

    #[test]
    fn no_suspend_candidate_still_asks_for_the_independent_lock() {
        let reg = Registry::new(vec![&CARD, &STRONG]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle.push(inst(11, &[STRONG.number], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        let target = &e.committed().players[1].battle[0];
        assert!(!target.suspended);
        assert!(
            target
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend)))
        );
    }
}
