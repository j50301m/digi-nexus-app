//! BT2-091 Volcanic Flare（ヴォルケニック・フレア） — option / red / Lv.— / DP — / play 3 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_091::DELETE_PICK;

fn main_delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT2-091",
    name: "ヴォルケニック・フレア",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
                "[Main] Delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【メイン】DP4000以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻DP值4000以下的數碼寶貝。",
                "【主要】消灭对方1只DP不高于4000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A red Digimon source on p0's field satisfies the §4-22 colour requirement for using this red Option.
    static RED_SRC: CardDef = CardDef {
        number: "T-RSRC",
        name: "Red Source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: deletes the ≤4000 opponent Digimon; the 7000 one is out of range.
    #[test]
    fn main_deletes_a_weak_opponent() {
        let reg = Registry::new(vec![&CARD, &WEAK, &BIG, &RED_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT2-091".into()];
        // §4-22: a red Digimon satisfies the colour requirement to use this red Option.
        g.players[0].battle = vec![inst(20, &["T-RSRC"])];
        g.players[1].battle = vec![inst(10, &["T-WEAK"]), inst(11, &["T-BIG"])];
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
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // [Security]: a checked Volcanic Flare runs the same [Main] delete — the security owner (p0)
    // deletes one of the attacker (p1)'s ≤4000 Digimon.
    #[test]
    fn security_activates_main_delete() {
        let reg = Registry::new(vec![&CARD, &WEAK, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle = vec![inst(1, &["T-BIG"]), inst(2, &["T-WEAK"])]; // attacker + a weak one
        g.players[0].security = vec!["BT2-091".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            assert_eq!(
                d.chooser, 0,
                "the security owner (p0) chooses the delete target"
            );
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&2) && !options.contains(&1));
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the weak attacker-side Digimon deleted"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT2-091"));
    }
}
