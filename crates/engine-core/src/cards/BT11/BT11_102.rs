//! BT11-102 High Mega Blaster（ハイメガブラスター） — Green Option, play cost 3.
//! Effect: [Main] Choose 1 of your Digimon with [Insect] in one of its traits. Suspend 2 of your
//!           opponent's Digimon with DP less than or equal to the DP of the chosen Digimon. Then, 1 of
//!           your opponent's suspended Digimon can't unsuspend during your opponent's next unsuspend
//!           phase.
//! Inherited: (none)
//! Security: [Security] Suspend 2 of your opponent's Digimon.
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[1] `[Security]`: "Suspend 2 of your opponent's Digimon" (Q2131 as-possible, no DP cap, no
//!   skip-unsuspend) — a DISTINCT, smaller effect, NOT the `[Main]`.
//!
//! References: §15-8-3-7.

use crate::card_query::catalog::bt11_102 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_102::COMPARATOR_PICK;
use crate::decision::prompt::catalog::bt11_102::SEC_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt11_102::SKIP_PICK;
use crate::decision::prompt::catalog::bt11_102::SUSPEND_PICK;

fn main_blaster(ctx: &Ctx) -> RunResult {
    // 1. Choose the comparator — 「特徴に「昆虫型」を含む」自分のデジモン.
    let comparators: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| d.matches_trait(&query::TRAIT_CONTAINS_INSECTOID))
        })
        .collect();
    let Some(comparator) = ctx
        .pick_from_iids_prompt(comparators, 1, 1, &COMPARATOR_PICK)?
        .first()
        .cloned()
    else {
        return skip_one_suspended(ctx); // no comparator, but the independent Then still runs
    };
    let cap = ctx.dp(&comparator);
    // 2. Step 1: suspend 2 opponent Digimon with DP ≤ cap (Q2131 as-possible).
    let suspend_filter = Filter::opponent_digimon().max_dp(cap);
    let eligible = ctx.all_digimons(suspend_filter.clone()).len();
    if eligible == 0 {
        // Nothing to suspend: the "Then" still reads the opponent's already-suspended Digimon.
        return skip_one_suspended(ctx);
    }
    let n = 2.min(eligible) as u8;
    let ops: Vec<Op> = Simultaneous::Suspend {
        targets: ctx.pick_digimons_prompt(suspend_filter, n, n, &SUSPEND_PICK)?,
    }
    .into_ops();
    if ops.is_empty() {
        return skip_one_suspended(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        skip_one_suspended(ctx)
    }))
}

