//! BT7-103 Mugen（霧幻） — Green Option, play cost 4.
//! Effect: [Main] Suspend 1 of your opponent's Digimon. That Digimon doesn't unsuspend during your
//!         opponent's next unsuspend phase.
//! Inherited: (none)
//! Security: [Security] Suspend 1 of your opponent's Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_103::SEC_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt7_103::SUSPEND_PICK;

fn main_suspend_skip(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Suspend {
            iid: target.clone(),
        },
        Op::SkipNextUnsuspend { iid: target },
    ]))
}

fn security_suspend(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-103",
    name: "霧幻",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    effect_texts: &[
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
                "[Main] Suspend 1 of your opponent's Digimon. That Digimon doesn't unsuspend during your opponent's next unsuspend phase.",
                "【メイン】相手のデジモン1体をレストさせる。次の相手のアクティブフェイズでは、そのデジモンはアクティブにならない。",
                "【主要】使對方1隻數碼寶貝休息。在對方下一個活動階段，該數碼寶貝無法為活動狀態。",
                "【主要】将对方的1只数码宝贝转换为休息状态。在下个对方的激活阶段中，该数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 1 of your opponent's Digimon.",
                "【セキュリティ】相手のデジモン1体をレストさせる。",
                "【安全區】使對方1隻數碼寶貝休息。",
                "【安防】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_suspend_skip(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Digimon on the user's field satisfies the §4-22 colour requirement for this green Option.
    static USER_GREEN: CardDef = CardDef {
        number: "T-UG",
        name: "Usergreenmon",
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: suspend an opponent Digimon AND make it skip its next unsuspend phase. Driving a full
    // turn handover, the foe stays suspended through the opponent's unsuspend phase.
    #[test]
    fn main_suspends_and_skips_next_unsuspend() {
        let reg = Registry::new(vec![&CARD, &USER_GREEN, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-103".into()];
        g.players[0].battle.push(inst(1, &["T-UG"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].deck = vec!["T-FOE".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "suspended"
        );
        // Hand over to p1 → its unsuspend phase must NOT unsuspend the marked foe (Q: skip applies).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let foe = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .unwrap();
        assert!(
            foe.suspended,
            "still suspended through opponent's next unsuspend phase"
        );
    }

    // [Security]: just suspends 1 opponent Digimon (no skip-unsuspend) on a check.
    #[test]
    fn security_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; p1 attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FOE"]));
        g.players[0].security = vec!["BT7-103".into()];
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
                // the [Security] suspend pick targets the only opponent Digimon (iid 1, p1's).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "[Security] suspended the attacker's controller's Digimon"
        );
    }
}
