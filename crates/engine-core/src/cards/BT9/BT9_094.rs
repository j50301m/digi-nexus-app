//! BT9-094 Atomic Megalo Blaster（アトミックメガロブラスター） — Red Option, play cost 6.
//! Effect: [Main] Choose any number of your opponent's Digimon whose total DP adds up to 10000 or
//!         less and delete them.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//! Q1897: a DP-deletion maximum increase also raises this total-DP threshold.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_094::DELETE_PICK;

fn main_megalo(ctx: &Ctx) -> RunResult {
    // Q1897: the threshold is raised by any "add 1000 to the maximum your DP-based deletion can
    // delete" provider (M1) — base 10000 + the controller's live cap bonus.
    let cap = CardNumber::new(10000_i32).plus(ctx.dp_deletion_cap_bonus());
    let chosen =
        ctx.pick_digimons_sum_capped_prompt(Filter::opponent_digimon(), cap, &DELETE_PICK)?;
    Ok(if chosen.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(Simultaneous::Delete { targets: chosen }.into_ops())
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT9-094",
    name: "アトミックメガロブラスター",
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
                "[Main] Choose any number of your opponent’s Digimon whose total DP adds up to 10000 or less and delete them.",
                "【メイン】DPの合計が10000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。",
                "【主要】選擇對方DP值合計10000以下的數碼寶貝，消滅全數所選擇的數碼寶貝。",
                "【主要】选择对方DP合计不高于10000的数码宝贝，消灭所有被选中的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_megalo(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_megalo(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Digimon to satisfy the §4-22 colour requirement of the option.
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
    // Opponent Digimon with various DP.
    static D4000: CardDef = CardDef {
        number: "T-D4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static D6000: CardDef = CardDef {
        number: "T-D6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static D11000: CardDef = CardDef {
        number: "T-D11",
        name: "Elevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: 4000 + 6000 = 10000 ≤ cap → both deletable.
    #[test]
    fn main_deletes_total_dp_within_cap() {
        let reg = Registry::new(vec![&CARD, &RED, &D4000, &D6000, &D11000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-094".into()];
        g.players[0].battle.push(inst(1, "T-RED")); // §4-22 colour source
        g.players[1].battle.push(inst(10, "T-D4"));
        g.players[1].battle.push(inst(11, "T-D6"));
        g.players[1].battle.push(inst(12, "T-D11"));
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
                DecisionKind::ChooseDigimonSumCapped {
                    options, dp_cap, ..
                } => {
                    assert_eq!(dp_cap, 10000, "no cap-bonus provider → base 10000");
                    // pick the 4000 + 6000 pair (10000 total).
                    let pick: Vec<crate::Iid> = options
                        .into_iter()
                        .filter(|&i| i == 10 || i == 11)
                        .collect();
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "4000 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "6000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "11000 survives"
        );
    }

    // [Security]: the same sum-capped delete fires when the option is hit as a security card.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &RED, &D4000]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-RED")); // p1's attacker (red)
        g.players[1].battle.push(inst(11, "T-D4")); // p1 Digimon — a target for p0's [Security]
        g.players[0].security = vec!["BT9-094".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut deleted = false;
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
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    deleted = true;
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            deleted,
            "the [Security] effect offered the sum-capped delete"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the 4000 opponent Digimon was deleted by the [Security] effect"
        );
    }
}
