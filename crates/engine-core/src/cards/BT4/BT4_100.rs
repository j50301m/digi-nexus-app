//! BT4-100 Trident Revolver（トライデントリボルバー） — option / red / Lv.— / DP — / play 6 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP6000以下の相手のデジモン1体を消滅させる。その後、自分の手札から、登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_100::DELETE_PICK;

fn tamer_le4(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Tamer && def.is_play_cost_at_most(4)
}

fn main_delete_then_play(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: target });
    }
    if ops.is_empty() {
        play_after_delete(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| play_after_delete(ctx)))
    }
}

fn play_after_delete(ctx: &Ctx) -> RunResult {
    play_one_card_from_zones_step(ctx, &[Zone::Hand], tamer_le4)
}

pub static CARD: CardDef = CardDef {
    number: "BT4-100",
    name: "トライデントリボルバー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(6),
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
                "[Main] Delete 1 of your opponent's Digimon with 6000 DP or less. Then, you may play 1 Tamer card with a play cost of 4 or less from your hand without paying its memory cost.",
                "【メイン】DP6000以下の相手のデジモン1体を消滅させる。その後、自分の手札から、登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。",
                "【主要】消滅對方1隻DP值6000以下的數碼寶貝。之後，從我方手牌中，使1張登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。",
                "【主要】消灭对方1只DP不高于6000的数码宝贝。此后，可以从我方的手牌中，不支付费用登场1张登场费用不高于4的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_then_play(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete_then_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallopp",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigopp",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bigtamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(5), // > 4 → not playable by this effect
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: delete a ≤6000 opponent, then play a Tamer ≤4 from hand for free.
    #[test]
    fn main_deletes_then_plays_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &OPP_BIG, &TAMER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-SRC"])); // red field card (§4-22 colour for use)
        g.players[0].hand = vec!["BT4-100".into(), "T-TMR".into()];
        g.players[1].battle.push(stack_of(10, &["T-OS"])); // 6000 → deletable
        g.players[1].battle.push(stack_of(11, &["T-OB"])); // 11000 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "Delete precedes Play gate"
                    );
                    e.answer_choice(Answer::Bool(true))
                } // play the Tamer
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤6000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "11000 survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TMR".to_string()]),
            "the Tamer entered the field for free"
        );
    }

    // effect[1] [Security]: activates the same delete-then-play body off a security check — the
    // attacker (≤6000 DP) is deleted, then the defender's Tamer is played free.
    #[test]
    fn security_deletes_attacker_then_plays_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &TAMER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-OS"])); // attacker, 6000 DP
        g.players[0].hand = vec!["T-TMR".into()];
        g.players[0].security = vec!["BT4-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker (≤6000 DP) was deleted via [Security]"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TMR".to_string()]),
            "the Tamer entered the field for free"
        );
    }

    // Q1256: with NO ≤6000 opponent target, the option is still usable — the delete does nothing,
    // the Tamer-play clause still runs.
    #[test]
    fn main_usable_with_no_delete_target() {
        let reg = Registry::new(vec![&CARD, &OPP_BIG, &TAMER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT4-100".into(), "T-TMR".into()];
        g.players[1].battle.push(stack_of(11, &["T-OB"])); // 11000 only → no ≤6000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "no delete (no ≤6000 target)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TMR".to_string()]),
            "the Tamer-play clause still ran (Q1256)"
        );
    }

    // A cost-5 Tamer is NOT a candidate (cost > 4).
    #[test]
    fn big_tamer_not_playable() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &BIG_TAMER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT4-100".into(), "T-BTMR".into()];
        g.players[1].battle.push(stack_of(10, &["T-OS"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut gates = 0;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gates += 1;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            gates, 0,
            "no cost-≤4 Tamer candidate → no play gate offered"
        );
    }
}
