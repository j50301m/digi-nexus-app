//! BT1-111 Giga Blaster（ギガブラスター） — Green Option, play cost 3.
//! Effect: [Main] Suspend 1 of your opponent's Digimon, or 2 of your opponent's Digimon
//!         with 5000 DP or less.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! A §15-15-1 "or" mode choice (`pick_mode_prompt`): mode 0 suspends one opponent Digimon
//! (any DP); mode 1 suspends two opponent Digimon with 5000 DP or less. Both boxes run the
//! same body (the [Security] reveal's owner resolves it from their POV).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_111::MODE_PROMPT;
use crate::decision::prompt::catalog::bt1_111::SUSPEND_ONE_PROMPT;
use crate::decision::prompt::catalog::bt1_111::SUSPEND_TWO_PROMPT;

use crate::decision::prompt::catalog::bt1_111::MODE_SUSPEND_ONE;
use crate::decision::prompt::catalog::bt1_111::MODE_SUSPEND_TWO;

fn giga_blaster(ctx: &Ctx) -> RunResult {
    match ctx.pick_mode_prompt(&[&MODE_SUSPEND_ONE, &MODE_SUSPEND_TWO], &MODE_PROMPT)? {
        1 => {
            let iids = ctx.pick_digimons_prompt(
                Filter::opponent_digimon().max_dp(5000),
                2,
                2,
                &SUSPEND_TWO_PROMPT,
            )?;
            Ok(Outcome::Sequence(
                Simultaneous::Suspend { targets: iids }.into_ops(),
            ))
        }
        _ => Ok(
            match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_ONE_PROMPT)? {
                Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
                None => Outcome::Nothing,
            },
        ),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT1-111",
    name: "ギガブラスター",
    card_type: CardType::Option,
    colors: &[Color::Green],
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
                "[Main] Suspend 1 of your opponent's Digimon, or 2 of your opponent's Digimon with 5000 DP or less.",
                "【メイン】相手のデジモン1体か、DP5000以下の相手のデジモン2体をレストさせる。",
                "【主要】使對方1隻數碼寶貝，或對方2隻DP值5000以下的數碼寶貝休息。",
                "【主要】将对方的1只数码宝贝，或2只DP不高于5000的数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| giga_blaster(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| giga_blaster(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_mode0_suspends_one_big() {
        let reg = Registry::new(vec![&CARD, &SRC, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "T-SRC"));
        g.players[0].hand = vec!["BT1-111".into()];
        g.players[1].battle.push(on_field(10, "T-BIG")); // 9000 DP — only mode 0 can hit it
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        ); // mode 0
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(e.committed().players[1].battle[0].suspended);
    }

    #[test]
    fn main_mode1_suspends_two_small() {
        let reg = Registry::new(vec![&CARD, &SRC, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "T-SRC"));
        g.players[0].hand = vec!["BT1-111".into()];
        g.players[1].battle.push(on_field(10, "T-SML")); // 4000 ≤ 5000
        g.players[1].battle.push(on_field(11, "T-SML")); // 4000 ≤ 5000
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(1)),
            StepResult::AwaitDecision
        ); // mode 1
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().all(|i| i.suspended));
    }

    // box1 [Security]: revealed off an attack on p1, "your opponent" reads as the ATTACKER
    // (p0) — mode 0 suspends a Digimon on the attacking side.
    #[test]
    fn security_mode0_suspends_the_attacking_sides_digimon() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "T-BIG")); // the attacker
        g.players[0].battle.push(on_field(2, "T-BIG")); // a second p0 Digimon — the mode-0 target
        g.players[1].security = vec!["BT1-111".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Number(0), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the attacking side's own Digimon was suspended"
        );
    }
}
