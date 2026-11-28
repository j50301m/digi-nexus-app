//! BT8-105 Dark Gaia Force（暗黒のガイアフォース） — option / black·red / Lv.— / DP — / play 8 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】登場コスト合計15まで相手のデジモンを選び、選んだデジモン全てを消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】登場コスト15以下の相手のデジモン1体を消滅させる。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_105::MAIN_PICK;
use crate::decision::prompt::catalog::bt8_105::SECURITY_PICK;

fn main_delete_sum_capped(ctx: &Ctx) -> RunResult {
    // "any number … whose play costs add up to 15 or less" — the budget axis, each member counted
    // at its PRINTED play cost (Q1785, this card's own ruling).
    let chosen =
        ctx.pick_sum_capped_play_cost_prompt(Filter::opponent_digimon(), 15, &MAIN_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

fn security_delete_one(ctx: &Ctx) -> RunResult {
    // "delete 1 of your opponent's Digimon with a play cost of 15 or less" — PRINTED play cost ≤ 15.
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(15),
        false,
        &SECURITY_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-105",
    name: "暗黒のガイアフォース",
    card_type: CardType::Option,
    colors: &[Color::Black, Color::Red],
    play_cost: CardNumber::new(8),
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
                "[Security] Delete 1 of your opponent's Digimon with a play cost of 15 or less.",
                "【セキュリティ】登場コスト15以下の相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻登場消耗值15以下的數碼寶貝。",
                "【安防】消灭对方1只登场费用不高于15的数码宝贝。",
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
                "[Main] Choose any number of your opponent's Digimon whose play costs add up to 15 or less and delete them.",
                "【メイン】登場コスト合計15まで相手のデジモンを選び、選んだデジモン全てを消滅させる。",
                "【主要】選擇對方的數碼寶貝全數合計在登場消耗值15以內，並消滅全數選擇的數碼寶貝。",
                "【主要】选择对方登场费用合计最多15的数码宝贝，消灭所有被选中的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_sum_capped(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The §4-22 colour fodder for using the black/red Option: a single black+red Digimon matches BOTH
    // required colours (every Option colour must be matched by a field Digimon/Tamer).
    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "BlackRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Digimon with various PRINTED play costs.
    static C3: CardDef = CardDef {
        number: "T-C3",
        name: "Cost3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static C12: CardDef = CardDef {
        number: "T-C12",
        name: "Cost12mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static C16: CardDef = CardDef {
        number: "T-C16",
        name: "Cost16mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(16),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: pick 3 + 12 = 15 ≤ 15 → both deleted; the cap is on the printed-cost SUM (Q1783).
    #[test]
    fn main_deletes_play_cost_sum_capped_subset() {
        let reg = Registry::new(vec![&CARD, &BLK, &C3, &C12]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-BLK")); // §4-22 colour (black+red, matches the Option)
        g.players[0].hand = vec!["BT8-105".into()];
        g.players[1].battle.push(inst(10, "T-C3"));
        g.players[1].battle.push(inst(11, "T-C12"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // The decision must be a play-cost-axis sum cap of 15 over the 2 opponent Digimon.
        match e.decision().expect("paused").kind.selection_kind() {
            DecisionKind::ChooseDigimonSumCapped {
                options,
                dp_cap,
                axis,
                ..
            } => {
                assert_eq!(*axis, SumAxis::PrintedPlayCost, "play-cost axis (Q1785)");
                assert_eq!(*dp_cap, 15);
                assert_eq!(options.len(), 2);
            }
            o => panic!("expected ChooseDigimonSumCapped: {o:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].battle.is_empty(), "both (3 + 12 = 15) deleted");
    }

    // [Main]: an over-cap subset (3 + 16 = 19 > 15) is rejected — the sum-cap pick re-raises and
    // nothing is committed (the §-sum cap is enforced; the ST7-12 over_cap idiom — in the global-replay
    // model a rejected answer keeps the decision open, the UI validates the sum before submitting).
    #[test]
    fn main_rejects_over_cap_subset() {
        let reg = Registry::new(vec![&CARD, &BLK, &C3, &C16]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-BLK"));
        g.players[0].hand = vec!["BT8-105".into()];
        g.players[1].battle.push(inst(10, "T-C3"));
        g.players[1].battle.push(inst(11, "T-C16"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // 3 + 16 = 19 > 15 → rejected, the decision stays open, nothing deleted.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::AwaitDecision,
            "over-cap subset rejected"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-3 untouched"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-16 untouched"
        );
    }

    // ADR-0012 operation 2, and the ruling is THIS CARD's: Q1785 (A+, EN and JA) asks "if the
    // opponent uses **effects to reduce play costs** … is the reduced cost used for this card's
    // effect?" and answers "No. … only the play cost **printed on the card** is counted for this
    // card's effect". So a cost-16 Digimon a BT16-060-style board debuff has driven to 0 still
    // spends 16 out of the 15, and picking it alone is over cap.
    //
    // The contrast that makes this an OPERATION and not a card quirk: EX10-028 Q5100 rules the
    // opposite way for a single-card threshold ("play cost 4 or less" DOES see the reduced 4).
    //
    // REVERT-PROOF: point `Ctx::sum_axis_value`'s `SumAxis::PrintedPlayCost` arm back at
    // `crate::effective_play_cost` (the reading) and this test fails — the debuffed
    // Digimon is accepted and deleted.
    #[test]
    fn the_budget_counts_the_printed_cost_even_when_the_board_lowered_it() {
        let reg = Registry::new(vec![&CARD, &BLK, &C3, &C16]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-BLK"));
        g.players[0].hand = vec!["BT8-105".into()];
        g.players[1].battle.push(inst(11, "T-C16"));
        // The BT16-060 shape: a standing play-cost debuff on the board Digimon.
        g.players[1].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-16),
            crate::DurationData::Permanent,
        ));
        assert_eq!(
            crate::effective_play_cost(&g, &reg, 11),
            0,
            "the board really did lower this Digimon's play cost to 0"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(
            e.decision().is_none(),
            "no printed-cost subset fits the cap"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "nothing was deleted"
        );
    }

    // [Main]: a within-cap subset (just the cost-3) resolves and deletes only that Digimon (the
    // cost-16 stays, being over the remaining cap if added).
    #[test]
    fn main_within_cap_subset_deletes_only_chosen() {
        let reg = Registry::new(vec![&CARD, &BLK, &C3, &C16]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-BLK"));
        g.players[0].hand = vec!["BT8-105".into()];
        g.players[1].battle.push(inst(10, "T-C3"));
        g.players[1].battle.push(inst(11, "T-C16"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-3 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-16 survives"
        );
    }

    // Q1784: at least one opponent Digimon must be selected when a target fits.
    #[test]
    fn main_empty_pick_is_rejected() {
        let reg = Registry::new(vec![&CARD, &BLK, &C3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-BLK"));
        g.players[0].hand = vec!["BT8-105".into()];
        g.players[1].battle.push(inst(10, "T-C3"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(e.committed().players[1].battle.is_empty());
    }

    // [Security]: delete 1 opponent Digimon with printed play cost ≤ 15 — a cost-16 is NOT eligible.
    #[test]
    fn security_deletes_one_le_15_play_cost() {
        let reg = Registry::new(vec![&CARD, &BLK, &C12, &C16]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-BLK")); // p1 attacker
        g.players[0].security = vec!["BT8-105".into()]; // p0 security
        g.players[1].battle.push(inst(10, "T-C12")); // cost 12 ≤ 15 → eligible
        g.players[1].battle.push(inst(11, "T-C16")); // cost 16 > 15 → NOT eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤15-cost Digimon is a target"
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-12 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-16 survived"
        );
    }
}
