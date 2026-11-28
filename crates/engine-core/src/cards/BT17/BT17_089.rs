//! BT17-089 Rhythm（リズム） — Tamer / Green·Yellow / play cost 4.
//! [Effect]
//!   [Your Turn] When an effect suspends one of your Digimon, you may suspend this Tamer.
//!   [Your Turn] When this Tamer becomes suspended, gain 1 memory. Then, if you have [Argomon] or a
//!     yellow Digimon with [Agumon] or [Greymon] in its name, ＜Draw 1＞.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q2872.

use crate::card_query::catalog::bt17_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_089::SELF_SUSPEND_GATE;

fn when_your_digimon_effect_suspended(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_digimon
            && m.by_effect
            && Some(m.iid.clone()) != ctx.self_iid.clone()
    }) {
        return Ok(Outcome::Nothing);
    }
    if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&SELF_SUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: me }]))
}

fn when_this_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When THIS Tamer becomes suspended" — self-keyed via the broadcast event's iid.
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }],
        |ctx, _| {
            let mut ops = Vec::new();
            // "Then, if you have [Argomon] OR a YELLOW Digimon with [Agumon] or [Greymon] in its name, ＜Draw 1＞."
            let draw = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .any(|iid| {
                    ctx.matches_name(&iid, &query::NAME_EXACT_ARGOMON)
                        || (ctx
                            .game
                            .effective_colors(ctx.registry, &iid)
                            .contains(&Color::Yellow)
                            && (ctx.matches_name(&iid, &query::NAME_CONTAINS_AGUMON)
                                || ctx.matches_name(&iid, &query::NAME_CONTAINS_GREYMON)))
                });
            if draw {
                ops.push(Op::Draw {
                    player: ctx.controller,
                    n: 1,
                });
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-089",
    name: "リズム",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Yellow],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an effect suspends one of your Digimon, you may suspend this Tamer.",
                "【自分のターン】効果で自分のデジモンがレストしたとき、このテイマーをレストできる。",
                "【我方回合】我方數碼寶貝因效果而休息時，可以使此馴獸師休息。",
                "【我方的回合】当我方的数码宝贝因效果而转换为休息状态时，可以将此驯兽师转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Tamer becomes suspended, gain 1 memory. Then, if you have [Argomon] or a yellow Digimon with [Agumon] or [Greymon] in its name, ＜Draw 1＞.",
                "【自分のターン】このテイマーがレストしたとき、メモリー+1。その後、自分の「アルゴモン」か名称に「アグモン」/「グレイモン」を含む黄の自分のデジモンがいるなら、≪1ドロー≫。",
                "【我方回合】此馴獸師休息時，記憶體+1。之後，若場上存在我方「阿爾戈獸」或我方名稱包含「亞古獸」/「暴龍獸」黃色的數碼寶貝，《1抽》。",
                "【我方的回合】当此驯兽师转换为休息状态时，内存值+1。此后，若我方场上存在“阿耳戈兽”或名称中包含“亚古兽”/“暴龙兽”的黄色数码宝贝，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_your_digimon_effect_suspended(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_this_suspended(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARGOMON: CardDef = CardDef {
        number: "T-ARG",
        name: "アルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] suspends the Digimon at iid 2 (an effect-suspend → by_effect == true).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: an effect suspends your Digimon → you may suspend Rhythm → +1 memory + Draw 1 ([Argomon] present).
    #[test]
    fn effect_suspend_chains_into_self_suspend_and_draw() {
        let reg = Registry::new(vec![&CARD, &ARGOMON, &SUSPENDER, &FILL]);
        for memory in [3, 10] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = memory;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT17-089"])); // Rhythm (the reactor)
            g.players[0].battle.push(inst(2, &["T-ARG"])); // an [Argomon] (suspend target + Draw condition)
            g.players[0].battle.push(inst(3, &["T-SUS"])); // suspends iid 2 by effect
            g.players[0].deck = vec!["T-FILL".into(); 3];
            let before_mem = g.memory;
            let before_hand = g.players[0].hand.len();
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 3 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                if let Some(Decision {
                    kind: DecisionKind::ChoosePendingEffect { options },
                    ..
                }) = e.decision()
                {
                    let count = options.len();
                    r = e.answer_choice(Answer::Number(count as i32));
                    continue;
                }
                guard += 1;
                r = e.answer_choice(Answer::Bool(true)); // opt into the self-suspend
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended,
                "Rhythm suspended"
            );
            assert_eq!(
                c.memory,
                (before_mem + 1).min(10),
                "actual gain is clamped but Draw is independent"
            );
            assert!(
                c.players[0].hand.len() > before_hand,
                "Draw 1 ([Argomon] present)"
            );
        }
    }

    // [Your Turn]: declining the self-suspend → Rhythm stays unsuspended, no memory.
    #[test]
    fn declining_self_suspend_does_nothing() {
        let reg = Registry::new(vec![&CARD, &ARGOMON, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-089"]));
        g.players[0].battle.push(inst(2, &["T-ARG"]));
        g.players[0].battle.push(inst(3, &["T-SUS"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the self-suspend
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Rhythm not suspended"
        );
        assert_eq!(
            c.memory, before,
            "no memory (the self-suspend was declined)"
        );
    }

    // [Your Turn]: when Rhythm becomes suspended without the Draw condition → +1 memory, no Draw.
    #[test]
    fn self_suspend_without_draw_condition() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-089"]));
        g.players[0].battle.push(inst(2, &["T-PLN"])); // a non-Argomon green Digimon
        g.players[0].battle.push(inst(3, &["T-SUS"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let before_mem = g.memory;
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory - before_mem, 1, "+1 memory from the self-suspend");
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "no Draw (condition not met)"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT17-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-089")),
            "Rhythm was played from security for free"
        );
    }
}
