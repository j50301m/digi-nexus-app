//! ST7-12 Atomic Blaster（アトミックブラスター） — option / red / Lv.— / DP — / play 5 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DPの合計が8000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st7_12::CHOOSE_SUBSET;

fn atomic_blaster(ctx: &Ctx) -> RunResult {
    let chosen = ctx.pick_digimons_sum_capped_prompt(
        Filter::opponent_digimon(),
        CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus()),
        &CHOOSE_SUBSET,
    )?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST7-12",
    name: "アトミックブラスター",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(5),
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
                "[Main] Choose any number of your opponent's Digimon whose total DP adds up to 8000 or less and delete them.",
                "【メイン】DPの合計が8000以下になるように相手のデジモンを選び、選んだデジモン全てを消滅させる。",
                "【主要】選擇對方DP值合計8000以下的數碼寶貝，消滅全數所選擇的數碼寶貝。",
                "【主要】选择对方DP合计不高于8000的数码宝贝，消灭所有被选中的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| atomic_blaster(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| atomic_blaster(ctx),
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
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static D4000: CardDef = CardDef {
        number: "T-4K",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static D3000: CardDef = CardDef {
        number: "T-3K",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static D5000: CardDef = CardDef {
        number: "T-5K",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_deletes_a_sum_capped_subset() {
        let reg = Registry::new(vec![&CARD, &RED, &D4000, &D3000, &D5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-RED"])); // red source for the color req
        g.players[0].hand = vec!["ST7-12".into()];
        g.players[1].battle.push(stack_of(10, &["T-4K"])); // 4000
        g.players[1].battle.push(stack_of(11, &["T-3K"])); // 3000
        g.players[1].battle.push(stack_of(12, &["T-5K"])); // 5000
        let mut e = Engine::new(g, &reg);
        // "Any number" includes choices the player makes ⇒ pauses to choose the subset.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("decision");
        assert_eq!(d.chooser, 0);
        match d.kind.selection_kind() {
            DecisionKind::ChooseDigimonSumCapped {
                options,
                dp_cap,
                axis,
                ..
            } => {
                assert_eq!(*dp_cap, 8000);
                assert_eq!(options.len(), 3);
                // M6: ST7-12 stays on the DP axis (the default).
                assert_eq!(*axis, SumAxis::Dp);
            }
            o => panic!("expected ChooseDigimonSumCapped: {o:?}"),
        }
        // 4000 + 3000 = 7000 <= 8000 ⇒ both deleted; the 5000 survives.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        let opp = &e.committed().players[1].battle;
        assert!(!opp.iter().any(|i| i.iid == 10));
        assert!(!opp.iter().any(|i| i.iid == 11));
        assert!(opp.iter().any(|i| i.iid == 12)); // 5000 untouched
    }

    #[test]
    fn over_cap_answer_is_rejected() {
        // The DP-sum constraint is enforced: a subset over 8000 is not a valid answer, so the
        // engine keeps the decision open (and commits no deletion).
        let reg = Registry::new(vec![&CARD, &RED, &D4000, &D5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-RED"]));
        g.players[0].hand = vec!["ST7-12".into()];
        g.players[1].battle.push(stack_of(10, &["T-4K"])); // 4000
        g.players[1].battle.push(stack_of(11, &["T-5K"])); // 5000
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // 4000 + 5000 = 9000 > 8000 ⇒ rejected; the decision stays open, nothing committed.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::AwaitDecision
        );
        let opp = &e.committed().players[1].battle;
        assert!(opp.iter().any(|i| i.iid == 10)); // both untouched
        assert!(opp.iter().any(|i| i.iid == 11));
    }

    #[test]
    fn empty_set_is_rejected_when_a_target_fits() {
        // §1-3-6 uses this card as the example requiring at least one target.
        let reg = Registry::new(vec![&CARD, &RED, &D4000, &D3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-RED"]));
        g.players[0].hand = vec!["ST7-12".into()];
        g.players[1].battle.push(stack_of(10, &["T-4K"]));
        g.players[1].battle.push(stack_of(11, &["T-3K"]));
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
        assert_eq!(e.committed().players[1].battle.len(), 2);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.committed().players[1].battle.len(), 1);
    }

    #[test]
    fn security_runs_the_main_body_against_the_attacker() {
        let reg = Registry::new(vec![&CARD, &D4000, &D3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-4K"])); // attacker (4000)
        g.players[0].battle.push(stack_of(2, &["T-3K"])); // another p0 Digimon (3000)
        g.players[1].security = vec!["ST7-12".into()];
        let mut e = Engine::new(g, &reg);
        // p0 attacks the player; the revealed [Security] runs [Main] for p1 (defender),
        // targeting p0's Digimon (≤ 8000 total). It pauses for p1 to choose.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("decision");
        assert_eq!(d.chooser, 1); // the security owner chooses
        // 4000 + 3000 = 7000 <= 8000 ⇒ delete both of p0's Digimon.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1, 2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle.len(), 0);
        assert!(c.players[1].trash.iter().any(|c| c == "ST7-12")); // option trashed after use
    }
}
