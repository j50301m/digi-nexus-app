//! BT16-070 Sethmon（セトモン） — Digimon / Purple,Red / Lv.4 / DP 5000 / play 5 / digivolve Purple 3 from Lv.3 /
//!   Armor Form / Free / [Dark Animal].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Veemon]: Cost 2
//!   ＜Armor Purge＞
//!   [When Digivolving] [When Attacking] You may choose 1 of your Digimon. Delete it and 1 of your
//!     opponent's Digimon with as much or less DP as it.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2657, §16-19, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_070::CHOOSE_GATE;
use crate::decision::prompt::catalog::bt16_070::CHOOSE_OWN;
use crate::decision::prompt::catalog::bt16_070::DELETE_OPP;

fn when_digivolving_or_attacking(ctx: &ActivationCtx) -> RunResult {
    // "You may choose 1 of your Digimon." — a labeled yes/no gate, offered only when you have one.
    let own = ctx.all_digimons(Filter::your_digimon());
    if own.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&CHOOSE_GATE, |ctx| {
        let pairs: Vec<_> = own
            .iter()
            .flat_map(|chosen| {
                let cap = ctx.dp(chosen);
                let opponents = if cap.exists() {
                    ctx.all_digimons(Filter::opponent_digimon().max_dp(cap))
                } else {
                    Vec::new()
                };
                if opponents.is_empty() {
                    vec![(chosen.clone(), None)]
                } else {
                    opponents
                        .into_iter()
                        .map(|target| (chosen.clone(), Some(target)))
                        .collect()
                }
            })
            .collect();
        let Some((chosen, opponent)) =
            ctx.pick_field_pairs_prompt(&pairs, &CHOOSE_OWN, &DELETE_OPP)?
        else {
            return Ok(Outcome::Nothing);
        };
        let mut ops = vec![Op::Delete { iid: chosen }];
        ops.extend(opponent.map(|iid| Op::Delete { iid }));
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-070",
    name: "セトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Veemon]: Cost 2 (exact name).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ブイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving] [When Attacking]",
            "【進化時】【アタック時】",
            "【進化時】【攻擊時】",
            "【进化时】【攻击时】",
        )),
        text: PromptText::new(
            "[When Digivolving] [When Attacking] You may choose 1 of your Digimon. Delete it and 1 of your opponent's Digimon with as much or less DP as it.",
            "【進化時】【アタック時】自分のデジモン1体を選べる。そのデジモンのDP以下の相手のデジモン1体と選んだ自分のデジモンを消滅させる。",
            "【進化時】【攻擊時】可以選擇我方1隻數碼寶貝。消滅對方1隻DP值低於等於該數碼寶貝的數碼寶貝和我方選擇的數碼寶貝。",
            "【进化时】【攻击时】可以选择我方的1只数码宝贝。消灭对方1只DP不高于该数码宝贝DP的数码宝贝和我方被选中的数码宝贝。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_or_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_or_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OWN_BIG: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLow",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // ≤ 6000 → eligible
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHI",
        name: "OppHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000), // > 6000 → NOT eligible
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: delete a friendly (6000 DP) AND an opponent with ≤6000 DP; the 12000 opponent
    // is not eligible.
    #[test]
    fn when_attacking_deletes_own_and_le_dp_opponent() {
        let reg = Registry::new(vec![&CARD, &OWN_BIG, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // Sethmon (not played this turn → may attack) + a friendly to sacrifice.
        g.players[0].battle.push(inst(1, &["BT16-070"]));
        g.players[0].battle.push(inst(2, &["T-OWN"])); // 6000 DP friendly
        g.players[1].battle.push(inst(10, &["T-OLO"])); // 5000 DP (eligible)
        g.players[1].battle.push(inst(11, &["T-OHI"])); // 12000 DP (not eligible)
        g.players[1].security = vec!["T-OLO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let own = locations
                        .iter()
                        .position(|p| p.as_ref().is_some_and(|p| p.iid == 2))
                        .unwrap();
                    let opponent = locations
                        .iter()
                        .position(|p| p.as_ref().is_some_and(|p| p.iid == 10))
                        .unwrap();
                    assert!(combos.contains(&vec![own, opponent]));
                    assert!(
                        !locations
                            .iter()
                            .enumerate()
                            .any(|(i, p)| p.as_ref().is_some_and(|p| p.iid == 11)
                                && combos.contains(&vec![own, i]))
                    );
                    e.answer_choice(Answer::Indices(vec![own, opponent]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // pick the friendly to sacrifice
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    // the opponent delete pick: only iid 10 (≤6000) is offered.
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤6000 opponent is eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the chosen friendly was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 opponent survives"
        );
    }

    // [When Digivolving]: declining the gate does nothing (no friendly deleted).
    #[test]
    fn declining_the_gate_does_nothing() {
        let _reg = Registry::new(vec![&CARD, &OWN_BIG, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        // Digivolve Sethmon onto a Veemon (cost 2 special line).
        static VEEMON: CardDef = CardDef {
            number: "T-VEE",
            name: "ブイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN_BIG, &OPP_LOW, &VEEMON]);
        g.players[0].battle.push(inst(1, &["T-VEE"]));
        g.players[0].battle.push(inst(2, &["T-OWN"]));
        g.players[0].hand = vec!["BT16-070".into()];
        g.players[0].deck = vec!["T-OWN".into()];
        g.players[1].battle.push(inst(10, &["T-OLO"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Optional(None)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "no friendly deleted (declined)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no opponent deleted (declined)"
        );
    }

    // box0 [When Digivolving]: accepting the gate deletes a friendly AND an opponent with ≤DP.
    #[test]
    fn when_digivolving_deletes_own_and_le_dp_opponent() {
        static VEEMON: CardDef = CardDef {
            number: "T-VEE",
            name: "ブイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN_BIG, &OPP_LOW, &OPP_HIGH, &VEEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2; // the [Veemon] special line costs 2
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-VEE"]));
        g.players[0].battle.push(inst(2, &["T-OWN"])); // 6000 DP friendly
        g.players[0].hand = vec!["BT16-070".into()];
        g.players[1].battle.push(inst(10, &["T-OLO"])); // 5000 DP (eligible)
        g.players[1].battle.push(inst(11, &["T-OHI"])); // 12000 DP (not eligible)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let own = locations
                        .iter()
                        .position(|p| p.as_ref().is_some_and(|p| p.iid == 2))
                        .unwrap();
                    let opponent = locations
                        .iter()
                        .position(|p| p.as_ref().is_some_and(|p| p.iid == 10))
                        .unwrap();
                    assert!(combos.contains(&vec![own, opponent]));
                    assert!(
                        !locations
                            .iter()
                            .enumerate()
                            .any(|(i, p)| p.as_ref().is_some_and(|p| p.iid == 11)
                                && combos.contains(&vec![own, i]))
                    );
                    e.answer_choice(Answer::Indices(vec![own, opponent]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // T-VEE (named "Veemon") also satisfies the printed Purple Lv.3 cost-3 line, so the
                // digivolve raises a line-choice first — pick the cheaper [Veemon] cost-2 special line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(10);
                    e.answer_choice(Answer::Iids(vec![pick]))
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
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the chosen friendly was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 opponent survives"
        );
    }
}
