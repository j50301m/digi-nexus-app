//! EX1-072 Emergency Program Shutdown!（プログラム緊急停止！） — White Option, play cost 3.
//! Effect: [Main] Your opponent can't use Option cards until the end of their next turn.
//! Inherited: (none)
//! Security: [Security] Your opponent can't use Option cards this turn. Then, add this card to its
//!           owner's hand.
//!
//! - `[Main]` (NEW-1,): a sourceless timed `Op::LockOpponentOption` on the controller's
//!   OPPONENT (`1 - controller`) for `Duration::UntilEndOfYourNextTurn` — resolved relative to the
//!   LOCKED player, i.e. "the end of THEIR next turn". The one `option_use_locked` reader gates both
//!   `Action::UseOption` and the effect-driven `Op::UseOptionFree`. NOT gated (Q3265/Q3266): an
//!   Option's own `[Security]` effect and a ＜Blast Digivolve＞ counter on a placed Option are not
//!   "using an Option".
//! - `[Security]`: the same lock for `Duration::ThisTurn` (the security check runs on the attacker's
//!   turn — the security owner's opponent is the attacker), then `Op::ReturnThisSecurityCard`
//!   (§13-1-8-4) adds this card to its owner's hand.

use crate::cards::prelude::*;

fn main_lock(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::LockOpponentOption {
        player: 1 - ctx.controller,
        duration: Duration::UntilEndOfYourNextTurn,
    }]))
}

fn security_lock(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::LockOpponentOption {
            player: 1 - ctx.controller,
            duration: Duration::ThisTurn,
        },
        Op::ReturnThisSecurityCard,
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-072",
    name: "プログラム緊急停止！",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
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
                "[Main] Your opponent can't use Option cards until the end of their next turn.",
                "【メイン】次の相手のターン終了時まで、相手はオプションカードを使用できない。",
                "【主要】在下一個對方回合結束前，對方無法使用行動卡。",
                "【主要】直到下个对方的回合结束时为止，对方无法使用选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Your opponent can't use Option cards this turn. Then, add this card to its owner's hand.",
                "【セキュリティ】このターンの間、相手はオプションカードを使用できない。その後、このカードを手札に加える。",
                "【安全區】此回合內，對方無法使用行動卡。之後，將這張卡片加入手牌。",
                "【安防】本回合中，对方无法使用选项卡牌。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_lock(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_lock(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A white Digimon on the field satisfies EX1-072's §4-22 white colour requirement to be used.
    static WHITEMON: CardDef = CardDef {
        number: "T-WHITE",
        name: "Whitemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Trashmon Option",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &OPT, &WHITEMON])
    }

    fn inst(iid: crate::Iid, top: &str) -> Instance {
        Instance::new(iid, vec![top.to_string()])
    }

    // [Main]: after resolving, p1 (the opponent) is barred from using Options until the end of their
    // next turn — a Game-level timed lock is pushed onto p1, resolved to turn_count+1.
    #[test]
    fn main_locks_opponent_option_use() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 1;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, "T-WHITE")); // §4-22 white source
        g.players[0].hand = vec!["EX1-072".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.timed_option_locks
                .iter()
                .any(|lock| lock.0 == 1 && lock.1 == crate::DurationData::UntilEndOfTurnCount(2)),
            "opponent (p1) is option-locked until the end of their next turn"
        );
    }

    // The lock makes p1's Option use illegal: `legal_actions` never offers `Action::UseOption`.
    #[test]
    fn locked_player_cannot_use_options() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = -3; // memory on p1's side so p1 may act
        g.timed_option_locks.push(crate::state::TimedOptionLock(
            1,
            crate::DurationData::UntilEndOfTurnCount(2),
            None,
        ));
        g.players[1].hand = vec!["T-OPT".into()];
        let acts = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !acts.iter().any(|a| matches!(a, Action::UseOption { .. })),
            "a locked player is never offered UseOption"
        );
    }

    // box #1 [Security]: activated by a security check — locks the attacker (the defender's
    // opponent) from using Options this turn, then adds this card to its owner's (the defender's)
    // hand.
    #[test]
    fn security_locks_attacker_and_adds_to_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0; // p0 (the attacker's owner) is active
        g.turn_count = 1;
        g.phase = Phase::Main;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, "T-WHITE")); // the attacker
        g.players[1].security = vec!["EX1-072".into()]; // p1 defends and owns the checked card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.timed_option_locks
                .iter()
                .any(|lock| lock.0 == 0 && lock.1 == crate::DurationData::ThisTurn),
            "the attacker (p0) is option-locked for the rest of the turn"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "EX1-072"),
            "the checked card was added to its owner's (p1's) hand"
        );
    }
}
