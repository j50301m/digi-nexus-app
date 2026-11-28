//! BT7-094 Giga Storm（ジガストーム） — option / red / Lv.— / DP — / play 7 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP8000以下の相手のデジモン2体までを消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_094::DELETE_PICK;

fn delete_up_to_two(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
        0,
        2,
        &DELETE_PICK,
    )?;
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-094",
    name: "ジガストーム",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(7),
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
                "[Main] Delete up to 2 of your opponent's Digimon with 8000 DP or less.",
                "【メイン】DP8000以下の相手のデジモン2体までを消滅させる。",
                "【主要】消滅對方至多2隻DP值8000以下的數碼寶貝。",
                "【主要】消灭对方最多2只DP不高于8000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_up_to_two(ctx),
        }),
        // [Security]: activate this card's [Main] effect (same body).
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_up_to_two(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-S",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // ≤ 8000 → deletable
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EIGHT: CardDef = CardDef {
        number: "T-8",
        name: "Eightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // == 8000 → deletable
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-B",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000), // > 8000 → NOT deletable
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static REDFIELD: CardDef = CardDef {
        number: "T-RF",
        name: "Redfieldmon",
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

    // [Main]: delete two ≤8000 opponent Digimon; the >8000 one is not even a candidate.
    #[test]
    fn main_deletes_up_to_two_le_8000() {
        let reg = Registry::new(vec![&CARD, &SMALL, &EIGHT, &BIG, &REDFIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-RF"])); // red field card (colour req)
        g.players[1].battle.push(stack_of(10, &["T-S"])); // 5000
        g.players[1].battle.push(stack_of(11, &["T-8"])); // 8000
        g.players[1].battle.push(stack_of(12, &["T-B"])); // 11000 (not deletable)
        g.players[0].hand = vec!["BT7-094".into()];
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && options.contains(&11),
                        "the two ≤8000 are candidates"
                    );
                    assert!(
                        !options.contains(&12),
                        "the 11000 Digimon is NOT a candidate"
                    );
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "5000 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "8000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "11000 survived"
        );
    }

    // [Security]: activate the [Main] (delete up to 2 ≤8000 opponent Digimon) off a security check.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks; p0's revealed [Security] = this card
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-S"])); // 5000 attacker (also a ≤8000 target)
        g.players[0].security = vec!["BT7-094".into()];
        g.players[0].deck = vec!["T-S".into()]; // a card to avoid deck-out concerns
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the [Security] [Main] deleted the 5000 attacker"
        );
    }
}