/// Step 3 — "Then, 1 of your opponent's suspended Digimon can't unsuspend during your opponent's
/// next unsuspend phase": "suspended" is read on the board as it stands after the suspends landed.
fn skip_one_suspended(ctx: &Ctx) -> RunResult {
    let skip_cands = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    Ok(
        match ctx
            .pick_from_iids_prompt(skip_cands, 1, 1, &SKIP_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::SkipNextUnsuspend { iid: iid.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

fn security_suspend_two(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon();
    let eligible = ctx.all_digimons(filter.clone()).len();
    if eligible == 0 {
        return Ok(Outcome::Nothing);
    }
    let n = 2.min(eligible) as u8;
    let chosen = ctx.pick_digimons_prompt(filter, n, n, &SEC_SUSPEND_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::Suspend { targets: chosen }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-102",
    name: "ハイメガブラスター",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 2 of your opponent's Digimon.",
                "【セキュリティ】相手のデジモン2体をレストさせる。",
                "【安全區】使對方2隻數碼寶貝休息。",
                "【安防】将对方的2只数码宝贝转换为休息状态。",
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
                "[Main] Choose 1 of your Digimon with [Insect] in one of its traits. Suspend 2 of your opponent's Digimon with DP less than or equal to the DP of the chosen Digimon. Then, 1 of your opponent's suspended Digimon can't unsuspend during your opponent's next unsuspend phase.",
                "【メイン】特徴に「昆虫型」を含む自分のデジモン1体を選ぶ。そのデジモンのDP以下の相手のデジモン2体をレストさせる。その後、レスト状態の相手のデジモン1体は、次の相手のアクティブフェイズではアクティブにならない。",
                "【主要】選擇我方1隻含有「昆蟲型」特徵的數碼寶貝。使對方2隻DP值低於該數碼寶貝的數碼寶貝休息。之後，對方1隻休息狀態的數碼寶貝，在對方下一個活動階段無法為活動狀態。",
                "【主要】选择我方1只特征中包含“昆虫型”的数码宝贝。将对方2只DP不高于该数码宝贝DP的数码宝贝转换为休息状态。此后，对方1只处于休息状态的数码宝贝，在下个对方的激活阶段中无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_blaster(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_suspend_two(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static INSECT: CardDef = CardDef {
        number: "T-INS",
        name: "Insectmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [Main]: comparator 8000 DP → suspend 2 opponents ≤8000 (the 13000 is NOT a target), then mark 1
    // of the suspended as skip-unsuspend.
    #[test]
    fn main_suspends_two_le_dp_then_skip() {
        let reg = Registry::new(vec![&CARD, &INSECT, &SMALL, &BIG]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-102".into()];
        g.players[0].battle.push(inst(1, "T-INS", false)); // [Insect] comparator (8000) + §4-22 colour
        g.players[1].battle.push(inst(10, "T-SM", false)); // 5000 ≤ 8000 → eligible
        g.players[1].battle.push(inst(11, "T-SM", false)); // 5000 ≤ 8000 → eligible
        g.players[1].battle.push(inst(12, "T-BIG", false)); // 13000 > 8000 → NOT eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // comparator pick: only iid 1.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // suspend pick: 10 + 11 (12 excluded). max should be 2.
                DecisionKind::ChooseDigimon {
                    options, max: 2, ..
                } => {
                    assert!(
                        options.contains(&10) && options.contains(&11) && !options.contains(&12)
                    );
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                // skip pick: 1 of the suspended (10 or 11).
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "10 suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "11 suspended"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 12)
                .unwrap()
                .suspended,
            "13000 untouched"
        );
        // One of 10/11 carries a SkipUnsuspend buff.
        let skip_count = [10, 11]
            .iter()
            .filter(|&&iid| {
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .is_some_and(|i| {
                        i.buffs()
                            .iter()
                            .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
                    })
            })
            .count();
        assert_eq!(skip_count, 1, "exactly 1 marked skip-unsuspend");
    }

    // One of the two chosen suspend targets carries a "can't suspend" restriction, so its
    // `Op::Suspend` does NOT take effect; the "Then" pick reads the real suspended set — only the
    // Digimon that actually suspended is offered / marked skip-unsuspend.
    #[test]
    fn blocked_suspend_leaves_the_target_out_of_the_skip_pool() {
        let reg = Registry::new(vec![&CARD, &INSECT, &SMALL]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-102".into()];
        g.players[0].battle.push(inst(1, "T-INS", false)); // comparator (8000)
        let mut locked = inst(10, "T-SM", false); // 5000 ≤ 8000, but "can't suspend"
        locked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(locked);
        g.players[1].battle.push(inst(11, "T-SM", false)); // 5000 ≤ 8000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut skip_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the comparator
                }
                DecisionKind::ChooseDigimon {
                    options, max: 2, ..
                } => {
                    assert!(options.contains(&10) && options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![10, 11])) // suspend both (10 is blocked)
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    skip_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            skip_options,
            Some(vec![11]),
            "only the Digimon that really suspended is in the skip pool"
        );
        let c = e.committed();
        let d10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert!(!d10.suspended, "the restricted one did NOT suspend");
        assert!(
            !d10.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "and was NOT marked skip-unsuspend"
        );
        let d11 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("on field");
        assert!(d11.suspended, "the other one suspended");
        assert!(
            d11.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "and carries the skip-unsuspend marker"
        );
    }

    // [Main]: no comparator and no suspended opponent leave both steps without a target.
    #[test]
    fn main_no_insect_and_no_suspended_target_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &SMALL]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-102".into()];
        g.players[0].battle.push(inst(1, "T-PLN", false)); // not [Insect]
        g.players[1].battle.push(inst(10, "T-SM", false));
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "nothing suspended"
        );
    }

    #[test]
    fn no_comparator_still_locks_an_already_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &SMALL]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-102".into()];
        g.players[0].battle.push(inst(1, "T-PLN", false));
        g.players[1].battle.push(inst(10, "T-SM", true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut asked = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon {
                    options,
                    min: 1,
                    max: 1,
                    ..
                } => {
                    assert_eq!(options, vec![10]);
                    asked = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            asked,
            "the independent Then still asks without an Insect comparator"
        );
        let target = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .unwrap();
        assert!(target.suspended);
        assert!(
            target
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
        );
    }

    // [Security]: suspend 2 opponent Digimon (Q2131 as-possible, no DP cap).
    #[test]
    fn security_suspends_two() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-SM", false)); // p1 attacker
        g.players[1].battle.push(inst(10, "T-SM", false));
        g.players[1].battle.push(inst(11, "T-BIG", false)); // no DP cap → also eligible
        g.players[0].security = vec!["BT11-102".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, max, .. } => {
                    assert_eq!(max, 2, "suspend exactly 2 (no DP cap)");
                    e.answer_choice(Answer::Iids(options.into_iter().take(2).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let suspended = c.players[1].battle.iter().filter(|i| i.suspended).count();
        assert_eq!(suspended, 2, "[Security] suspended 2 (no DP cap)");
    }
}
