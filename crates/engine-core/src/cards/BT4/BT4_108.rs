//! BT4-108 Cyclonic Kick（旋風タービン蹴り） — Green Option, play cost 4.
//! Effect: [Main] Unsuspend 1 of your Digimon and suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]` (`When::Main`/`When::Security`, one body): unsuspend 1 of YOUR Digimon
//!   (`Op::Unsuspend`) AND suspend 1 of your opponent's (`Op::Suspend`). Q1273: each part is
//!   INDEPENDENT — the effect is usable when only one side has a valid target (e.g. no friendly
//!   Digimon to unsuspend, or no opponent Digimon to suspend). Each is a mandatory single pick that
//!   simply does nothing when its candidate set is empty (`pick_digimon` over an empty filter
//!   resolves to `None`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_108::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt4_108::UNSUSPEND_PICK;

fn cyclonic_kick(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)? {
        Ok(Outcome::then_sequence(
            vec![Op::Unsuspend { iid }],
            |ctx, _| suspend_after_unsuspend(ctx),
        ))
    } else {
        suspend_after_unsuspend(ctx)
    }
}

fn suspend_after_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-108",
    name: "旋風タービン蹴り",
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
                "[Main] Unsuspend 1 of your Digimon and suspend 1 of your opponent's Digimon.",
                "【メイン】自分のデジモン1体をアクティブにし、相手のデジモン1体をレストさせる。",
                "【主要】將我方1隻數碼寶貝置為活動狀態，並使對方1隻數碼寶貝休息。",
                "【主要】将我方的1只数码宝贝转换为活跃状态，并将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| cyclonic_kick(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| cyclonic_kick(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GSRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "Green Source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    /// The first legal Digimon option of the current pending pick (each pick here offers a single
    /// candidate). Empty if there is no pending `ChooseDigimon`.
    fn first_option(e: &Engine) -> Vec<crate::Iid> {
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseDigimon { options, .. }) => {
                options.iter().copied().take(1).collect()
            }
            _ => Vec::new(),
        }
    }

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // Both sides present: unsuspend a friendly one + suspend an opponent (both forced singles).
    #[test]
    fn unsuspends_own_and_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &GSRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-108".into()];
        g.players[0].battle.push(inst(1, "T-GSRC", true)); // suspended friendly (the only candidate)
        g.players[1].battle.push(inst(10, "T-FOE", false)); // unsuspended opponent
        let mut e = Engine::new(g, &reg);
        // Two mandatory single picks (unsuspend, then suspend), each prompting even with one
        // candidate — answer each with the only offered option.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            if e.decision().unwrap().prompt.label.as_ref() == Some(&SUSPEND_PICK) {
                assert!(
                    !e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .suspended
                );
            }
            let pick = first_option(&e);
            r = e.answer_choice(Answer::Iids(pick));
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
            "own unsuspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opp suspended"
        );
    }

    // effect[1] [Security]: activates the same unsuspend-own-suspend-opp body off a security check —
    // the defender unsuspends its Digimon; the attacker (already suspended) is suspended again.
    #[test]
    fn security_unsuspends_own_and_suspends_attacker() {
        let reg = Registry::new(vec![&CARD, &GSRC, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FOE", false)); // attacker
        g.players[0].battle.push(inst(2, "T-GSRC", true)); // defender's suspended Digimon
        g.players[0].security = vec!["BT4-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let pick = first_option(&e);
            r = e.answer_choice(Answer::Iids(pick));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "own Digimon unsuspended via [Security]"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the attacker suspended via [Security]"
        );
    }

    // Q1273: only the opponent side has a target → still usable, suspends the opponent.
    #[test]
    fn usable_with_only_opponent_target() {
        let reg = Registry::new(vec![&CARD, &GSRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-108".into()];
        // The only friendly Digimon is the green source — already unsuspended, so the unsuspend
        // half forces onto it (a no-op) and the suspend half hits the opponent.
        g.players[0].battle.push(inst(1, "T-GSRC", false));
        g.players[1].battle.push(inst(10, "T-FOE", false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let pick = first_option(&e);
            r = e.answer_choice(Answer::Iids(pick));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }
}
