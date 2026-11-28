//! BT3-098 Plasma Stake（プラズマステーク） — Red Option, play cost 4.
//! Effect: [Main] Delete 1 of your opponent's Digimon with 13000 DP or more.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! `[Main]` (`When::Main`, `ActiveAt::Hand`): a mandatory single-target delete of an opponent
//! Digimon ≥ 13000 DP (`Filter::opponent_digimon().min_dp(13000)` → `Op::Delete`; effective DP,
//! §2-5). The `[Security]` (`When::Security`, `ActiveAt::Security`) runs the SAME body
//! (`main_delete`), so a security-checked Plasma Stake applies its [Main] effect (BT2-091 idiom).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_098::DELETE_PICK;

fn main_delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_dp(13000),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT3-098",
    name: "プラズマステーク",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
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
                "[Main] Delete 1 of your opponent's Digimon with 13000 DP or more.",
                "【メイン】DP13000以上の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻DP值13000以上的數碼寶貝。",
                "【主要】消灭对方1只DP13000或更高的数码宝贝。",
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

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A red Digimon source on p0's field satisfies the §4-22 colour requirement.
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

    // [Main]: deletes the ≥13000 opponent Digimon; the 12000 one is out of range.
    #[test]
    fn main_deletes_a_big_opponent() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL, &RED_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT3-098".into()];
        g.players[0].battle = vec![inst(20, &["T-RSRC"])]; // §4-22 colour
        g.players[1].battle = vec![inst(10, &["T-BIG"]), inst(11, &["T-SML"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(
                    options.contains(&10) && !options.contains(&11),
                    "only the ≥13000 is a target"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 13000 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 survives"
        );
    }

    // [Security]: a checked Plasma Stake runs the same [Main] delete — the security owner chooses.
    #[test]
    fn security_activates_main_delete() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle = vec![inst(1, &["T-BIG"]), inst(2, &["T-SML"])];
        g.players[0].security = vec!["BT3-098".into()];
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
                    assert!(options.contains(&1) && !options.contains(&2));
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the 13000 attacker deleted"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT3-098"));
    }
}
