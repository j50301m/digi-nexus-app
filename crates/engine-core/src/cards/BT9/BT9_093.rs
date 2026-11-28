//! BT9-093 Flare Rock Soul（フレアロックダマシー） — Red Option, play cost 3.
//! Effect: [Main] Delete 1 of your opponent's Digimon with 5000 DP or less. Then, you may digivolve
//!         1 of your Digimon into a Digimon card with [Shoutmon] in its name in your hand for its
//!         digivolution cost.
//! Inherited: (none)
//! Security: [Security] Delete 1 of your opponent's Digimon with 5000 DP or less.
//! Q1896: the digivolution requirements are not ignored.

use crate::card_query::catalog::bt9_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_093::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_093::SOURCE_PICK;
use crate::decision::prompt::catalog::bt9_093::TARGET_PICK;

fn main_flare_rock(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) delete 1 opponent Digimon ≤5000 DP (+cap). `?` re-surfaces the pause from the pick.
    let cap = CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus());
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?
    {
        ops.push(Op::Delete { iid });
    }
    if ops.is_empty() {
        digivolve_shoutmon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            digivolve_shoutmon(ctx)
        }))
    }
}

fn digivolve_shoutmon(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Requirements and actual full-price preparation gate this optional session (Q1896).
    let shoutmon_hand: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && query::NAME_CONTAINS_SHOUTMON.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|src| {
            shoutmon_hand
                .iter()
                .any(|&hi| ctx.hand_digivolution_payment_allows(src, hi, &Payment::FULL))
        })
        .collect();
    if !sources.is_empty()
        && let Some(source) = ctx
            .pick_from_iids_prompt(sources, 0, 1, &SOURCE_PICK)?
            .first()
            .cloned()
    {
        // Keep the hand pool on the same source/payment contract.
        let cands: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(index, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_CONTAINS_SHOUTMON.matches(&d)
                }) && ctx.hand_digivolution_payment_allows(&source, *index, &Payment::FULL)
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
        if !cands.is_empty() {
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            if let Some(&j) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
                .first()
                && let Some((hand_index, _)) = cands.get(j)
            {
                ops.push(Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: source,
                    hand_index: *hand_index,
                    payment: Payment::FULL,
                    requirements: crate::effect_evolution::catalog::bt9_093::RESPECT.mode(),
                    lines: LineScope::StandardActionRoutes,
                    line_cost_cap: None,
                });
            }
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn security_delete(ctx: &Ctx) -> RunResult {
    // "delete 1 opponent Digimon with 5000 DP or less" (+ M1 cap bonus, Q1897-style). `?` re-surfaces
    // the pause from the pick (NOT swallowed).
    let cap = CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus());
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(cap),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT9-093",
    name: "フレアロックダマシー",
    card_type: CardType::Option,
    colors: &[Color::Red],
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
                "[Security] Delete 1 of your opponent's Digimon with 5000 DP or less.",
                "【セキュリティ】DP5000以下の相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻DP值5000以下的數碼寶貝。",
                "【安防】消灭对方1只DP不高于5000的数码宝贝。",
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
                "[Main] Delete 1 of your opponent's Digimon with 5000 DP or less. Then, you may digivolve 1 of your Digimon into a Digimon card with [Shoutmon] in its name in your hand for its digivolution cost.",
                "【メイン】DP5000以下の相手のデジモン1体を消滅させる。その後、自分のデジモン1体を手札の名称に「シャウトモン」を含むデジモンカード1枚に進化コストを支払って進化できる。",
                "【主要】消滅對方1隻DP值5000以下的數碼寶貝。之後，我方1隻數碼寶貝可以耗費進化消耗值進化為手牌中1張名稱包含「咆哮獸」的數碼寶貝卡。",
                "【主要】消灭对方1只DP不高于5000的数码宝贝。此后，可以支付进化费用将我方1只数码宝贝进化成手牌中1张名称中包含“高吼兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_flare_rock(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A red Lv.4 source (a Shoutmon, so a Lv.5 [Shoutmon]-name card can digivolve from it).
    static SHOUT4: CardDef = CardDef {
        number: "T-SH4",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A red Lv.5 [Shoutmon]-name hand target; printed digivolve line: red Lv.4 for cost 4.
    static SHOUT5: CardDef = CardDef {
        number: "T-SH5",
        name: "オメガシャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE5000: CardDef = CardDef {
        number: "T-F5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE6000: CardDef = CardDef {
        number: "T-F6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: delete a ≤5000 opponent Digimon, then digivolve the Lv.4 Shoutmon source into the
    // Lv.5 [Shoutmon] hand card for its printed dv cost (4).
    #[test]
    fn main_deletes_then_digivolves_into_shoutmon() {
        let reg = Registry::new(vec![&CARD, &RED, &SHOUT4, &SHOUT5, &FOE5000, &FOE6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-093".into(), "T-SH5".into()];
        g.players[0].battle.push(inst(1, "T-RED")); // §4-22 colour source
        g.players[0].battle.push(inst(2, "T-SH4")); // Lv.4 Shoutmon — digivolve source
        g.players[0].deck = vec!["T-RED".into(); 4]; // §8-1-3 draw filler
        g.players[1].battle.push(inst(10, "T-F5")); // 5000 ≤ 5000 → deletable
        g.players[1].battle.push(inst(11, "T-F6")); // 6000 > 5000 → not deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(!options.contains(&11), "6000 DP not offered (cap 5000)");
                    e.answer_choice(Answer::Iids(vec![10])) // delete the 5000
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // the Lv.4 Shoutmon source
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        e.game().players[1].battle.iter().all(|i| i.iid != 10),
                        "delete completed before digivolve gate"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the only target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "5000 deleted"
        );
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-SH5"),
            "digivolved into the [Shoutmon] card"
        );
    }

    // [Main] Q1896: a source that does NOT meet the [Shoutmon] card's printed requirement can't be
    // used (no ignore). With no legal source the digivolve gate is never offered.
    #[test]
    fn main_digivolve_requires_meeting_the_line() {
        // A Lv.3 source — the Lv.5 [Shoutmon] needs Lv.4, so the line does NOT accept it.
        let reg = Registry::new(vec![&CARD, &RED, &SHOUT5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-093".into(), "T-SH5".into()];
        g.players[0].battle.push(inst(1, "T-RED")); // Lv.3 — NOT a valid source for the Lv.4 line
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            !saw_gate,
            "no source meets the [Shoutmon] line → the digivolve gate is skipped (Q1896)"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .last()
                .map(String::as_str),
            Some("T-RED"),
            "the Lv.3 source did not digivolve"
        );
    }

    // [Security]: just the ≤5000 delete (no digivolve clause).
    #[test]
    fn security_deletes_le_5000() {
        let reg = Registry::new(vec![&CARD, &RED, &FOE5000]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-RED")); // p1 attacker
        g.players[1].battle.push(inst(11, "T-F5")); // a target for p0's [Security]
        g.players[0].security = vec!["BT9-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "[Security] deleted the 5000 Digimon"
        );
    }
}
