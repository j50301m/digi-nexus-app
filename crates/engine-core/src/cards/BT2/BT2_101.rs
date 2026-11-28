//! BT2-101 Cherry Blast（チェリーボム） — Green Option, play cost 4.
//! Effect: [Main] Suspend all of your opponent's Digimon with 6000 DP or less.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! [Main] (`When::Main`, `ActiveAt::Hand`): mass suspend of EVERY opponent Digimon with effective DP
//! ≤6000 — `ctx.all_digimons(Filter::opponent_digimon().max_dp(6000))` mapped to `Op::Suspend` (no
//! player choice). The `[Security]` (`When::Security`, `ActiveAt::Security`) runs the same body
//! (shared `suspend_all`), so a security-checked Cherry Blast applies its [Main] effect.

use crate::cards::prelude::*;

fn suspend_all(ctx: &Ctx) -> RunResult {
    let ops: Vec<Op> = Simultaneous::Suspend {
        targets: ctx.all_digimons(Filter::opponent_digimon().max_dp(6000)),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT2-101",
    name: "チェリーボム",
    card_type: CardType::Option,
    colors: &[Color::Green],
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
                "[Main] Suspend all of your opponent's Digimon with 6000 DP or less.",
                "【メイン】DP6000以下の相手のデジモン全てをレストさせる。",
                "【主要】使對方DP值6000以下的數碼寶貝全體休息。",
                "【主要】将对方所有DP不高于6000的数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| suspend_all(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_all(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A green Digimon source on p0's field satisfies the §4-22 colour requirement for this green Option.
    static GREEN_SRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "Green Source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: every opponent Digimon at ≤6000 DP is suspended; the 11000 one is not.
    #[test]
    fn main_suspends_all_le_6000() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG, &GREEN_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT2-101".into()];
        // §4-22: a green Digimon satisfies the colour requirement to use this green Option.
        g.players[0].battle = vec![inst(5, &["T-GSRC"])];
        g.players[1].battle = vec![inst(1, &["T-SMALL"]), inst(2, &["T-BIG"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended)
        );
    }

    // [Security]: a security-checked Cherry Blast runs the same mass suspend on the attacker's side.
    #[test]
    fn security_runs_main() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-SMALL"])); // p0 attacker (the security resolver's foe)
        g.players[1].security = vec!["BT2-101".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the [Security] suspended the attacker (≤6000 DP)"
        );
    }
}
